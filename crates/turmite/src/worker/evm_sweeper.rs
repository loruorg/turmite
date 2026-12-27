//! EVM sweeper: moves the funds at deposit contracts to the cold wallet in batches.
//!
//! Per project, network and factory it takes the payments with credited funds that are not swept and sends
//! one `flush(salts, tokens)` from the project's EVM hot wallet. It deploys the factory first when the chain
//! has no code at its address. The hot key only pays gas: `flush` can only send to the cold wallet fixed in
//! the factory.
//!
//! A batch goes out when gas is at most 2% of its value, when it is worth 1000 USD or more, when it is
//! full, or when its oldest payment waited 6 hours. It never goes out while gas is more than 20% of its
//! value: the funds stay at the deposit addresses, which can only pay the cold wallet.

use std::{
    collections::{BTreeMap, HashMap, HashSet, hash_map::Entry},
    str::FromStr,
    time::Duration,
};

use alloy::{
    primitives::{Address, B256, Bytes, U256},
    rpc::types::TransactionReceipt,
    signers::local::PrivateKeySigner,
};
use chrono::Utc;
use rust_decimal::Decimal;

use crate::{
    app::App,
    chains::{
        evm::{self, EvmDriver},
        evm_factory::{self, CREATE2_DEPLOYER, DepositFactory, MAX_SALTS_PER_FLUSH, NATIVE},
    },
    db::{EvmAttempt, EvmCall, EvmSweepCandidate, EvmTxRow, PgStore},
    domain::{AssetNetwork, Network},
    error::{Error, Result},
    hot::HotKey,
    payouts::evm::Fees,
};

const PASS_INTERVAL: Duration = Duration::from_secs(30);
/// Flush at once when gas is at most this part of the value.
const CHEAP: Decimal = Decimal::from_parts(2, 0, 0, false, 2);
/// Never flush when gas is more than this part of the value.
const MAX_GAS_SHARE: Decimal = Decimal::from_parts(20, 0, 0, false, 2);
/// Flush a batch worth this much (USD) even when gas is above `CHEAP`.
const BIG_BATCH_USD: i64 = 1_000;
/// Flush a batch whose oldest payment waited this long.
const MAX_WAIT_HOURS: i64 = 6;
const RECEIPT_WAIT: Duration = Duration::from_secs(45);
/// A transaction that is in no block after this long is sent again, with higher fees when the network asks for more.
const RESEND_AFTER_SECS: i64 = 180;
/// A transaction whose nonce another one used, or that a node dropped and 0.1.0 made, fails after this long.
const DROPPED_MINUTES: i64 = 15;
/// Gas of a transfer to an own address: the cheapest way to use a nonce.
const CANCEL_GAS: i64 = 21_000;
/// Gas guess per salt and per token for a flush before the factory exists (a first flush also deploys the clone).
const GUESS_GAS_PER_SALT: u64 = 100_000;
const GUESS_GAS_PER_TOKEN: u64 = 30_000;

pub fn spawn(app: App) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(PASS_INTERVAL);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            interval.tick().await;
            pass(&app).await;
        }
    });
}

/// One pass over every connected EVM network.
pub async fn pass(app: &App) {
    if app.hot_identity().is_none() {
        return;
    }
    let Ok(networks) = app.store.list_networks().await else { return };
    let drivers = app.drivers();
    for n in networks.iter().filter(|n| n.family == "evm" && n.is_enabled) {
        let Some(d) = drivers.get(&n.chain) else { continue };
        let Some(drv) = d.as_any().and_then(|a| a.downcast_ref::<EvmDriver>()) else { continue };
        if let Err(e) = run(app, n, drv, None).await {
            tracing::warn!(network = %n.code, error = %e, "EVM sweep pass failed");
        }
    }
}

/// Sweep a project's deposits on one network now, without waiting for a batch to fill.
/// The 20% gas rule still applies. Returns the flush transaction hashes.
pub async fn sweep_now(app: &App, project_id: i64, network_id: i64) -> Result<Vec<String>> {
    let n = app.store.network(network_id).await?;
    let drivers = app.drivers();
    let d = drivers.get(&n.chain).ok_or_else(|| Error::Unavailable(format!("{} is not connected.", n.name)))?;
    let drv = d
        .as_any()
        .and_then(|a| a.downcast_ref::<EvmDriver>())
        .ok_or_else(|| Error::Unavailable(format!("{} has no EVM driver.", n.name)))?;
    run(app, &n, drv, Some(project_id)).await
}

async fn run(app: &App, n: &Network, drv: &EvmDriver, now_for: Option<i64>) -> Result<Vec<String>> {
    reconcile(app, n, drv).await?;
    send_queued_deploys(app, n, drv).await?;
    let assets: Vec<AssetNetwork> =
        app.store.list_asset_networks().await?.into_iter().filter(|a| a.network.network_id == n.network_id).collect();
    let mut groups: BTreeMap<(i64, String), Vec<EvmSweepCandidate>> = BTreeMap::new();
    for c in app.store.evm_sweep_candidates(n.network_id, now_for).await? {
        groups.entry((c.project_id, c.factory.clone())).or_default().push(c);
    }
    let mut sent = Vec::new();
    for ((project_id, factory), batch) in groups {
        match flush_batch(app, n, drv, &assets, project_id, batch, now_for.is_some()).await {
            Ok(Some(txid)) => sent.push(txid),
            Ok(None) => {}
            Err(e) => tracing::warn!(network = %n.code, project_id, factory, error = %e, "EVM flush failed; retrying later"),
        }
    }
    Ok(sent)
}

fn parse(a: &str) -> Result<Address> {
    Address::from_str(a).map_err(|e| Error::Internal(format!("bad address {a}: {e}")))
}

fn signer_for(key: &HotKey) -> Result<PrivateKeySigner> {
    let signer = PrivateKeySigner::from_slice(&key.secret).map_err(|e| Error::Internal(format!("EVM hot key: {e}")))?;
    if Some(signer.address()) != Address::from_str(&key.address).ok() {
        return Err(Error::Internal(format!("hot wallet {} does not match its key", key.hot_wallet_id)));
    }
    Ok(signer)
}

/// Settle broadcast transactions that have a receipt, and send the stuck ones again.
async fn reconcile(app: &App, n: &Network, drv: &EvmDriver) -> Result<()> {
    for t in app.store.open_evm_txs(n.network_id).await?.into_iter().filter(|t| t.status == "broadcast") {
        let attempts = PgStore::evm_attempts(&mut *app.store.pool.acquire().await?, t.evm_tx_id).await?;
        let old = t.updated_at < Utc::now() - chrono::Duration::minutes(DROPPED_MINUTES);
        if attempts.is_empty() {
            // A row of 0.1.0: its call is not stored.
            let Some(hash) = t.txid.as_deref().and_then(|h| B256::from_str(h).ok()) else { continue };
            match drv.receipt(hash).await? {
                Some(r) => settle(app, n, drv, &t, &r).await?,
                None if old && !drv.tx_known(hash).await? => fail(app, n, &t, "dropped by the node").await?,
                None => {}
            }
            continue;
        }
        if settle_mined(app, n, drv, &t, &attempts).await? {
            continue;
        }
        let (Some(from), Some(nonce)) = (t.from_address.as_deref(), t.nonce) else { continue };
        if drv.mined_nonce(parse(from)?).await? > nonce as u64 {
            // The node can have the block and not the receipt yet: wait before this verdict.
            if old {
                fail(app, n, &t, "another transaction used its nonce").await?;
            }
        } else if t.updated_at < Utc::now() - chrono::Duration::seconds(RESEND_AFTER_SECS)
            && let Err(e) = resend(app, n, drv, &t, &attempts).await
        {
            tracing::warn!(network = %n.code, txid = ?t.txid, error = %e, "sending an EVM transaction again failed; trying later");
        }
    }
    Ok(())
}

/// Settle the form of a transaction that is in a block. False when none is.
async fn settle_mined(app: &App, n: &Network, drv: &EvmDriver, t: &EvmTxRow, attempts: &[EvmAttempt]) -> Result<bool> {
    for a in attempts.iter().rev() {
        let Some(r) = drv.receipt(parse_hash(&a.txid)?).await? else { continue };
        if a.cancels {
            if is_final(n, drv, &r).await? {
                fail(app, n, t, "it cost too much, and payouts waited behind it").await?;
            }
            return Ok(true);
        }
        let mut t = t.clone();
        if let Some(shown) = t.txid.replace(a.txid.clone()).filter(|shown| *shown != a.txid) {
            let mut db = app.store.pool.begin().await?;
            PgStore::set_evm_txid(&mut db, t.evm_tx_id, n.network_id, &shown, &a.txid).await?;
            db.commit().await?;
        }
        settle(app, n, drv, &t, &r).await?;
        return Ok(true);
    }
    Ok(false)
}

/// Send a transaction that is in no block again. With higher fees and the same nonce when the network asks for
/// more, so that only one of the two can land. A flush whose gas became too expensive waits; when payouts wait
/// behind its nonce, an empty transaction takes the nonce, and the deposits go into a later flush.
async fn resend(app: &App, n: &Network, drv: &EvmDriver, t: &EvmTxRow, attempts: &[EvmAttempt]) -> Result<()> {
    let (Some(last), Some(call), Some(from), Some(nonce)) = (attempts.last(), &t.call, t.from_address.as_deref(), t.nonce) else {
        return Ok(());
    };
    let old = Fees::Eip1559 { max_fee: last.max_fee, priority: last.priority };
    // Above the cap, `fees` fails: then the old form is the best one.
    let higher = drv
        .fees()
        .await
        .ok()
        .map(|(max_fee, priority)| Fees::Eip1559 { max_fee, priority })
        .filter(|now| Fees::too_low(old, *now))
        .map(|now| Fees::bumped(old, now))
        .filter(|f| f.max_per_gas() <= evm::max_fee_per_gas(&n.chain));
    let cancels = match higher {
        Some(f) if t.kind == "flush" && !last.cancels && too_expensive(app, n, t, call.gas_limit, f).await? => {
            app.store.evm_nonce_blocks(n.network_id, from, nonce).await?.then_some(true)
        }
        _ => Some(last.cancels),
    };
    let (Some(Fees::Eip1559 { max_fee, priority }), Some(cancels)) = (higher, cancels) else {
        if !drv.tx_known(parse_hash(&last.txid)?).await? {
            drv.broadcast(&last.raw_tx).await?;
        }
        return Ok(());
    };
    let signer = signer_for(&crate::hot::key_by_address(app, "evm", from).await?)?;
    let mut db = app.store.pool.begin().await?;
    PgStore::lock_evm_nonce(&mut db, &n.chain, from).await?;
    // Another worker can have sent or settled it meanwhile.
    if PgStore::lock_open_evm_tx(&mut db, t.evm_tx_id).await? != Some(last.evm_tx_attempt_id) {
        return Ok(());
    }
    let (to, data, gas) =
        if cancels { (signer.address(), Bytes::new(), CANCEL_GAS) } else { (parse(&call.to)?, call.data.clone().into(), call.gas_limit) };
    let (hash, raw) = drv.sign(&signer, nonce as u64, to, data, gas as u64, (max_fee, priority)).await?;
    let txid = format!("{hash:#x}");
    PgStore::insert_evm_attempt(&mut db, t.evm_tx_id, &txid, &raw, (max_fee, priority), cancels).await?;
    if let (false, Some(shown)) = (cancels, t.txid.as_deref()) {
        PgStore::set_evm_txid(&mut db, t.evm_tx_id, n.network_id, shown, &txid).await?;
    }
    // Stored first: whichever form lands, the worker knows its hash.
    db.commit().await?;
    tracing::info!(network = %n.code, txid, nonce, max_fee, cancels, "EVM transaction sent again with higher fees");
    drv.broadcast(&raw).await
}

/// More than 20 % of the value of a flush, or not known (no price).
async fn too_expensive(app: &App, n: &Network, t: &EvmTxRow, gas: i64, fees: Fees) -> Result<bool> {
    let native = app.store.list_asset_networks().await?.into_iter().find(|a| a.network.network_id == n.network_id && a.is_native());
    let Some(native) = native else { return Ok(true) };
    let cost = evm::to_decimal(U256::from(gas) * U256::from(fees.max_per_gas()), native.decimals as u32);
    let sweeps =
        PgStore::evm_sweeps_for_tx(&mut *app.store.pool.acquire().await?, n.network_id, t.txid.as_deref().unwrap_or_default()).await?;
    let items: Vec<_> = sweeps.iter().map(|s| (s.amount, s.coingecko_id.as_deref(), s.contract_address.is_none())).collect();
    Ok(gas_share(app, cost, native.asset.coingecko_id.as_deref(), &items).await.is_none_or(|share| share > MAX_GAS_SHARE))
}

fn parse_hash(h: &str) -> Result<B256> {
    B256::from_str(h).map_err(|e| Error::Internal(format!("bad transaction hash {h}: {e}")))
}

/// The transaction has the network's confirmations: a reorg can still remove a newer one.
async fn is_final(n: &Network, drv: &EvmDriver, r: &TransactionReceipt) -> Result<bool> {
    let Some(block) = r.block_number else { return Ok(false) };
    Ok(drv.tip().await?.saturating_add(1) >= block.saturating_add(n.confirmations_required.max(1) as u64))
}

async fn fail(app: &App, n: &Network, t: &EvmTxRow, reason: &str) -> Result<()> {
    let mut db = app.store.pool.begin().await?;
    if !PgStore::finish_evm_tx(&mut db, t.evm_tx_id, "failed", None, None, Some(reason)).await? {
        return Ok(());
    }
    if let Some(txid) = &t.txid {
        for s in PgStore::evm_sweeps_for_tx(&mut db, n.network_id, txid).await? {
            PgStore::settle_evm_sweep(&mut db, s.sweep_id, "failed", None, Some(reason)).await?;
        }
    }
    db.commit().await?;
    tracing::warn!(network = %n.code, txid = ?t.txid, reason, "EVM transaction failed");
    Ok(())
}

/// Record a mined transaction once it is final. For a flush: the amount that left each deposit, per asset. All in one database transaction.
async fn settle(app: &App, n: &Network, drv: &EvmDriver, t: &EvmTxRow, r: &TransactionReceipt) -> Result<()> {
    if !is_final(n, drv, r).await? {
        return Ok(());
    }
    if !r.status() {
        return fail(app, n, t, "reverted").await;
    }
    let factory = parse(&t.factory)?;
    let mut flushed: HashMap<(Address, Address), U256> = HashMap::new();
    let mut refused: HashSet<(Address, Address)> = HashSet::new();
    for log in r.logs().iter().filter(|l| l.address() == factory) {
        if let Ok(e) = log.log_decode::<DepositFactory::Flushed>() {
            let e = e.inner.data;
            *flushed.entry((e.wallet, e.token)).or_default() += e.amount;
        } else if let Ok(e) = log.log_decode::<DepositFactory::FlushFailed>() {
            refused.insert((e.inner.data.wallet, e.inner.data.token));
        }
    }
    let assets = app.store.list_asset_networks().await?;
    let fee = U256::from(r.gas_used) * U256::from(r.effective_gas_price);
    let mut db = app.store.pool.begin().await?;
    if !PgStore::finish_evm_tx(&mut db, t.evm_tx_id, "confirmed", Some(r.gas_used as i64), Some(&fee.to_string()), None).await? {
        return Ok(());
    }
    let mut matched = HashSet::new();
    let txid = t.txid.as_deref().unwrap_or_default();
    for s in PgStore::evm_sweeps_for_tx(&mut db, n.network_id, txid).await? {
        let token = match &s.contract_address {
            Some(c) => parse(c)?,
            None => NATIVE,
        };
        let k = (parse(&s.from_address)?, token);
        matched.insert(k);
        if refused.contains(&k) {
            tracing::warn!(network = %n.code, deposit = %s.from_address, token = %token, "the token refused the transfer; retrying later");
            PgStore::settle_evm_sweep(&mut db, s.sweep_id, "failed", None, Some("the token refused the transfer")).await?;
        } else {
            let amount = evm::to_decimal(flushed.get(&k).copied().unwrap_or_default(), s.decimals as u32);
            PgStore::settle_evm_sweep(&mut db, s.sweep_id, "confirmed", Some(amount), None).await?;
        }
    }
    // Other assets that left the deposits (for example the native coin sent to a token payment's address).
    for ((wallet, token), amount) in flushed.into_iter().filter(|(k, a)| !matched.contains(k) && !a.is_zero()) {
        let an = assets.iter().find(|a| {
            a.network.network_id == n.network_id
                && match &a.contract_address {
                    None => token == NATIVE,
                    Some(c) => Address::from_str(c).ok() == Some(token),
                }
        });
        let (Some(an), Some(project_id)) = (an, t.project_id) else {
            tracing::info!(network = %n.code, deposit = %wallet, token = %token, %amount, "flushed an asset that is not in the catalog");
            continue;
        };
        PgStore::record_evm_sweep(
            &mut db,
            project_id,
            n.network_id,
            an.asset_network_id,
            None,
            &wallet.to_checksum(None),
            &t.cold_wallet,
            evm::to_decimal(amount, an.decimals as u32),
            "confirmed",
            txid,
        )
        .await?;
    }
    db.commit().await?;
    tracing::info!(network = %n.code, kind = %t.kind, txid, gas = r.gas_used, salts = t.salts, "EVM transaction confirmed");
    Ok(())
}

async fn finish(app: &App, evm_tx_id: i64, status: &str, note: &str) -> Result<()> {
    PgStore::finish_evm_tx(&mut *app.store.pool.acquire().await?, evm_tx_id, status, None, None, Some(note)).await.map(|_| ())
}

/// Send the deployments that operators asked for in the dashboard.
async fn send_queued_deploys(app: &App, n: &Network, drv: &EvmDriver) -> Result<()> {
    for t in app.store.open_evm_txs(n.network_id).await?.into_iter().filter(|t| t.status == "queued" && t.kind == "deploy") {
        let factory = parse(&t.factory)?;
        if drv.has_code(factory).await? {
            finish(app, t.evm_tx_id, "confirmed", "already deployed").await?;
            continue;
        }
        let key = match t.project_id {
            Some(pid) => crate::hot::key_for_project(app, pid, "evm").await?,
            None => None,
        };
        let Some(key) = key else {
            finish(app, t.evm_tx_id, "failed", "the project has no EVM hot wallet").await?;
            continue;
        };
        let result = async {
            let signer = signer_for(&key)?;
            deploy(app, n, drv, &signer, t.project_id.unwrap_or_default(), factory, parse(&t.cold_wallet)?, Some(t.evm_tx_id)).await
        }
        .await;
        if let Err(e) = result {
            tracing::warn!(network = %n.code, factory = %factory, error = %e, "factory deployment failed; retrying later");
            finish(app, t.evm_tx_id, "queued", &e.to_string()).await?;
        }
    }
    Ok(())
}

/// What a broadcast writes in the same database transaction as the nonce lock.
enum Record<'a> {
    Deploy { queued_id: Option<i64> },
    Flush { plans: &'a [Plan] },
}

/// Under the nonce lock: take the next nonce, sign, record, broadcast. Returns the hash.
#[allow(clippy::too_many_arguments)]
async fn send(
    app: &App,
    n: &Network,
    drv: &EvmDriver,
    signer: &PrivateKeySigner,
    project_id: i64,
    factory: Address,
    cold: Address,
    to: Address,
    data: Bytes,
    gas: u64,
    record: Record<'_>,
) -> Result<B256> {
    let fees = drv.fees().await?;
    let from = signer.address();
    let mut db = app.store.pool.begin().await?;
    PgStore::lock_evm_nonce(&mut db, &n.chain, &from.to_checksum(None)).await?;
    let nonce = PgStore::next_evm_nonce(&mut db, n.network_id, &from.to_checksum(None), drv.pending_nonce(from).await?).await?;
    let call = EvmCall { to: to.to_checksum(None), data: data.to_vec(), gas_limit: gas as i64 };
    let (hash, raw) = drv.sign(signer, nonce, to, data, gas, fees).await?;
    let txid = format!("{hash:#x}");
    let (kind, queued_id, salts) = match &record {
        Record::Deploy { queued_id } => ("deploy", *queued_id, 0),
        Record::Flush { plans } => ("flush", None, plans.len() as i32),
    };
    let cold_s = cold.to_checksum(None);
    let evm_tx_id = PgStore::record_evm_tx(
        &mut db,
        queued_id,
        n.network_id,
        project_id,
        kind,
        &evm::key(&factory),
        &cold_s,
        &from.to_checksum(None),
        nonce as i64,
        &txid,
        salts,
        &call,
    )
    .await?;
    PgStore::insert_evm_attempt(&mut db, evm_tx_id, &txid, &raw, fees, false).await?;
    if let Record::Flush { plans } = record {
        for p in plans {
            PgStore::record_evm_sweep(
                &mut db,
                project_id,
                n.network_id,
                p.c.asset_network_id,
                Some(p.c.payment_id),
                &p.c.deposit,
                &cold_s,
                p.c.available,
                "broadcast",
                &txid,
            )
            .await?;
        }
    }
    drv.broadcast(&raw).await?;
    db.commit().await?;
    Ok(hash)
}

/// Deploy a factory through the CREATE2 deployer and wait for its receipt.
#[allow(clippy::too_many_arguments)]
async fn deploy(
    app: &App,
    n: &Network,
    drv: &EvmDriver,
    signer: &PrivateKeySigner,
    project_id: i64,
    factory: Address,
    cold: Address,
    queued_id: Option<i64>,
) -> Result<()> {
    let data = evm_factory::deploy_factory_tx(cold).input.input().cloned().unwrap_or_default();
    let gas = drv.estimate_gas(signer.address(), CREATE2_DEPLOYER, data.clone()).await?;
    let gas = gas + gas / 5;
    let hash = send(app, n, drv, signer, project_id, factory, cold, CREATE2_DEPLOYER, data, gas, Record::Deploy { queued_id }).await?;
    tracing::info!(network = %n.code, factory = %factory, txid = %hash, "factory deployment sent");
    // It is out: `reconcile` settles it, also when the node does not answer now.
    let _ = drv.wait_receipt(hash, RECEIPT_WAIT).await;
    Ok(())
}

/// One deposit in a batch.
struct Plan {
    c: EvmSweepCandidate,
}

async fn usd(app: &App, coingecko_id: Option<&str>) -> Option<Decimal> {
    app.rates.price(coingecko_id?, "usd").await.ok().filter(|p| *p > Decimal::ZERO)
}

/// (amount, price id, is the native coin) of a deposit in a flush.
type Item<'a> = (Decimal, Option<&'a str>, bool);

async fn value_usd(app: &App, items: &[Item<'_>]) -> Option<Decimal> {
    let mut sum = Decimal::ZERO;
    for (amount, id, _) in items {
        sum += *amount * usd(app, *id).await?;
    }
    Some(sum)
}

/// Gas as a part of the value. Without prices only a flush of the native coin can be judged.
async fn gas_share(app: &App, cost: Decimal, native_id: Option<&str>, items: &[Item<'_>]) -> Option<Decimal> {
    if let (Some(v), Some(price)) = (value_usd(app, items).await, usd(app, native_id).await)
        && v > Decimal::ZERO
    {
        return Some(cost * price / v);
    }
    let v: Decimal = items.iter().map(|i| i.0).sum();
    (items.iter().all(|i| i.2) && v > Decimal::ZERO).then(|| cost / v)
}

/// Build, price and maybe send one flush for a project's deposits of one factory.
async fn flush_batch(
    app: &App,
    n: &Network,
    drv: &EvmDriver,
    assets: &[AssetNetwork],
    project_id: i64,
    mut batch: Vec<EvmSweepCandidate>,
    now: bool,
) -> Result<Option<String>> {
    let Some(first) = batch.first() else { return Ok(None) };
    let (factory, cold) = (parse(&first.factory)?, parse(&first.cold_wallet)?);
    let Some(key) = crate::hot::key_for_project(app, project_id, "evm").await? else {
        tracing::info!(network = %n.code, project_id, "no EVM hot wallet; deposits wait at their addresses");
        return Ok(None);
    };
    let signer = signer_for(&key)?;
    let from = signer.address();

    // More deposits than fit: take the most valuable ones, so that many small ones that are not worth the
    // gas do not hold back the rest.
    if batch.len() > MAX_SALTS_PER_FLUSH {
        let mut prices: HashMap<i64, Decimal> = HashMap::new();
        for c in &batch {
            if let Entry::Vacant(e) = prices.entry(c.asset_network_id) {
                e.insert(usd(app, c.coingecko_id.as_deref()).await.unwrap_or_default());
            }
        }
        batch.sort_by_key(|c| std::cmp::Reverse(c.available * prices[&c.asset_network_id]));
    }

    // Keep the deposits that still hold the payment's asset.
    let mut plans = Vec::new();
    for c in batch {
        if plans.len() == MAX_SALTS_PER_FLUSH {
            break;
        }
        let deposit = parse(&c.deposit)?;
        let balance = match &c.contract_address {
            Some(t) => drv.token_balance(parse(t)?, deposit).await?,
            None => drv.balance(deposit).await?,
        };
        if balance.is_zero() {
            // Anyone can flush. Without a flush on the chain, the node is behind and does not have the deposit yet.
            let token = c.contract_address.as_deref().map(parse).transpose()?.unwrap_or(NATIVE);
            if drv.was_flushed(factory, deposit, token, c.from_block.max(0) as u64).await? {
                tracing::info!(network = %n.code, payment_id = c.payment_id, "deposit already flushed; counted as swept");
                app.store.mark_evm_payment_swept(c.payment_id).await?;
            } else {
                tracing::warn!(network = %n.code, payment_id = c.payment_id, "the node shows no balance at a paid deposit; trying later");
            }
            continue;
        }
        plans.push(Plan { c });
    }
    if plans.is_empty() {
        return Ok(None);
    }
    let salts: Vec<B256> = plans.iter().map(|p| evm_factory::salt_for_index(p.c.salt_index as u64)).collect();
    let mut tokens = vec![NATIVE];
    for p in &plans {
        if let Some(t) = &p.c.contract_address {
            let t = parse(t)?;
            if !tokens.contains(&t) {
                tokens.push(t);
            }
        }
    }
    let data = evm_factory::flush_call(&salts, &tokens);

    let (max_fee, _) = match drv.fees().await {
        Ok(f) => f,
        Err(e) => {
            tracing::info!(network = %n.code, error = %e, "EVM sweep waits for lower fees");
            return Ok(None);
        }
    };
    let deployed = drv.has_code(factory).await?;
    if !deployed && app.store.evm_deploy_in_flight(n.network_id, &evm::key(&factory)).await? {
        return Ok(None);
    }
    let gas = if deployed {
        drv.estimate_gas(from, factory, data.clone()).await?
    } else {
        let deploy_data = evm_factory::deploy_factory_tx(cold).input.input().cloned().unwrap_or_default();
        drv.estimate_gas(from, CREATE2_DEPLOYER, deploy_data).await?
            + plans.len() as u64 * (GUESS_GAS_PER_SALT + GUESS_GAS_PER_TOKEN * tokens.len() as u64)
    };
    let cost_wei = U256::from(gas) * U256::from(max_fee);
    let native = assets.iter().find(|a| a.is_native());
    let native_decimals = native.map_or(18, |a| a.decimals as u32);
    let cost = evm::to_decimal(cost_wei, native_decimals);

    let items: Vec<_> = plans.iter().map(|p| (p.c.available, p.c.coingecko_id.as_deref(), p.c.contract_address.is_none())).collect();
    let value_usd = value_usd(app, &items).await;
    let share = gas_share(app, cost, native.and_then(|a| a.asset.coingecko_id.as_deref()), &items).await;
    let Some(share) = share else {
        tracing::warn!(network = %n.code, project_id, "no price for this batch; the EVM sweep waits");
        return Ok(None);
    };
    if share > MAX_GAS_SHARE {
        tracing::info!(
            network = %n.code, project_id, deposits = plans.len(), gas_share = %share.round_dp(3),
            "EVM sweep waits: gas is more than 20% of the value; the funds stay at the deposit addresses"
        );
        return Ok(None);
    }
    let oldest = plans.iter().filter_map(|p| p.c.paid_at).min();
    let due = now
        || share <= CHEAP
        || value_usd.is_some_and(|v| v >= Decimal::from(BIG_BATCH_USD))
        || plans.len() >= MAX_SALTS_PER_FLUSH
        || oldest.is_some_and(|t| t < Utc::now() - chrono::Duration::hours(MAX_WAIT_HOURS));
    if !due {
        return Ok(None);
    }
    let hot_balance = drv.balance(from).await?;
    if hot_balance < cost_wei {
        tracing::warn!(network = %n.code, hot_wallet = %from, need = %cost, "the EVM hot wallet needs more native coin for gas");
        return Ok(None);
    }
    if !deployed {
        deploy(app, n, drv, &signer, project_id, factory, cold, None).await?;
        if !drv.has_code(factory).await? {
            return Ok(None);
        }
    }
    let gas = drv.estimate_gas(from, factory, data.clone()).await?;
    let gas = gas + gas / 4 + 10_000;
    let hash = send(app, n, drv, &signer, project_id, factory, cold, factory, data, gas, Record::Flush { plans: &plans }).await?;
    let txid = format!("{hash:#x}");
    tracing::info!(network = %n.code, project_id, txid, deposits = plans.len(), "EVM flush sent");
    Ok(Some(txid))
}
