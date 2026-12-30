//! `turmite serve --demo`: simulated chains and a ready project, for a local trial.

use rust_decimal::Decimal;

use crate::{
    app::App,
    chains::driver::{Observation, as_mock},
    crypto::random_hex,
    db::{PaymentRow, PgStore},
    error::{Error, Result},
};

/// Setting: the last server on this database ran with `--demo`. The command line reads it, because the
/// simulated chains are only in the process of the server.
const SETTING: &str = "demo";

pub async fn is_demo(store: &PgStore) -> Result<bool> {
    Ok(store.setting(SETTING).await?.unwrap_or(false))
}

pub async fn remember(app: &App) -> Result<()> {
    if is_demo(&app.store).await? != app.demo { app.store.set_setting(SETTING, &app.demo).await } else { Ok(()) }
}

/// Put a deposit for a payment on its simulated chain. Without an amount, it pays what is still due.
pub async fn deposit(app: &App, payment: &PaymentRow, amount: Option<Decimal>, confirmations: i32) -> Result<()> {
    let id = payment.payment_id;
    let amount = amount.unwrap_or(payment.pay_amount - payment.actually_paid);
    if amount <= Decimal::ZERO {
        return Err(Error::BadRequest("Nothing is due on this payment. Give an `amount` above 0.".into()));
    }
    let network = app.store.network(payment.network_id).await?;
    let driver = app.drivers().get(&network.chain).ok_or(Error::NotFound)?;
    let mock = as_mock(&driver).ok_or(Error::NotFound)?;
    let n = app.store.payment_transactions(id).await?.len();
    let txid = format!("demo{id}{}", n + 1);
    let observation =
        Observation { chain_tx_key: txid.clone(), txid, vout: None, amount, confirmations: confirmations.max(0), block_height: None };
    mock.inject(&payment.pay_address, observation).await;
    crate::worker::process_payment(app, id).await?;
    Ok(())
}

pub async fn setup(app: &App) -> Result<()> {
    let projects = app.store.list_projects().await?;
    let project_id = match projects.first() {
        Some(p) => p.project_id,
        None => app.store.create_project("Demo shop", &app.sealer.seal_str("ipn_secret", &random_hex(24))).await?,
    };
    for n in app.store.list_networks().await? {
        if app.store.project_wallet(project_id, n.network_id).await?.is_none() {
            app.store.upsert_project_wallet_address(project_id, n.network_id, &format!("demo-{}-wallet", n.chain), None).await?;
        }
    }
    crate::exchange::demo_setup(app, project_id).await
}
