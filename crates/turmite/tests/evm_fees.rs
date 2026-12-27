//! A flush that is stuck while the base fee rises, on the local anvil node 127.0.0.1:8545 (chain id 31337).
//! The test stops the mining of the node and starts it again, so it has its own test binary.
#![cfg(feature = "evm")]

mod common;

use alloy::primitives::Address;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use turmite::{
    chains::evm_factory,
    hot,
    payouts::{
        PayoutStatus,
        limits::PayoutLimits,
        service::{self, NewWithdrawal, Source},
        signer,
    },
    worker::evm_sweeper,
};

const RPC: &str = "http://127.0.0.1:8545";
const CUSTOMER: &str = "0x90F79bf6EB2c4f870365E785982E1f101E93b906";
const GWEI: u128 = 1_000_000_000;

async fn rpc(method: &str, params: Value) -> Value {
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    let v: Value = reqwest::Client::new().post(RPC).json(&body).send().await.unwrap().json().await.unwrap();
    assert!(v.get("error").is_none(), "{method}: {v}");
    v["result"].clone()
}

fn number(v: &Value) -> u128 {
    u128::from_str_radix(v.as_str().unwrap().trim_start_matches("0x"), 16).unwrap()
}

async fn balance(address: &str) -> u128 {
    number(&rpc("eth_getBalance", json!([address, "latest"])).await)
}

/// One block with this base fee (gwei).
async fn block(base_fee: u128) {
    rpc("anvil_setNextBlockBaseFeePerGas", json!([format!("{:#x}", base_fee * GWEI)])).await;
    rpc("anvil_mine", json!(["0x1"])).await;
}

async fn send(to: &str, wei: u128) {
    rpc("eth_sendTransaction", json!([{ "from": CUSTOMER, "to": to, "value": format!("{wei:#x}"), "maxFeePerGas": "0x1d1a94a2000", "maxPriorityFeePerGas": "0x3b9aca00" }])).await;
}

struct Shop {
    t: common::TestApp,
    pid: i64,
    uid: i64,
    eth: i64,
    hot: String,
    cold: String,
    key: String,
}

impl Shop {
    async fn open() -> Shop {
        let t = common::start(common::TestOptions { drivers: None, ..Default::default() }).await;
        let store = &t.app.store;
        sqlx::query("UPDATE network SET chain_id = 31337, confirmations_required = 1 WHERE chain = 'ethereum'")
            .execute(&store.pool)
            .await
            .unwrap();
        let eth = store.network_by_chain("ethereum").await.unwrap().unwrap().network_id;
        store.add_node(eth, "anvil", &t.app.sealer.seal_str("node_url", RPC), RPC, 0).await.unwrap();
        t.app.refresh_drivers().await.unwrap();
        turmite::chains::registry::check_nodes(&t.app).await;
        let (pid, key) = t.project().await;
        let secret = hot::generate_secret("evm").unwrap();
        let hot = hot::derive_address("evm", &secret, true).unwrap();
        let id = hot::store(&t.app, "evm", "hot", &hot, &secret, None).await.unwrap();
        hot::assign(&t.app, pid, "evm", id).await.unwrap();
        let cold = Address::from_slice(&uuid::Uuid::new_v4().as_bytes().repeat(2)[..20]);
        store.set_evm_cold_wallet(pid, &cold.to_checksum(None), &evm_factory::factory_address(cold).to_checksum(None)).await.unwrap();
        store.set_payout_limits(pid, &PayoutLimits { auto_approve_usd: Decimal::from(1_000_000), ..Default::default() }).await.unwrap();
        let uid = store.create_user("ops@shop.test", "x", "member").await.unwrap();
        send(&hot, 5_000_000_000 * GWEI).await;
        Shop { pid, uid, eth, hot, cold: cold.to_checksum(None), key, t }
    }

    /// A finished payment of `usd` US dollars in ETH. Returns (payment, wei).
    async fn paid(&self, usd: u32) -> (i64, u128) {
        let order = json!({ "price_amount": usd, "price_currency": "usd", "pay_currency": "eth" });
        let (status, p) = self.t.post("/v1/payment", &self.key, &order).await;
        assert_eq!(status, 201, "{p}");
        let wei = u128::from(usd) * GWEI * GWEI / 4_000;
        send(p["pay_address"].as_str().unwrap(), wei).await;
        block(1).await;
        tokio::time::sleep(std::time::Duration::from_millis(1_100)).await;
        let id = common::pid(&p);
        turmite::worker::process_payment(&self.t.app, id).await.unwrap();
        assert_eq!(self.t.app.store.payment_any(id).await.unwrap().unwrap().status, turmite::domain::PaymentStatus::Finished);
        (id, wei)
    }

    /// A pass of the sweeper. `mine`: blocks at 1 gwei come while it runs.
    async fn sweep(&self, mine: bool) {
        let sweep = evm_sweeper::sweep_now(&self.t.app, self.pid, self.eth);
        tokio::pin!(sweep);
        loop {
            tokio::select! {
                r = &mut sweep => { r.unwrap(); return; }
                () = tokio::time::sleep(std::time::Duration::from_millis(400)), if mine => block(1).await,
            }
        }
    }

    /// The transactions of the sweeper wait since ten minutes.
    async fn wait(&self) {
        let q = "UPDATE evm_txs SET updated_at = now() - interval '10 minutes' WHERE status = 'broadcast'";
        sqlx::query(q).execute(&self.t.app.store.pool).await.unwrap();
        tokio::time::sleep(std::time::Duration::from_millis(1_100)).await;
    }

    /// (nonce, max fee in gwei, cancels) of each signed form of the newest sweeper transaction.
    async fn attempts(&self) -> Vec<(i64, u128, bool)> {
        let rows: Vec<(i64, String, bool)> = sqlx::query_as(
            "SELECT t.nonce, a.max_fee::text, a.cancels FROM evm_tx_attempts a JOIN evm_txs t USING (evm_tx_id) \
             WHERE t.evm_tx_id = (SELECT MAX(evm_tx_id) FROM evm_txs) ORDER BY a.evm_tx_attempt_id",
        )
        .fetch_all(&self.t.app.store.pool)
        .await
        .unwrap();
        rows.into_iter().map(|(n, fee, c)| (n, fee.parse::<u128>().unwrap() / GWEI, c)).collect()
    }

    async fn status(&self) -> String {
        sqlx::query_scalar("SELECT status FROM evm_txs ORDER BY evm_tx_id DESC LIMIT 1").fetch_one(&self.t.app.store.pool).await.unwrap()
    }

    async fn payout(&self) -> i64 {
        let to = hot::derive_address("evm", &hot::generate_secret("evm").unwrap(), true).unwrap();
        let w = NewWithdrawal { address: to, currency: "eth".into(), amount: "0.01".parse().unwrap(), ..Default::default() };
        let out = service::create_batch(&self.t.app, self.pid, Source::Dashboard { user_id: self.uid }, vec![w], None).await.unwrap();
        self.payout_tick(out.payouts[0].payout_id).await.0
    }

    async fn payout_tick(&self, id: i64) -> (i64, PayoutStatus) {
        let store = &self.t.app.store;
        sqlx::query("UPDATE payouts SET next_check_at = now()").execute(&store.pool).await.unwrap();
        signer::tick(&self.t.app).await;
        (id, store.payout_any(id).await.unwrap().unwrap().status)
    }
}

#[tokio::test]
async fn a_stuck_flush_goes_out_again_with_higher_fees() {
    if !common::chain_enabled("ethereum") {
        return;
    }
    // The sweeper reports in its log why it does not send.
    let _ = tracing_subscriber::fmt().with_env_filter("turmite=info").with_test_writer().try_init();
    let s = Shop::open().await;
    // The first flush deploys the factory. After it, the node mines only when the test says so.
    rpc("evm_setIntervalMining", json!([0])).await;
    rpc("evm_setAutomine", json!([false])).await;
    block(1).await;
    s.paid(4_000).await;
    s.sweep(true).await;
    block(1).await;
    tokio::time::sleep(std::time::Duration::from_millis(1_100)).await;
    s.sweep(true).await;
    assert_eq!(s.status().await, "confirmed");
    let cold_before = balance(&s.cold).await;

    // A flush at 1 gwei. Then the base fee rises to 50 gwei: it cannot land. A payout waits behind its nonce.
    let (_, wei) = s.paid(4_000).await;
    s.sweep(false).await;
    let first = s.attempts().await;
    assert_eq!((first.len(), s.status().await.as_str()), (1, "broadcast"));
    let payout = s.payout().await;
    block(50).await;
    block(50).await;
    assert_eq!(balance(&s.cold).await, cold_before, "stuck");

    // Above the cap nothing is signed: the fee must not follow a spike without an end.
    block(600).await;
    s.wait().await;
    s.sweep(false).await;
    assert_eq!(s.attempts().await.len(), 1);

    // Inside the cap: the same nonce with a higher fee. Both transactions land, and the funds move once.
    block(50).await;
    s.wait().await;
    s.sweep(false).await;
    let all = s.attempts().await;
    assert_eq!(all.len(), 2);
    assert_eq!((all[1].0, all[1].2), (first[0].0, false), "same nonce, still a flush");
    assert!(all[1].1 > 50, "enough for the next block: {all:?}");
    sqlx::query("UPDATE payout_attempts SET created_at = now() - interval '10 minutes'").execute(&s.t.app.store.pool).await.unwrap();
    s.payout_tick(payout).await;
    block(50).await;
    tokio::time::sleep(std::time::Duration::from_millis(1_100)).await;
    s.sweep(false).await;
    assert_eq!(s.status().await, "confirmed");
    assert_eq!(balance(&s.cold).await, cold_before + wei);
    block(50).await;
    assert_eq!(s.payout_tick(payout).await.1, PayoutStatus::Sent);

    // A small flush: at 100 gwei the gas is more than 20 % of its value. It waits, and pays no more.
    let (id, small) = s.paid(20).await;
    s.sweep(false).await;
    block(100).await;
    s.wait().await;
    s.sweep(false).await;
    assert_eq!(s.attempts().await.len(), 1, "nobody waits behind it");
    // A payout waits behind it now: an empty transaction takes the nonce, and the deposit stays for a later flush.
    let payout = s.payout().await;
    s.wait().await;
    s.sweep(false).await;
    let all = s.attempts().await;
    assert_eq!((all.len(), all[1].0, all[1].2), (2, all[0].0, true), "{all:?}");
    block(100).await;
    block(100).await;
    tokio::time::sleep(std::time::Duration::from_millis(1_100)).await;
    assert_eq!(s.payout_tick(payout).await.1, PayoutStatus::Sent);
    s.sweep(false).await;
    assert_eq!(s.status().await, "failed");
    let swept: Decimal =
        sqlx::query_scalar("SELECT swept_gross FROM payments WHERE payment_id = $1").bind(id).fetch_one(&s.t.app.store.pool).await.unwrap();
    assert_eq!(swept, Decimal::ZERO);

    // The next flush takes it when gas is cheap again.
    sqlx::query("UPDATE sweeps SET updated_at = now() - interval '2 hours'").execute(&s.t.app.store.pool).await.unwrap();
    let before = balance(&s.cold).await;
    block(1).await;
    tokio::time::sleep(std::time::Duration::from_millis(1_100)).await;
    s.sweep(false).await;
    block(1).await;
    assert_eq!(balance(&s.cold).await, before + small);
    assert!(balance(&s.hot).await > 0);
    rpc("evm_setIntervalMining", json!([2])).await;
}
