//! The EVM watcher and sweeper against a scripted node: pruned state after a restart, a server that is
//! behind, and transactions that are not final yet.
#![cfg(feature = "evm")]

mod common;

use std::sync::{Arc, Mutex};

use alloy::{
    primitives::{Address, B256, U256, address},
    sol_types::SolEvent,
};
use axum::{Json, extract::State};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use turmite::{
    chains::{
        AssetContext, PaymentDriver,
        driver::WalletContext,
        evm::EvmDriver,
        evm_factory::{self, DepositFactory, NATIVE},
    },
    hot,
    worker::evm_sweeper,
};

const COLD: Address = address!("70997970C51812dc3A010C7d01b50e0d17dc79C8");
const TOKEN: Address = address!("A0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48");
/// Blocks whose state the node keeps, as a geth full node.
const KEPT: u64 = 128;
const ETHER: u128 = 1_000_000_000_000_000_000;

#[derive(Default)]
struct Node {
    tip: u64,
    /// The balance that every address has from a block on.
    balance: Vec<(u64, u128)>,
    /// (block, contract, topics, data)
    logs: Vec<(u64, Address, Vec<B256>, Vec<u8>)>,
    /// Receipt of every transaction: the block it is in.
    mined: Option<u64>,
}

type Shared = Arc<Mutex<Node>>;

fn hex(v: &Value) -> u64 {
    u64::from_str_radix(v.as_str().unwrap().trim_start_matches("0x"), 16).unwrap()
}

fn log(n: usize, l: &(u64, Address, Vec<B256>, Vec<u8>)) -> Value {
    json!({ "address": l.1, "topics": l.2, "data": format!("0x{}", alloy::primitives::hex::encode(&l.3)),
        "blockNumber": format!("{:#x}", l.0), "blockHash": B256::repeat_byte(1), "transactionHash": B256::repeat_byte(n as u8 + 2),
        "transactionIndex": "0x0", "logIndex": format!("{n:#x}"), "removed": false })
}

async fn handle(State(node): State<Shared>, Json(req): Json<Value>) -> Json<Value> {
    let n = node.lock().unwrap();
    let p = &req["params"];
    let result: Result<Value, String> = match req["method"].as_str().unwrap_or("") {
        "eth_chainId" => Ok(json!("0x7a69")),
        "eth_blockNumber" => Ok(json!(format!("{:#x}", n.tip))),
        "eth_getBalance" => {
            let block = if p[1] == "latest" { n.tip } else { hex(&p[1]) };
            if block + KEPT < n.tip {
                Err("missing trie node".into())
            } else {
                Ok(json!(format!("{:#x}", n.balance.iter().rfind(|(b, _)| *b <= block).map_or(0, |(_, v)| *v))))
            }
        }
        "eth_getBlockByNumber" => Ok(Value::Null),
        "eth_getLogs" => {
            let (from, to) = (hex(&p[0]["fromBlock"]), hex(&p[0]["toBlock"]));
            let contract: Address = serde_json::from_value(p[0]["address"].clone()).unwrap();
            let found = n.logs.iter().enumerate().filter(|(_, l)| l.1 == contract && (from..=to).contains(&l.0));
            Ok(found.map(|(i, l)| log(i, l)).collect())
        }
        "eth_getTransactionReceipt" => Ok(match n.mined {
            None => Value::Null,
            Some(block) => json!({ "transactionHash": p[0], "transactionIndex": "0x0", "blockHash": B256::repeat_byte(1),
                "blockNumber": format!("{block:#x}"), "from": COLD, "to": COLD, "cumulativeGasUsed": "0x5208", "gasUsed": "0x5208",
                "effectiveGasPrice": "0x1", "logsBloom": format!("0x{}", "0".repeat(512)), "status": "0x1", "type": "0x2",
                "contractAddress": null,
                "logs": n.logs.iter().enumerate().filter(|(_, l)| l.0 == block).map(|(i, l)| log(i, l)).collect::<Vec<_>>() }),
        }),
        "eth_getTransactionByHash" => Ok(Value::Null),
        other => Err(format!("method {other} not scripted")),
    };
    Json(match result {
        Ok(r) => json!({ "jsonrpc": "2.0", "id": req["id"], "result": r }),
        Err(m) => json!({ "jsonrpc": "2.0", "id": req["id"], "error": { "code": -32000, "message": m } }),
    })
}

/// An app and a scripted node as its Ethereum node (3 confirmations).
async fn setup() -> (common::TestApp, Shared, String) {
    let node: Shared = Arc::new(Mutex::new(Node { tip: 1_000, ..Default::default() }));
    let router = axum::Router::new().route("/", axum::routing::post(handle)).with_state(node.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let t = common::start(common::TestOptions { drivers: None, ..Default::default() }).await;
    sqlx::query("UPDATE network SET chain_id = 31337 WHERE chain = 'ethereum'").execute(&t.app.store.pool).await.unwrap();
    (t, node, url)
}

async fn driver(t: &common::TestApp, url: &str) -> EvmDriver {
    let eth = t.app.store.network_by_chain("ethereum").await.unwrap().unwrap();
    EvmDriver::connect(&eth, url, t.app.store.clone()).await.unwrap()
}

fn wallet() -> WalletContext {
    WalletContext { project_id: 1, address: Some(COLD.to_checksum(None)), ..Default::default() }
}

/// Move the tip, and wait out the driver's one-second cache of it.
async fn tip(node: &Shared, tip: u64) {
    node.lock().unwrap().tip = tip;
    tokio::time::sleep(std::time::Duration::from_millis(1_100)).await;
}

#[tokio::test]
async fn a_native_deposit_finishes_after_a_long_stop_of_the_worker() {
    let (t, node, url) = setup().await;
    let d = driver(&t, &url).await;
    let (w, eth) = (wallet(), AssetContext::native(18));
    let deposit = d.derive_deposit(&w, 1).await.unwrap().address;
    node.lock().unwrap().balance.push((1_004, ETHER));
    tip(&node, 1_005).await;
    let seen = d.observe(&w, &deposit, None, &eth).await.unwrap();
    assert_eq!((seen.len(), seen[0].amount, seen[0].confirmations), (1, Decimal::ONE, 2));

    // The worker stops for a day. The node no longer has the state of block 1004.
    let d = driver(&t, &url).await;
    tip(&node, 9_000).await;
    let seen = d.observe(&w, &deposit, None, &eth).await.unwrap();
    assert_eq!((seen.len(), seen[0].amount), (1, Decimal::ONE), "{seen:?}");
    assert!(seen[0].confirmations > 100);

    // A deposit that a reorg removed during the stop does not count.
    let gone = d.derive_deposit(&w, 2).await.unwrap().address;
    tip(&node, 9_001).await;
    assert_eq!(d.observe(&w, &gone, None, &eth).await.unwrap().len(), 1);
    node.lock().unwrap().balance.push((9_002, 0));
    tip(&node, 20_000).await;
    let seen = d.observe(&w, &gone, None, &eth).await.unwrap();
    assert_eq!(seen.iter().map(|o| o.amount).sum::<Decimal>(), Decimal::ZERO, "{seen:?}");
}

#[tokio::test]
async fn a_token_deposit_is_found_when_the_logs_come_late() {
    let (t, node, url) = setup().await;
    let d = driver(&t, &url).await;
    let w = wallet();
    let usdc = AssetContext { decimals: 6, contract_address: Some(TOKEN.to_checksum(None)) };
    let deposit = d.derive_deposit(&w, 1).await.unwrap().address;
    // One server of the provider has the tip, the one that answers the logs is 40 blocks behind.
    tip(&node, 1_060).await;
    assert!(d.observe(&w, &deposit, None, &usdc).await.unwrap().is_empty());
    let to: Address = deposit.parse().unwrap();
    let transfer = alloy::primitives::keccak256("Transfer(address,address,uint256)");
    let amount = U256::from(5_000_000u64).to_be_bytes::<32>().to_vec();
    let topics = vec![transfer, COLD.into_word(), to.into_word()];
    node.lock().unwrap().logs.push((1_030, TOKEN, topics.clone(), amount.clone()));
    // A look-alike token does not count.
    node.lock().unwrap().logs.push((1_031, address!("00000000000000000000000000000000000000ff"), topics, amount));
    let seen = d.observe(&w, &deposit, None, &usdc).await.unwrap();
    assert_eq!((seen.len(), seen[0].amount, seen[0].block_height), (1, Decimal::from(5), Some(1_030)));
}

/// A finished ETH payment of 0.1 with its deposit not swept. Returns (project, network, payment, deposit).
async fn finished_payment(t: &common::TestApp, url: &str) -> (i64, i64, i64, Address) {
    let store = &t.app.store;
    let eth = store.network_by_chain("ethereum").await.unwrap().unwrap().network_id;
    store.add_node(eth, "scripted", &t.app.sealer.seal_str("node_url", url), url, 0).await.unwrap();
    t.app.refresh_drivers().await.unwrap();
    let (pid, key) = t.project().await;
    let factory = evm_factory::factory_address(COLD).to_checksum(None);
    store.set_evm_cold_wallet(pid, &COLD.to_checksum(None), &factory).await.unwrap();
    let secret = hot::generate_secret("evm").unwrap();
    let address = hot::derive_address("evm", &secret, true).unwrap();
    let id = hot::store(&t.app, "evm", "hot", &address, &secret, None).await.unwrap();
    hot::assign(&t.app, pid, "evm", id).await.unwrap();
    let (status, p) = t.post("/v1/payment", &key, &json!({ "price_amount": 400, "price_currency": "usd", "pay_currency": "eth" })).await;
    assert_eq!(status, 201, "{p}");
    let id = common::pid(&p);
    assert!(store.credit_confirmed(id, "0.1".parse().unwrap(), true).await.unwrap().is_some());
    (pid, eth, id, p["pay_address"].as_str().unwrap().parse().unwrap())
}

async fn swept(t: &common::TestApp, id: i64) -> Decimal {
    sqlx::query_scalar("SELECT swept_gross FROM payments WHERE payment_id = $1").bind(id).fetch_one(&t.app.store.pool).await.unwrap()
}

fn flushed(block: u64, deposit: Address, amount: u128) -> (u64, Address, Vec<B256>, Vec<u8>) {
    let topics = vec![DepositFactory::Flushed::SIGNATURE_HASH, deposit.into_word(), NATIVE.into_word()];
    (block, evm_factory::factory_address(COLD), topics, U256::from(amount).to_be_bytes::<32>().to_vec())
}

#[tokio::test]
async fn an_empty_deposit_counts_as_swept_only_after_a_flush() {
    let (t, node, url) = setup().await;
    let (pid, eth, id, deposit) = finished_payment(&t, &url).await;
    // The node in use now is behind: it does not have the deposit yet.
    evm_sweeper::sweep_now(&t.app, pid, eth).await.unwrap();
    assert_eq!(swept(&t, id).await, Decimal::ZERO, "the funds are still at the deposit address");
    // Another person flushed it.
    node.lock().unwrap().logs.push(flushed(1_001, deposit, ETHER / 10));
    tip(&node, 1_010).await;
    evm_sweeper::sweep_now(&t.app, pid, eth).await.unwrap();
    assert_eq!(swept(&t, id).await, "0.1".parse().unwrap());
}

#[tokio::test]
async fn a_flush_settles_once_and_only_when_it_is_final() {
    let (t, node, url) = setup().await;
    let (pid, eth, id, deposit) = finished_payment(&t, &url).await;
    let pool = &t.app.store.pool;
    let txid = format!("{:#x}", B256::repeat_byte(7));
    sqlx::query(
        "INSERT INTO evm_txs (network_id, project_id, kind, factory, cold_wallet, from_address, nonce, txid, salts, status) \
         VALUES ($1, $2, 'flush', $3, $4, '0xhot', 1, $5, 1, 'broadcast')",
    )
    .bind(eth)
    .bind(pid)
    .bind(evm_factory::factory_address(COLD).to_checksum(None))
    .bind(COLD.to_checksum(None))
    .bind(&txid)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO sweeps (project_id, network_id, asset_network_id, payment_id, from_address, to_address, amount, status, txid) \
         SELECT project_id, network_id, asset_network_id, payment_id, $2, $3, 0.1, 'broadcast', $4 FROM payments WHERE payment_id = $1",
    )
    .bind(id)
    .bind(deposit.to_checksum(None))
    .bind(COLD.to_checksum(None))
    .bind(&txid)
    .execute(pool)
    .await
    .unwrap();
    {
        let mut n = node.lock().unwrap();
        n.logs.push(flushed(1_001, deposit, ETHER / 10));
        n.mined = Some(1_001);
    }
    // One of 3 confirmations: a reorg can still remove it.
    tip(&node, 1_001).await;
    evm_sweeper::sweep_now(&t.app, pid, eth).await.unwrap();
    assert_eq!(swept(&t, id).await, Decimal::ZERO);
    tip(&node, 1_003).await;
    // Two workers at the same moment.
    let (a, b) = tokio::join!(evm_sweeper::sweep_now(&t.app, pid, eth), evm_sweeper::sweep_now(&t.app, pid, eth));
    a.unwrap();
    b.unwrap();
    assert_eq!(swept(&t, id).await, "0.1".parse().unwrap(), "counted once");
    let status: String = sqlx::query_scalar("SELECT status FROM sweeps WHERE payment_id = $1").bind(id).fetch_one(pool).await.unwrap();
    assert_eq!(status, "confirmed");
}

#[tokio::test]
async fn two_installs_do_not_share_evm_salts() {
    let (a, b) = (common::start(Default::default()).await, common::start(Default::default()).await);
    let (x, y) = (a.app.store.next_family_index("evm").await.unwrap(), b.app.store.next_family_index("evm").await.unwrap());
    assert!(x.abs_diff(y) > 1_000_000, "{x} {y}");
    assert_eq!(a.app.store.next_family_index("evm").await.unwrap(), x + 1);
}
