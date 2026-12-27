//! Payouts on chains where a transaction expires: no second transaction while the first can have landed.
#![cfg(feature = "all-chains")]

mod common;

use std::sync::{Arc, Mutex};

use axum::{Json, Router, extract::State, http::Uri, routing::any};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use turmite::{
    db::AttemptRow,
    hot,
    payouts::{
        PayoutStatus,
        chain::{Broadcast, Landing, PayoutChain},
        limits::PayoutLimits,
        rpc::Nodes,
        service::{self, NewWithdrawal, Source},
        signer,
    },
};

type Script = Arc<Mutex<Box<dyn FnMut(&str, &Value) -> Value + Send>>>;

/// A server that answers each request with `script(path, body)`.
async fn server(script: impl FnMut(&str, &Value) -> Value + Send + 'static) -> String {
    async fn handle(State(s): State<Script>, uri: Uri, body: String) -> Json<Value> {
        let body = serde_json::from_str(&body).unwrap_or(Value::Null);
        Json((s.lock().unwrap())(uri.path(), &body))
    }
    let script: Script = Arc::new(Mutex::new(Box::new(script)));
    let app = Router::new().fallback(any(handle)).with_state(script);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}

async fn nodes(t: &common::TestApp, chain: &str, url: String) -> Nodes {
    let network = t.app.store.network_by_chain(chain).await.unwrap().unwrap();
    Nodes { network, urls: vec![url], http: reqwest::Client::new() }
}

fn attempt(params: Value, valid_until: chrono::DateTime<chrono::Utc>) -> AttemptRow {
    AttemptRow {
        payout_attempt_id: 1,
        payout_id: 1,
        network_id: 1,
        from_address: "from".into(),
        txid: "tx".into(),
        raw_tx: "00".into(),
        nonce: None,
        params,
        valid_until: Some(valid_until),
        broadcast_at: Some(valid_until),
        last_error: None,
        created_at: valid_until,
    }
}

#[tokio::test]
async fn a_tron_node_that_is_behind_does_not_prove_that_a_payout_expired() {
    let t = common::start(Default::default()).await;
    let until = chrono::Utc::now() - chrono::Duration::hours(1);
    let a = attempt(json!({}), until);
    let node = |solid_offset: i64, known: bool| {
        let time = until.timestamp_millis() + solid_offset;
        server(move |path, _| match path {
            "/walletsolidity/getnowblock" => json!({ "block_header": { "raw_data": { "number": 5, "timestamp": time } } }),
            "/wallet/gettransactioninfobyid" if known => json!({ "id": "tx", "blockNumber": 4 }),
            _ => json!({}),
        })
    };
    let tron = turmite::payouts::tron::Tron;
    let behind = nodes(&t, "tron", node(-60_000, false).await).await;
    assert_eq!(tron.landing(&behind, &a).await.unwrap(), Landing::CanLand, "its last solid block is before the expiration");
    let current = nodes(&t, "tron", node(60_000, false).await).await;
    assert_eq!(tron.landing(&current, &a).await.unwrap(), Landing::Expired);
    let landed = nodes(&t, "tron", node(60_000, true).await).await;
    assert_eq!(tron.landing(&landed, &a).await.unwrap(), Landing::CanLand, "it is in a block after all");
}

#[tokio::test]
async fn a_solana_payout_expires_well_after_its_last_valid_block() {
    let t = common::start(Default::default()).await;
    let a = attempt(json!({ "last_valid_block_height": 1_000 }), chrono::Utc::now());
    let node = |height: u64, known: bool| {
        server(move |_, body| match body["method"].as_str().unwrap() {
            "getBlockHeight" => json!({ "result": height }),
            _ if known => json!({ "result": { "value": [{ "confirmationStatus": "finalized", "err": null }] } }),
            _ => json!({ "result": { "value": [null] } }),
        })
    };
    let sol = turmite::payouts::sol::Sol;
    for (height, known, want) in [
        (1_001, false, Landing::CanLand),
        (1_151, false, Landing::Expired),
        (1_151, true, Landing::CanLand),
        (900, false, Landing::CanLand),
    ] {
        let n = nodes(&t, "solana", node(height, known).await).await;
        assert_eq!(sol.landing(&n, &a).await.unwrap(), want, "{height} {known}");
    }
}

#[test]
fn a_node_that_does_not_answer_can_have_the_transaction() {
    assert!(matches!(Broadcast::not_taken(vec!["no".into()], vec![]), Broadcast::Refused(_)));
    assert!(matches!(Broadcast::not_taken(vec!["no".into()], vec!["timeout".into()]), Broadcast::Unreachable(_)));
    assert!(matches!(Broadcast::not_taken(vec![], vec![]), Broadcast::Unreachable(_)));
}

#[tokio::test]
async fn an_expired_ton_payout_is_signed_again_with_the_same_seqno_only() {
    let t = common::start(Default::default()).await;
    let seqno = Arc::new(Mutex::new(4u64));
    let s = seqno.clone();
    let url = server(move |path, _| {
        let result = match path {
            "/getWalletInformation" => json!({ "balance": "9000000000", "account_state": "active", "seqno": *s.lock().unwrap() }),
            "/getTransactions" => json!([]),
            _ => json!({ "@type": "ok" }),
        };
        json!({ "ok": true, "result": result })
    })
    .await;
    let (pid, _) = t.project().await;
    let store = &t.app.store;
    let uid = store.create_user("ops@shop.test", "x", "member").await.unwrap();
    let key = hot::generate_secret("ton").unwrap();
    let hot_id = hot::store(&t.app, "ton", "hot", &hot::derive_address("ton", &key, true).unwrap(), &key, None).await.unwrap();
    hot::assign(&t.app, pid, "ton", hot_id).await.unwrap();
    let ton = store.network_by_chain("ton").await.unwrap().unwrap();
    store.add_node(ton.network_id, "scripted", &t.app.sealer.seal_str("node_url", &url), &url, 0).await.unwrap();
    store.set_payout_limits(pid, &PayoutLimits { auto_approve_usd: Decimal::from(1_000_000), ..Default::default() }).await.unwrap();
    let to = hot::derive_address("ton", &hot::generate_secret("ton").unwrap(), true).unwrap();
    let w = NewWithdrawal { address: to, currency: "ton".into(), amount: Decimal::ONE, ..Default::default() };
    let out = service::create_batch(&t.app, pid, Source::Dashboard { user_id: uid }, vec![w], None).await.unwrap();
    let id = out.payouts[0].payout_id;
    let tick = || async {
        sqlx::query("UPDATE payouts SET next_check_at = now() WHERE payout_id = $1").bind(id).execute(&store.pool).await.unwrap();
        signer::tick(&t.app).await;
        store.payout_any(id).await.unwrap().unwrap()
    };
    let expire = || async {
        sqlx::query("UPDATE payout_attempts SET valid_until = now() - interval '10 minutes' WHERE payout_id = $1")
            .bind(id)
            .execute(&store.pool)
            .await
            .unwrap();
    };
    assert_eq!(tick().await.status, PayoutStatus::Initiated);

    // The message expired and the seqno did not move: it can never run. Sign it again.
    expire().await;
    tick().await;
    let attempts = store.payout_attempts(id).await.unwrap();
    assert_eq!(attempts.len(), 2, "{:?}", store.payout_any(id).await.unwrap().unwrap().error);
    assert_eq!((attempts[0].nonce, attempts[1].nonce), (Some(4), Some(4)), "the wallet runs only one of them");

    // The seqno moved: one of the messages can have run. Never sign another one.
    expire().await;
    *seqno.lock().unwrap() = 5;
    tick().await;
    assert_eq!(store.payout_attempts(id).await.unwrap().len(), 2);
}

#[tokio::test]
async fn a_memo_is_refused_where_it_would_be_lost() {
    let t = common::start(Default::default()).await;
    let (pid, _) = t.project().await;
    let store = &t.app.store;
    let uid = store.create_user("ops@shop.test", "x", "member").await.unwrap();
    for (chain, family, memo_ok) in [("solana", "solana", false), ("base", "evm", false), ("tron", "tron", true), ("ton", "ton", true)] {
        let net = store.network_by_chain(chain).await.unwrap().unwrap().network_id;
        let to = hot::derive_address(family, &hot::generate_secret(family).unwrap(), true).unwrap();
        let added = service::add_address(&t.app, pid, net, "Exchange", &to, Some("12345"), uid).await;
        assert_eq!(added.is_ok(), memo_ok, "{chain}: {added:?}");
        assert!(service::add_address(&t.app, pid, net, "Exchange", &to, None, uid).await.is_ok(), "{chain}");
    }
}
