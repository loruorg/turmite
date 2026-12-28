//! A read-only check of the drivers and the catalog against the real main networks, through public nodes. It
//! holds no key and sends no transaction. CI does not run it. Run it by hand, before a release and after a
//! change of a driver or of the catalog:
//!
//!   cargo test --test mainnet_check -- --ignored --nocapture
//!
//! For each network and public node: the driver accepts the chain, reads the height, and finds one recent real
//! transfer to a public address, with the right amount and confirmations, for the native coin and for each token
//! of the catalog. The expected amounts come from raw blocks and logs, not from the driver. A network passes when
//! one node passes every step. The lines show which nodes pass.
//!
//! Bitcoin: public nodes have no wallet calls, so only the chain, the height and the address derivation are
//! checked. Monero needs a wallet RPC on the main network (see `monero`).
#![cfg(feature = "all-chains")]

mod common;

use std::{future::Future, time::Duration};

use rust_decimal::Decimal;
use serde_json::{Value, json};
use turmite::{
    chains::{
        AssetContext, PaymentDriver,
        btc::{self, BtcDriver},
        driver::{Observation, WalletContext},
        evm::EvmDriver,
        sol::SolDriver,
        ton::TonDriver,
        tron::TronDriver,
        xmr::XmrDriver,
    },
    config::Mode,
    db::PgStore,
    domain::{AssetNetwork, Network},
};

type Check<T> = Result<T, String>;

fn text(e: impl std::fmt::Display) -> String {
    e.to_string().chars().take(220).collect()
}

async fn pause(ms: u64) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

/// A raw request, apart from the drivers. Waits and tries again when a free node limits the rate.
async fn ask(url: &str, body: Option<&Value>) -> Check<Value> {
    let http = reqwest::Client::builder().timeout(Duration::from_secs(30)).build().unwrap();
    let mut last = String::new();
    for attempt in 0..4 {
        pause(1_500 * attempt).await;
        let req = match body {
            Some(b) => http.post(url).json(b),
            None => http.get(url),
        };
        match req.send().await {
            Ok(r) if r.status().is_success() => return r.json().await.map_err(text),
            Ok(r) => last = format!("HTTP {}: {}", r.status(), text(r.text().await.unwrap_or_default())),
            Err(e) => last = text(e.without_url()),
        }
    }
    Err(last)
}

async fn rpc(url: &str, method: &str, params: Value) -> Check<Value> {
    let v = ask(url, Some(&json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }))).await?;
    match v.get("error").filter(|e| !e.is_null()) {
        Some(e) => Err(format!("{method}: {}", text(e))),
        None => Ok(v["result"].clone()),
    }
}

/// The driver's answer, tried again when a free node limits the rate.
async fn patient<T, F: Future<Output = turmite::Result<T>>>(call: impl Fn() -> F) -> Check<T> {
    let mut last = String::new();
    for attempt in 0..4 {
        pause(2_000 * attempt).await;
        match call().await {
            Ok(v) => return Ok(v),
            Err(e) => last = text(e),
        }
    }
    Err(last)
}

/// Deposits at a public address, as the driver sees them.
async fn watch(driver: &dyn PaymentDriver, address: &str, asset: &AssetContext) -> Check<Vec<Observation>> {
    let w = WalletContext::default();
    patient(|| driver.observe(&w, address, None, asset)).await
}

/// The mainnet catalog as an install gets it.
async fn catalog(chain: &str) -> (PgStore, Network, Vec<AssetNetwork>) {
    let store = PgStore::connect(&common::fresh_database("turmite_mainnet").await).await.unwrap();
    store.seed_catalog(Mode::Mainnet).await.unwrap();
    let network = store.network_by_chain(chain).await.unwrap().unwrap();
    let assets = store.list_asset_networks().await.unwrap().into_iter().filter(|a| a.network.chain == chain).collect();
    (store, network, assets)
}

/// Print one line per step. True when every step passed.
fn report(chain: &str, url: &str, steps: Vec<(String, Check<String>)>) -> bool {
    for (step, result) in &steps {
        match result {
            Ok(detail) => println!("PASS {chain:9} {url} | {step}: {detail}"),
            Err(e) => println!("FAIL {chain:9} {url} | {step}: {e}"),
        }
    }
    steps.iter().all(|(_, r)| r.is_ok())
}

/// The driver must have seen `txid` with `amount` and at least `confirmations`.
fn expect(seen: &[Observation], txid: &str, amount: Decimal, confirmations: i32) -> Check<String> {
    let Some(o) = seen.iter().find(|o| o.txid == txid) else {
        return Err(format!("{txid} is missing: {:?}", seen.iter().map(|o| (&o.txid, o.amount)).take(5).collect::<Vec<_>>()));
    };
    if o.amount != amount || o.confirmations < confirmations {
        return Err(format!("{txid}: {} with {} confirmations, not {amount} with {confirmations}", o.amount, o.confirmations));
    }
    Ok(format!("{} with {} confirmations in {txid}", o.amount.normalize(), o.confirmations))
}

async fn decimals(driver: &dyn PaymentDriver, an: &AssetNetwork) -> Check<String> {
    let contract = an.contract_address.as_deref().unwrap_or_default();
    match patient(|| driver.token_decimals(contract)).await? {
        d if d as i32 == an.decimals => Ok(format!("{d} decimals at {contract}")),
        d => Err(format!("the chain says {d} decimals, the catalog {}", an.decimals)),
    }
}

// ---- EVM ---------------------------------------------------------------------------------------

fn number(v: &Value) -> u128 {
    v.as_str().and_then(|s| u128::from_str_radix(s.trim_start_matches("0x"), 16).ok()).unwrap_or(0)
}

fn hex(n: u64) -> String {
    format!("{n:#x}")
}

const TRANSFER: &str = "0xddf252ad1be2c89b69c2b068fc378daa952ba7f163c4a11628f55a4df523b3ef";
const COLD: &str = "0x70997970C51812dc3A010C7d01b50e0d17dc79C8";

/// Watch a public address as if it was a deposit address made at block `from`.
async fn evm_observe(store: &PgStore, driver: &EvmDriver, to: &str, from: u64, asset: &AssetContext) -> Check<Vec<Observation>> {
    let key = to.to_ascii_lowercase();
    store.insert_evm_deposit(driver.network_id(), &key, &COLD.to_ascii_lowercase(), COLD, 1, from as i64).await.map_err(text)?;
    let w = WalletContext { address: Some(COLD.into()), ..Default::default() };
    patient(|| driver.observe(&w, to, None, asset)).await
}

async fn evm_native(store: &PgStore, driver: &EvmDriver, url: &str) -> Check<String> {
    let tip = number(&rpc(url, "eth_blockNumber", json!([])).await?) as u64;
    let mut probes = 0;
    for b in (tip - 60..tip - 6).rev() {
        let block = rpc(url, "eth_getBlockByNumber", json!([hex(b), true])).await?;
        for tx in block["transactions"].as_array().into_iter().flatten() {
            let (Some(to), value) = (tx["to"].as_str(), number(&tx["value"])) else { continue };
            if value == 0 || tx["input"] != "0x" {
                continue;
            }
            probes += 1;
            if probes > 150 {
                return Err("no new address with one payment in 150 transfers".into());
            }
            // A deposit address is new: nothing before the payment, and only the payment after it.
            if number(&rpc(url, "eth_getBalance", json!([to, hex(b - 1)])).await?) != 0
                || number(&rpc(url, "eth_getBalance", json!([to, "latest"])).await?) != value
            {
                continue;
            }
            let seen = evm_observe(store, driver, to, b, &AssetContext::native(18)).await?;
            let amount = Decimal::from_i128_with_scale(value as i128, 18);
            return expect(&seen, tx["hash"].as_str().unwrap_or_default(), amount, (tip - b) as i32);
        }
    }
    Err("no new address with one payment in 54 blocks".into())
}

async fn evm_token(store: &PgStore, driver: &EvmDriver, url: &str, an: &AssetNetwork) -> Check<String> {
    let asset = AssetContext::from_asset_network(an);
    let tip = number(&rpc(url, "eth_blockNumber", json!([])).await?) as u64;
    let (from, to) = (tip - 30, tip - 10);
    let filter = json!([{ "address": an.contract_address, "topics": [TRANSFER], "fromBlock": hex(from), "toBlock": hex(to) }]);
    let logs = rpc(url, "eth_getLogs", filter).await?;
    let mut last = "no transfer in 20 blocks".to_string();
    for l in logs.as_array().into_iter().flatten().filter(|l| number(&l["data"]) > 0).take(3) {
        let recipient = format!("0x{}", &l["topics"][2].as_str().unwrap_or_default()[26..]);
        let block = number(&l["blockNumber"]) as u64;
        let seen = evm_observe(store, driver, &recipient, block, &asset).await?;
        let key = format!("{}:{}", l["transactionHash"].as_str().unwrap_or_default(), number(&l["logIndex"]));
        let one: Vec<_> = seen.into_iter().filter(|o| o.chain_tx_key == key).collect();
        let amount = Decimal::from_i128_with_scale(number(&l["data"]) as i128, an.decimals as u32);
        match expect(&one, l["transactionHash"].as_str().unwrap_or_default(), amount, (tip - block) as i32) {
            Ok(ok) => return Ok(ok),
            Err(e) => last = e,
        }
    }
    Err(last)
}

async fn evm_network(chain: &str, urls: &[&str]) {
    let mut passed = 0;
    for url in urls {
        let (store, network, assets) = catalog(chain).await;
        let driver = match patient(|| EvmDriver::connect(&network, url, store.clone())).await {
            Ok(d) => d,
            Err(e) => {
                report(chain, url, vec![("connect".into(), Err(e))]);
                continue;
            }
        };
        let mut steps = vec![
            ("height".into(), patient(|| driver.tip_height()).await.map(|h| h.to_string())),
            ("fees".into(), patient(|| driver.fees()).await.map(|(max, _)| format!("up to {} gwei", max as f64 / 1e9))),
        ];
        for an in &assets {
            if an.is_native() {
                steps.push((an.ticker.clone(), evm_native(&store, &driver, url).await));
            } else {
                steps.push((format!("{} contract", an.ticker), decimals(&driver, an).await));
                steps.push((an.ticker.clone(), evm_token(&store, &driver, url, an).await));
            }
        }
        // Another main network must refuse this node.
        let mut other = network.clone();
        other.chain_id = Some(424_242);
        let refused = EvmDriver::connect(&other, url, store.clone()).await.is_err();
        steps.push(("wrong chain id".into(), if refused { Ok("refused".into()) } else { Err("accepted".into()) }));
        passed += usize::from(report(chain, url, steps));
    }
    assert!(passed > 0, "{chain}: no public node passed every step");
}

#[tokio::test]
#[ignore = "reads the main network"]
async fn ethereum() {
    evm_network("ethereum", &["https://ethereum-rpc.publicnode.com", "https://rpc.flashbots.net", "https://eth.drpc.org"]).await;
}

#[tokio::test]
#[ignore = "reads the main network"]
async fn base() {
    evm_network("base", &["https://base-rpc.publicnode.com", "https://mainnet.base.org", "https://base.drpc.org"]).await;
}

#[tokio::test]
#[ignore = "reads the main network"]
async fn polygon() {
    evm_network("polygon", &["https://polygon-bor-rpc.publicnode.com", "https://polygon.drpc.org"]).await;
}

#[tokio::test]
#[ignore = "reads the main network"]
async fn bsc() {
    evm_network("bsc", &["https://bsc-rpc.publicnode.com", "https://bsc-dataseed.bnbchain.org", "https://bsc.drpc.org"]).await;
}

// ---- Solana ------------------------------------------------------------------------------------

/// Few enough transactions to read all of them from a free node.
async fn sol_quiet(url: &str, account: &str) -> Check<bool> {
    pause(300).await;
    let sigs = rpc(url, "getSignaturesForAddress", json!([account, { "limit": 12, "commitment": "finalized" }])).await?;
    Ok(sigs.as_array().is_some_and(|s| s.len() < 10))
}

/// A recent block with every transaction.
async fn sol_block(url: &str) -> Check<Value> {
    let tip = rpc(url, "getSlot", json!([{ "commitment": "finalized" }])).await?.as_u64().unwrap_or(0);
    let slots = rpc(url, "getBlocks", json!([tip - 20, tip - 5])).await?;
    let slot = slots.as_array().and_then(|s| s.last()).cloned().ok_or("no block")?;
    let options = json!({ "encoding": "json", "transactionDetails": "full", "rewards": false, "maxSupportedTransactionVersion": 1 });
    rpc(url, "getBlock", json!([slot, options])).await
}

/// A SOL payment in a transaction of format `version` (`"legacy"`, 0 or 1).
async fn sol_native(driver: &SolDriver, url: &str, version: &Value) -> Check<String> {
    let block = sol_block(url).await?;
    let mut tries = 0;
    for t in block["transactions"].as_array().into_iter().flatten().filter(|t| t["version"] == *version && t["meta"]["err"].is_null()) {
        let keys = t["transaction"]["message"]["accountKeys"].as_array().cloned().unwrap_or_default();
        let (pre, post) = (&t["meta"]["preBalances"], &t["meta"]["postBalances"]);
        let signers = t["transaction"]["message"]["header"]["numRequiredSignatures"].as_u64().unwrap_or(1) as usize;
        for (i, key) in keys.iter().enumerate().skip(signers) {
            let delta = post[i].as_i64().unwrap_or(0) - pre[i].as_i64().unwrap_or(0);
            let to = key.as_str().unwrap_or_default();
            if delta <= 0 || tries >= 15 {
                continue;
            }
            tries += 1;
            if !sol_quiet(url, to).await? {
                continue;
            }
            let seen = watch(driver, to, &AssetContext::native(9)).await?;
            let sig = t["transaction"]["signatures"][0].as_str().unwrap_or_default();
            return expect(&seen, sig, Decimal::from_i128_with_scale(delta.into(), 9), 32);
        }
    }
    Err("no payment to a quiet address in the block".into())
}

/// The driver's view of a token payment in transaction `t`, when it went to a quiet associated account.
async fn sol_token_payment(driver: &SolDriver, url: &str, t: &Value, an: &AssetNetwork) -> Check<Option<String>> {
    let mint = an.contract_address.as_deref().unwrap_or_default();
    let amount_of = |list: &Value, index: &Value| -> i128 {
        let entry = list.as_array().into_iter().flatten().find(|b| b["accountIndex"] == *index && b["mint"] == mint);
        entry.and_then(|b| b["uiTokenAmount"]["amount"].as_str()?.parse().ok()).unwrap_or(0)
    };
    let (pre, post) = (&t["meta"]["preTokenBalances"], &t["meta"]["postTokenBalances"]);
    for b in post.as_array().into_iter().flatten().filter(|b| b["mint"] == mint) {
        let delta = amount_of(post, &b["accountIndex"]) - amount_of(pre, &b["accountIndex"]);
        let owner = b["owner"].as_str().unwrap_or_default();
        if delta <= 0 || owner.is_empty() || !sol_quiet(url, &patient(|| driver.token_account(owner, mint)).await?).await? {
            continue;
        }
        let seen = watch(driver, owner, &AssetContext::from_asset_network(an)).await?;
        let sig = t["transaction"]["signatures"][0].as_str().unwrap_or_default();
        // The tokens can be in another account of the owner than the associated one.
        if seen.iter().any(|o| o.txid == sig) {
            return expect(&seen, sig, Decimal::from_i128_with_scale(delta, an.decimals as u32), 32).map(Some);
        }
    }
    Ok(None)
}

async fn sol_token(driver: &SolDriver, url: &str, an: &AssetNetwork) -> Check<String> {
    let mint = an.contract_address.as_deref().unwrap_or_default();
    let holds = |t: &Value| t["meta"]["postTokenBalances"].as_array().is_some_and(|l| l.iter().any(|b| b["mint"] == mint));
    for _ in 0..3 {
        let block = sol_block(url).await?;
        let payments = block["transactions"].as_array().into_iter().flatten().filter(|t| t["meta"]["err"].is_null() && holds(t));
        // Few accounts: not a swap.
        for t in payments.filter(|t| t["meta"]["postTokenBalances"].as_array().is_some_and(|l| l.len() <= 2)).take(12) {
            if let Some(ok) = sol_token_payment(driver, url, t, an).await? {
                return Ok(ok);
            }
        }
    }
    // Wallets name the mint in each transfer.
    let recent = rpc(url, "getSignaturesForAddress", json!([mint, { "limit": 400, "commitment": "finalized" }])).await?;
    for s in recent.as_array().into_iter().flatten().filter(|s| s["err"].is_null()).step_by(10) {
        pause(250).await;
        let options = json!({ "encoding": "json", "commitment": "finalized", "maxSupportedTransactionVersion": 1 });
        let t = rpc(url, "getTransaction", json!([s["signature"], options])).await?;
        if let Some(ok) = sol_token_payment(driver, url, &t, an).await? {
            return Ok(ok);
        }
    }
    Err("no transfer to a quiet address in 3 blocks and 400 transactions".into())
}

#[tokio::test]
#[ignore = "reads the main network"]
async fn solana() {
    let mut passed = 0;
    for url in ["https://solana-rpc.publicnode.com", "https://api.mainnet-beta.solana.com"] {
        let (_, network, assets) = catalog("solana").await;
        let driver = match patient(|| SolDriver::connect(url, None, false, network.confirmations_required)).await {
            Ok(d) => d,
            Err(e) => {
                report("solana", url, vec![("connect".into(), Err(e))]);
                continue;
            }
        };
        let mut steps = vec![("height".to_string(), patient(|| driver.tip_height()).await.map(|h| h.to_string()))];
        for an in assets.iter().filter(|a| !a.is_native()) {
            steps.push((format!("{} contract", an.ticker), decimals(&driver, an).await));
        }
        for version in [json!("legacy"), json!(0), json!(1)] {
            let mut result = sol_native(&driver, url, &version).await;
            for _ in 0..3 {
                if result.is_err() {
                    result = sol_native(&driver, url, &version).await;
                }
            }
            steps.push((format!("sol, format {version}"), result));
        }
        for an in assets.iter().filter(|a| !a.is_native()) {
            steps.push((an.ticker.clone(), sol_token(&driver, url, an).await));
        }
        let refused = SolDriver::connect(url, None, true, 1).await.is_err();
        steps.push(("testnet mode".into(), if refused { Ok("refused".into()) } else { Err("accepted".into()) }));
        passed += usize::from(report("solana", url, steps));
    }
    assert!(passed > 0, "solana: no public node passed every step");
}

// ---- Tron --------------------------------------------------------------------------------------

/// Raw blocks come from here, also for the check of another node.
const TRON_BLOCKS: &str = "https://tron-rpc.publicnode.com";

/// (transaction, recipient, amount in base units) of the transfers in a block.
fn tron_transfers(block: &Value, contract: Option<&str>) -> Vec<(String, String, u128)> {
    let mut out = Vec::new();
    for t in block["transactions"].as_array().into_iter().flatten().filter(|t| t["ret"][0]["contractRet"] == "SUCCESS") {
        let c = &t["raw_data"]["contract"][0];
        let v = &c["parameter"]["value"];
        let id = t["txID"].as_str().unwrap_or_default().to_string();
        match contract {
            None if c["type"] == "TransferContract" => {
                out.push((id, v["to_address"].as_str().unwrap_or_default().into(), v["amount"].as_u64().unwrap_or(0).into()));
            }
            Some(token) if c["type"] == "TriggerSmartContract" && v["contract_address"] == token => {
                let data = v["data"].as_str().unwrap_or_default();
                if data.len() >= 136 && data.starts_with("a9059cbb") {
                    let amount = u128::from_str_radix(&data[104..136], 16).unwrap_or(0);
                    out.push((id, base58(&format!("41{}", &data[32..72])), amount));
                }
            }
            _ => {}
        }
    }
    // Large round amounts go between exchanges, whose addresses have too many transfers to read.
    out.retain(|(_, _, a)| *a > 1_000_000 && *a < 2_000_000_000);
    out
}

fn base58(address: &str) -> String {
    use sha2::{Digest, Sha256};
    let raw = alloy::primitives::hex::decode(address).unwrap();
    let sum = Sha256::digest(Sha256::digest(&raw));
    bs58::encode([raw.as_slice(), &sum[..4]].concat()).into_string()
}

async fn tron_asset(driver: &TronDriver, an: &AssetNetwork) -> Check<String> {
    let path = |p: &str| format!("{TRON_BLOCKS}{p}");
    let solid = ask(&path("/walletsolidity/getnowblock"), Some(&json!({}))).await?;
    let number = solid["block_header"]["raw_data"]["number"].as_u64().ok_or("no solid block")? - 20;
    let block = ask(&path("/wallet/getblockbynum"), Some(&json!({ "num": number, "visible": true }))).await?;
    let mut last = "no transfer in the block".to_string();
    for (txid, to, units) in tron_transfers(&block, an.contract_address.as_deref()).into_iter().take(12) {
        let amount = Decimal::from_i128_with_scale(units as i128, an.decimals as u32);
        let asset = AssetContext::from_asset_network(an);
        if !driver.is_indexed() {
            // Balances only: an address that has just this payment.
            if patient(|| driver.deposit_balance(&to, &asset)).await? != amount {
                last = "no address with only one payment in the block".into();
                continue;
            }
        }
        pause(1_000).await;
        let w = WalletContext::default();
        let look = driver.observe(&w, &to, None, &asset);
        let seen = match tokio::time::timeout(Duration::from_secs(20), look).await {
            Ok(Ok(seen)) => seen,
            Ok(Err(e)) => {
                last = text(e);
                continue;
            }
            Err(_) => {
                last = "too many transfers at the address".into();
                continue;
            }
        };
        let txid = if driver.is_indexed() { txid } else { seen.first().map(|o| o.txid.clone()).unwrap_or_default() };
        match expect(&seen, &txid, amount, 19) {
            Ok(ok) => return Ok(ok),
            Err(e) => last = e,
        }
    }
    Err(last)
}

#[tokio::test]
#[ignore = "reads the main network"]
async fn tron() {
    let mut passed = 0;
    for url in ["https://api.trongrid.io", "https://tron-rpc.publicnode.com"] {
        let (_, network, assets) = catalog("tron").await;
        let driver = match patient(|| TronDriver::connect(url, None, false, network.confirmations_required)).await {
            Ok(d) => d,
            Err(e) => {
                report("tron", url, vec![("connect".into(), Err(e))]);
                continue;
            }
        };
        let mut steps = vec![
            ("height".to_string(), patient(|| driver.tip_height()).await.map(|h| h.to_string())),
            ("history".to_string(), Ok(if driver.is_indexed() { "lists transfers" } else { "balances only" }.to_string())),
        ];
        for an in &assets {
            if !an.is_native() {
                steps.push((format!("{} contract", an.ticker), decimals(&driver, an).await));
            }
            let mut result = Err(String::new());
            for _ in 0..4 {
                result = tron_asset(&driver, an).await;
                if result.is_ok() {
                    break;
                }
            }
            steps.push((an.ticker.clone(), result));
        }
        let refused = TronDriver::connect(url, None, true, 1).await.is_err();
        steps.push(("testnet mode".into(), if refused { Ok("refused".into()) } else { Err("accepted".into()) }));
        passed += usize::from(report("tron", url, steps));
    }
    assert!(passed > 0, "tron: no public node passed every step");
}

// ---- TON ---------------------------------------------------------------------------------------

async fn ton_transfer(driver: &TonDriver, url: &str) -> Check<String> {
    let get = |path: String| async move {
        pause(1_200).await;
        ask(&format!("{url}/{path}"), None).await.map(|v| v["result"].clone())
    };
    let seqno = get("getMasterchainInfo".into()).await?["last"]["seqno"].as_u64().ok_or("no seqno")?;
    let mut last = "no transfer in 5 blocks".to_string();
    for back in 5..10 {
        let shards = get(format!("shards?seqno={}", seqno - back)).await?;
        let s = &shards["shards"][0];
        let shard = s["shard"].as_str().unwrap_or_default();
        let list = get(format!("getBlockTransactions?workchain=0&shard={shard}&seqno={}&count=15", s["seqno"])).await?;
        for t in list["transactions"].as_array().into_iter().flatten() {
            let account = t["account"].as_str().unwrap_or_default();
            let hash = t["hash"].as_str().unwrap_or_default();
            let txs = get(format!("getTransactions?address={account}&limit=5")).await?;
            let Some(tx) = txs.as_array().into_iter().flatten().find(|x| x["transaction_id"]["hash"] == hash) else { continue };
            let value: i128 = tx["in_msg"]["value"].as_str().and_then(|v| v.parse().ok()).unwrap_or(0);
            let from = tx["in_msg"]["source"].as_str().unwrap_or_default();
            if value == 0 || from.is_empty() || tx["out_msgs"].as_array().is_some_and(|m| !m.is_empty()) {
                continue;
            }
            let seen = watch(driver, account, &AssetContext::native(9)).await?;
            match expect(&seen, hash, Decimal::from_i128_with_scale(value, 9), 1) {
                Ok(ok) => return Ok(ok),
                Err(e) => last = e,
            }
        }
    }
    Err(last)
}

#[tokio::test]
#[ignore = "reads the main network"]
async fn ton() {
    let url = "https://toncenter.com/api/v2";
    let driver = patient(|| TonDriver::connect(url, None, false, 1)).await.unwrap();
    pause(1_200).await;
    let steps = vec![
        ("height".to_string(), patient(|| driver.tip_height()).await.map(|h| h.to_string())),
        ("ton".to_string(), ton_transfer(&driver, url).await),
        ("testnet mode".to_string(), {
            pause(1_200).await;
            let e = TonDriver::connect(url, None, true, 1).await.err().map(text).unwrap_or_default();
            if e.contains("mainnet") { Ok("refused".into()) } else { Err(format!("accepted, or: {e}")) }
        }),
    ];
    assert!(report("ton", url, steps));
}

// ---- Bitcoin and Monero --------------------------------------------------------------------------

/// Not covered: finding a deposit. It needs the wallet calls of an own synced bitcoind (`btc_regtest` covers it).
#[tokio::test]
#[ignore = "reads the main network"]
async fn bitcoin() {
    // The public test vector of BIP84.
    const ZPUB: &str = "zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs";
    const FIRST: &str = "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu";
    let url = "https://bitcoin-rpc.publicnode.com";
    let driver = patient(|| BtcDriver::connect(url, None, None, false)).await.unwrap();
    let descriptor = btc::receive_descriptor(&btc::parse_xpub(ZPUB, true).unwrap());
    let derived = rpc(url, "deriveaddresses", json!([descriptor, [0, 0]])).await;
    let steps = vec![
        ("height".to_string(), patient(|| driver.tip_height()).await.map(|h| h.to_string())),
        (
            "address".to_string(),
            match derived {
                Ok(v) if v[0] == FIRST => Ok(FIRST.to_string()),
                other => Err(format!("{other:?}")),
            },
        ),
        (
            "validate".to_string(),
            match patient(|| driver.validate_address(FIRST)).await {
                Ok(true) => Ok("valid".into()),
                other => Err(format!("{other:?}")),
            },
        ),
        ("testnet mode".to_string(), {
            let refused = BtcDriver::connect(url, None, None, true).await.is_err();
            if refused { Ok("refused".into()) } else { Err("accepted".into()) }
        }),
    ];
    assert!(report("bitcoin", url, steps));
}

/// Needs a wallet RPC on the main network with a public node behind it, for example:
///
///   docker run --rm -p 127.0.0.1:28088:28088 -e RPC_EXPOSE_UNAUTHENTICATED=1 \
///     ghcr.io/sethforprivacy/simple-monero-wallet-rpc:v0.18.5.4 --daemon-address=node.sethforprivacy.com:18089 \
///     --untrusted-daemon --rpc-bind-port=28088 --disable-rpc-login --wallet-dir=/home/monero/wallet
///
/// The wallet is the donation wallet of the Monero project. The project publishes its view key, so that everybody can
/// read the donations.
#[tokio::test]
#[ignore = "reads the main network"]
async fn monero() {
    const WALLET_RPC: &str = "http://127.0.0.1:28088";
    const NODE: &str = "http://node.sethforprivacy.com:18089";
    const PRIMARY: &str = "44AFFq5kSiGBoZ4NMDwYtN18obc8AemS33DBLWs3H7otXft3XjrpDtQGv7SqSsaBYBb98uNbr2VBBEt7f2wfn3RVGQBEP3A";
    const VIEW_KEY: &str = "f359631075708155cc3d92a32b75a7d02a5dcf27756707b47a2b31b21c389501";
    const DONATIONS: &str = "888tNkZrPN6JsEgekjMnABU4TBzc2Dt29EPAvkRxbANsAnjyPbb3iQ1YBRk1UXcdRsiKc9dhwMVgN5S9cQUiyoogDavup3H";
    let driver = XmrDriver::connect(WALLET_RPC, false).await.expect("a wallet RPC on 127.0.0.1:28088, see the comment of this test");
    let height = ask(&format!("{NODE}/get_info"), None).await.unwrap()["height"].as_i64().unwrap();
    let w = WalletContext {
        project_id: 1,
        address: Some(PRIMARY.into()),
        view_key: Some(zeroize::Zeroizing::new(VIEW_KEY.into())),
        restore_height: Some(height - 1_500),
        ..Default::default()
    };
    let seen = driver.observe(&w, DONATIONS, None, &AssetContext::native(12)).await.map_err(text);
    let donation = seen.and_then(|seen| {
        let o = seen.into_iter().find(|o| o.confirmations >= 10).ok_or("no donation in about two days")?;
        let expected = height - o.block_height.unwrap_or(0);
        if (expected - i64::from(o.confirmations)).abs() > 20 {
            return Err(format!("{} confirmations, not about {expected}", o.confirmations));
        }
        Ok(format!("{} with {} confirmations in {}", o.amount, o.confirmations, o.txid))
    });
    let steps = vec![
        (
            "height".to_string(),
            match driver.tip_height().await {
                Ok(h) if (h - height).abs() < 20 => Ok(h.to_string()),
                other => Err(format!("{other:?}, the node says {height}")),
            },
        ),
        ("xmr".to_string(), donation),
    ];
    assert!(report("monero", NODE, steps));
}
