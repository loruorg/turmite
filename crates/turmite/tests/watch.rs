//! The payment watcher on mock chains: shared transactions, crashes between two writes, outages,
//! deposits that disappear, and an upgrade of a 0.1.0 database.

mod common;

use std::{sync::Arc, time::Duration};

use async_trait::async_trait;
use rust_decimal::Decimal;
use serde_json::json;
use sqlx::Row;
use turmite::{
    App, Config, Options, Result,
    chains::{
        AssetContext, DriverRegistry, MockDriver, PaymentDriver,
        driver::{DerivedAddress, Observation, WalletContext, as_mock},
    },
    db::PaymentRow,
    domain::PaymentStatus,
    rates::FixedRateProvider,
    worker,
};

async fn pay(t: &common::TestApp, key: &str, currency: &str) -> PaymentRow {
    let body = json!({ "price_amount": 10, "price_currency": "usd", "pay_currency": currency,
        "ipn_callback_url": "http://127.0.0.1:9/ipn" });
    let (status, p) = t.post("/v1/payment", key, &body).await;
    assert_eq!(status, 201, "{p}");
    payment(t, common::pid(&p)).await
}

async fn payment(t: &common::TestApp, id: i64) -> PaymentRow {
    t.app.store.payment_any(id).await.unwrap().unwrap()
}

/// Put a transaction on the mock chain, without a pass of the worker.
async fn inject(t: &common::TestApp, p: &PaymentRow, txid: &str, amount: Decimal, confirmations: i32) {
    let net = t.app.store.network(p.network_id).await.unwrap();
    let driver = t.app.drivers().get(&net.chain).unwrap();
    let (chain_tx_key, txid) = (txid.to_string(), txid.to_string());
    let o = Observation { chain_tx_key, txid, vout: None, amount, confirmations, block_height: None };
    as_mock(&driver).unwrap().inject(&p.pay_address, o).await;
}

async fn sql(t: &common::TestApp, q: &str, id: i64) {
    sqlx::query(sqlx::AssertSqlSafe(q.to_string())).bind(id).execute(&t.app.store.pool).await.unwrap();
}

/// Queued webhooks of a payment for one event.
async fn webhooks(t: &common::TestApp, id: i64, event: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM webhook_deliveries WHERE event_type = $2 AND (payload->>'payment_id')::bigint = $1")
        .bind(id)
        .bind(event)
        .fetch_one(&t.app.store.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn one_transaction_can_pay_two_payments() {
    let t = common::start(Default::default()).await;
    let (_, key) = t.project().await;
    for currency in ["sol", "trx", "usdttrc20", "xmr"] {
        let (a, b) = (pay(&t, &key, currency).await, pay(&t, &key, currency).await);
        let txid = format!("batch-{currency}");
        inject(&t, &a, &txid, a.pay_amount, 100).await;
        inject(&t, &b, &txid, b.pay_amount * Decimal::TWO, 100).await;
        for _ in 0..2 {
            worker::process_payment(&t.app, a.payment_id).await.unwrap();
            worker::process_payment(&t.app, b.payment_id).await.unwrap();
        }
        let (a, b) = (payment(&t, a.payment_id).await, payment(&t, b.payment_id).await);
        assert_eq!((a.status, a.actually_paid), (PaymentStatus::Finished, a.pay_amount), "{currency}");
        assert_eq!((b.status, b.actually_paid), (PaymentStatus::Finished, b.pay_amount * Decimal::TWO), "{currency}");
    }
}

#[tokio::test]
async fn two_workers_credit_once() {
    let t = common::start(Default::default()).await;
    let (_, key) = t.project().await;
    let p = pay(&t, &key, "btc").await;
    inject(&t, &p, "tx", p.pay_amount, 100).await;
    let mut set = tokio::task::JoinSet::new();
    for _ in 0..8 {
        let (app, id) = (t.app.clone(), p.payment_id);
        set.spawn(async move { worker::process_payment(&app, id).await });
    }
    while let Some(r) = set.join_next().await {
        r.unwrap().unwrap();
    }
    let p = payment(&t, p.payment_id).await;
    assert_eq!((p.status, p.outcome_amount), (PaymentStatus::Finished, Some(p.pay_amount)));
    assert_eq!(webhooks(&t, p.payment_id, "payment.finished").await, 1);
}

#[tokio::test]
async fn a_payment_credited_before_a_crash_still_finishes() {
    let t = common::start(Default::default()).await;
    let (_, key) = t.project().await;
    let p = pay(&t, &key, "btc").await;
    inject(&t, &p, "tx", p.pay_amount, 100).await;
    // 0.1.0 stopped after it wrote the credit and before it wrote the status.
    sql(
        &t,
        "UPDATE payments SET outcome_amount = pay_amount, actually_paid = pay_amount, status = 'confirmed' WHERE payment_id = $1",
        p.payment_id,
    )
    .await;
    worker::process_payment(&t.app, p.payment_id).await.unwrap();
    let p = payment(&t, p.payment_id).await;
    assert_eq!((p.status, p.outcome_amount), (PaymentStatus::Finished, Some(p.pay_amount)));
    assert_eq!(webhooks(&t, p.payment_id, "payment.finished").await, 1);
}

#[tokio::test]
async fn a_status_saved_without_its_webhook_is_sent_later() {
    let t = common::start(Default::default()).await;
    let (_, key) = t.project().await;
    let p = pay(&t, &key, "btc").await;
    let id = p.payment_id;
    // The process stopped between the status change and its webhook.
    assert!(t.app.store.credit_confirmed(id, p.pay_amount, true).await.unwrap().unwrap().finished);
    assert_eq!(webhooks(&t, id, "payment.finished").await, 0);
    t.tick().await;
    assert_eq!(webhooks(&t, id, "payment.finished").await, 1);
    t.tick().await;
    assert_eq!(webhooks(&t, id, "payment.finished").await, 1, "once");
    assert!(t.app.store.unnotified_payment_ids().await.unwrap().is_empty());
}

#[tokio::test]
async fn a_deposit_that_disappears_before_it_is_final_stops_counting() {
    let t = common::start(Default::default()).await;
    let (_, key) = t.project().await;
    let p = pay(&t, &key, "sol").await;
    let driver = t.app.drivers().get("solana").unwrap();
    let mock = as_mock(&driver).unwrap();
    inject(&t, &p, "first", p.pay_amount, 0).await;
    worker::process_payment(&t.app, p.payment_id).await.unwrap();
    assert_eq!(payment(&t, p.payment_id).await.status, PaymentStatus::Confirming);

    // The chain dropped it, and the customer paid again: the first one must not count as an overpayment.
    mock.clear(&p.pay_address).await;
    inject(&t, &p, "second", p.pay_amount, 100).await;
    worker::process_payment(&t.app, p.payment_id).await.unwrap();
    let now = payment(&t, p.payment_id).await;
    assert_eq!((now.status, now.actually_paid), (PaymentStatus::Finished, p.pay_amount));

    // A final deposit stays when a node no longer lists it (a swept balance, a short history).
    mock.clear(&p.pay_address).await;
    worker::process_payment(&t.app, p.payment_id).await.unwrap();
    assert_eq!(payment(&t, p.payment_id).await.actually_paid, p.pay_amount);
}

#[tokio::test]
async fn a_late_deposit_is_found_after_an_outage() {
    let t = common::start(Default::default()).await;
    let (_, key) = t.project().await;
    let p = pay(&t, &key, "btc").await;
    let id = p.payment_id;
    let watched = || async { t.app.store.active_payments().await.unwrap().iter().any(|(_, p)| *p == id) };
    // It expired two hours before the worker stopped, and the customer paid while the worker was down for days.
    worker::process_payment(&t.app, id).await.unwrap();
    sql(&t, "UPDATE payments SET expires_at = now() - interval '2 hours' WHERE payment_id = $1", id).await;
    worker::process_payment(&t.app, id).await.unwrap();
    assert_eq!(payment(&t, id).await.status, PaymentStatus::Expired);
    inject(&t, &p, "late", p.pay_amount, 100).await;
    sql(
        &t,
        "UPDATE payments SET expires_at = now() - interval '3 days', observed_at = now() - interval '2 days' WHERE payment_id = $1",
        id,
    )
    .await;
    assert!(watched().await, "nobody looked after the window ended");
    t.tick().await;
    assert_eq!(payment(&t, id).await.status, PaymentStatus::Finished);
    assert!(!watched().await, "one look after the window is enough");
}

#[tokio::test]
async fn a_payment_does_not_expire_while_no_node_is_connected() {
    let t = common::start(Default::default()).await;
    let (_, key) = t.project().await;
    let p = pay(&t, &key, "btc").await;
    let id = p.payment_id;
    let options = Options { drivers: Some(DriverRegistry::new()), rates: Some(Arc::new(FixedRateProvider::demo())), ..Default::default() };
    let blind = App::start(Config::for_tests(&t.db_url, &t.base), options).await.unwrap();
    sql(&t, "UPDATE payments SET expires_at = now() - interval '1 minute' WHERE payment_id = $1", id).await;
    worker::process_payment(&blind, id).await.unwrap();
    assert_eq!(payment(&t, id).await.status, PaymentStatus::Waiting, "nobody can tell if the customer paid");
    sql(&t, "UPDATE payments SET expires_at = now() - interval '25 hours' WHERE payment_id = $1", id).await;
    worker::process_payment(&blind, id).await.unwrap();
    assert_eq!(payment(&t, id).await.status, PaymentStatus::Expired);
    // A node is back: the deposit still counts.
    inject(&t, &p, "tx", p.pay_amount, 100).await;
    t.tick().await;
    assert_eq!(payment(&t, id).await.status, PaymentStatus::Finished);
}

/// A chain whose node takes the request and never answers.
struct Hangs(MockDriver);

#[async_trait]
impl PaymentDriver for Hangs {
    fn chain(&self) -> &str {
        self.0.chain()
    }
    async fn validate_address(&self, address: &str) -> Result<bool> {
        self.0.validate_address(address).await
    }
    async fn derive_deposit(&self, w: &WalletContext, index: u64) -> Result<DerivedAddress> {
        self.0.derive_deposit(w, index).await
    }
    async fn observe(&self, _: &WalletContext, _: &str, _: Option<&str>, _: &AssetContext) -> Result<Vec<Observation>> {
        std::future::pending().await
    }
    async fn sweep(
        &self,
        _: &WalletContext,
        _: &turmite::chains::driver::SweepRequest,
        _: &AssetContext,
    ) -> Result<turmite::chains::driver::SweepResult> {
        std::future::pending().await
    }
}

#[tokio::test]
async fn a_node_that_hangs_does_not_stop_the_other_networks() {
    let mut drivers = DriverRegistry::all_mock();
    drivers.insert(Arc::new(Hangs(MockDriver::new("bitcoin"))));
    let t = common::start(common::TestOptions { drivers: Some(drivers), ..Default::default() }).await;
    let (_, key) = t.project().await;
    let btc = pay(&t, &key, "btc").await;
    worker::spawn(t.app.clone());
    tokio::time::sleep(Duration::from_millis(500)).await;
    // The worker waits for the Bitcoin node now.
    let trx = pay(&t, &key, "trx").await;
    inject(&t, &trx, "tx", trx.pay_amount, 100).await;
    for _ in 0..60 {
        if payment(&t, trx.payment_id).await.status == PaymentStatus::Finished {
            assert_eq!(payment(&t, btc.payment_id).await.status, PaymentStatus::Waiting);
            return;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    panic!("the Tron payment waits for the Bitcoin node");
}

#[tokio::test]
async fn a_paid_invoice_does_not_ask_for_a_second_payment() {
    let t = common::start(Default::default()).await;
    let (_, key) = t.project().await;
    let (_, inv) = t.post("/v1/invoice", &key, &json!({ "price_amount": 10, "price_currency": "usd" })).await;
    let choose = |currency: &'static str| {
        let body = json!({ "iid": inv["id"], "pay_currency": currency });
        let (t, key) = (&t, &key);
        async move { t.post("/v1/invoice-payment", key, &body).await }
    };
    let (_, p) = choose("btc").await;
    let id = common::pid(&p);
    let row = payment(&t, id).await;
    inject(&t, &row, "tx", row.pay_amount, 0).await;
    worker::process_payment(&t.app, id).await.unwrap();
    assert_eq!(common::pid(&choose("eth").await.1), id, "the deposit waits for its confirmations");
    as_mock(&t.app.drivers().get("bitcoin").unwrap()).unwrap().clear(&row.pay_address).await;
    inject(&t, &row, "tx", row.pay_amount, 100).await;
    worker::process_payment(&t.app, id).await.unwrap();
    assert_eq!(common::pid(&choose("btc").await.1), id);
    assert_eq!(common::pid(&choose("eth").await.1), id);
}

#[tokio::test]
async fn projects_with_one_key_get_different_addresses() {
    let t = common::start(Default::default()).await;
    let store = &t.app.store;
    let (a, _) = t.project().await;
    let (b, _) = t.project().await;
    let btc = store.network_by_chain("bitcoin").await.unwrap().unwrap().network_id;
    for p in [a, b] {
        store.set_project_wallet_keys(p, btc, Some("tpub-shared"), None, None, None).await.unwrap();
    }
    let mut seen = Vec::new();
    for p in [a, a, b, a, b] {
        seen.push(store.next_wallet_index(p, btc).await.unwrap());
    }
    assert_eq!(seen, [0, 1, 2, 3, 4]);
    store.set_project_wallet_keys(b, btc, Some("tpub-own"), None, None, None).await.unwrap();
    assert_eq!(store.next_wallet_index(a, btc).await.unwrap(), 5);
    assert_eq!(store.next_wallet_index(b, btc).await.unwrap(), 5, "its own counter goes on");
}

/// A Monero wallet that the project replaces while a payment is open.
#[tokio::test]
async fn an_open_monero_payment_keeps_its_wallet() {
    const OLD: &str = "48x8jjw6FYQHmGRW2mKTnR83bKy7oRez9NWwVQiqkqxf4uuu9X9kKNbY1bdHKPS5Zo4968N8Ts2fMeDSPvYvkHnM5vjiiVL";
    const OLD_KEY: &str = "5909dde10096461d2bc6ab7167268dce513aa2bd494dd93e0f0bc85afa016e0e";
    const SUB: &str = "86vA2kzcZ4NbpYrjxTmGTwJeLJzqWbuJxajHqjbCnpvnTovPG6F7K4sEMgqqV41mfxYJ6cWx1uvphLMJEkCP3ocn9U2uFhD";
    const NEW: &str = "45ifodRPQT71A5QN8Sc8DAMqkEnErJK1QWLA9fGEx2NLDrheJvVfz8x6a57D1Zry93gnzAN5saWK3EhQguTcDszV46r876j";
    let t = common::start(Default::default()).await;
    let (pid, key) = t.project().await;
    let store = &t.app.store;
    let net = store.network_by_chain("monero").await.unwrap().unwrap();
    let nid = net.network_id;
    let sealer = &t.app.sealer;
    let save = |address: &'static str, view_key: String, height: i64| async move {
        store.upsert_project_wallet_address(pid, nid, address, None).await.unwrap();
        let sealed = sealer.seal_str("view_key", &view_key);
        store.set_project_wallet_keys(pid, nid, None, Some(&sealed), Some(height), None).await.unwrap();
    };
    save(OLD, OLD_KEY.into(), 100).await;
    let mut p = pay(&t, &key, "xmr").await;
    p.pay_address = SUB.into();
    let w = turmite::addresses::wallet_for_payment(&t.app, &p, &net).await.unwrap();
    assert_eq!((w.address.as_deref(), w.restore_height), (Some(OLD), Some(100)));

    save(NEW, "11".repeat(32), 200).await;
    let w = turmite::addresses::wallet_for_payment(&t.app, &p, &net).await.unwrap();
    assert_eq!((w.address.as_deref(), w.restore_height), (Some(OLD), Some(100)), "the payment's own wallet");
    assert_eq!(w.view_key.as_deref().map(String::as_str), Some(OLD_KEY));
    p.pay_address = "another address".into();
    let w = turmite::addresses::wallet_for_payment(&t.app, &p, &net).await.unwrap();
    assert_eq!((w.address.as_deref(), w.restore_height), (Some(NEW), Some(200)));
}

/// The upgrade of a 0.1.0 database with payments and an interrupted sweep in it.
#[tokio::test]
async fn a_0_1_0_database_upgrades() {
    let url = common::fresh_database("turmite_upgrade").await;
    let pool = sqlx::PgPool::connect(&url).await.unwrap();
    let all = sqlx::migrate!("./migrations");
    let released = all.migrations.iter().filter(|m| m.version <= 70).cloned().collect::<Vec<_>>();
    assert_eq!(released.len(), 6, "the migrations of 0.1.0");
    sqlx::migrate::Migrator::with_migrations(released).run(&pool).await.unwrap();
    sqlx::raw_sql(
        "INSERT INTO asset (symbol, name) VALUES ('TRX', 'TRON');
         INSERT INTO network (code, chain, family, name, kind, native_asset_id, confirmations_required, is_testnet)
           VALUES ('TRON', 'tron', 'tron', 'TRON', 'account', 1, 19, true);
         INSERT INTO asset_network (asset_id, network_id, ticker, decimals) VALUES (1, 1, 'trx', 6);
         INSERT INTO projects (name, ipn_secret) VALUES ('Shop', '\\x00');
         INSERT INTO project_wallets (project_id, network_id, address) VALUES (1, 1, 'Tcold');
         INSERT INTO payments (project_id, token, asset_network_id, network_id, purchase_id, price_amount, price_currency,
             pay_address, pay_amount, expires_at, status, outcome_amount, swept_gross)
           VALUES (1, 'lost', 1, 1, 'a', 10, 'usd', 'Tlost', 10, now() + interval '1 hour', 'waiting', NULL, 0),
                  (1, 'done', 1, 1, 'b', 10, 'usd', 'Tdone', 10, now() - interval '9 days', 'waiting', NULL, 0),
                  (1, 'open', 1, 1, 'c', 10, 'usd', 'Topen', 10, now() + interval '1 hour', 'waiting', NULL, 0);
         UPDATE payments SET status = 'finished', outcome_amount = 10, swept_gross = 10 WHERE token IN ('lost', 'done');
         INSERT INTO sweeps (project_id, network_id, asset_network_id, payment_id, from_address, to_address, amount,
             network_fee_amount, status, txid)
           SELECT 1, 1, 1, payment_id, 'Tdone', 'Tcold', 9.7, 0.3, 'confirmed', 'tx' FROM payments WHERE token = 'done';
         INSERT INTO payment_transactions (payment_id, network_id, chain_tx_key, txid, amount, confirmations)
           SELECT payment_id, 1, 'key', 'tx', 10, 30 FROM payments WHERE token = 'done';",
    )
    .execute(&pool)
    .await
    .unwrap();
    all.run(&pool).await.unwrap();

    let sweeps = sqlx::query("SELECT p.token, s.status, s.amount, s.from_address, s.to_address FROM sweeps s JOIN payments p USING (payment_id) ORDER BY sweep_id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(sweeps.len(), 2, "the complete sweep and the interrupted one");
    let lost = &sweeps[1];
    assert_eq!((lost.get::<String, _>("token"), lost.get::<String, _>("status")), ("lost".into(), "pending".into()));
    assert_eq!(lost.get::<Decimal, _>("amount"), Decimal::from(10));
    assert_eq!((lost.get::<String, _>("from_address"), lost.get::<String, _>("to_address")), ("Tlost".into(), "Tcold".into()));
    let flags: Vec<(String, bool, bool)> =
        sqlx::query_as("SELECT token, watch_ended, notified_seq = status_seq FROM payments ORDER BY token").fetch_all(&pool).await.unwrap();
    assert_eq!(flags, [("done".into(), true, true), ("lost".into(), false, true), ("open".into(), false, true)]);
    // The app starts on it.
    let options =
        Options { drivers: Some(DriverRegistry::all_mock()), rates: Some(Arc::new(FixedRateProvider::demo())), ..Default::default() };
    let mut config = Config::for_tests(&url, "http://127.0.0.1:1");
    config.hot_recipient = None;
    App::start(config, options).await.unwrap();
}
