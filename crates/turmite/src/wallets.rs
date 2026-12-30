//! Save where the money of a project goes. The dashboard and the command line both use these rules.

use zeroize::Zeroizing;

use crate::{
    app::App,
    chains::{btc, driver::WalletContext, registry::redact_error, xmr},
    domain::Network,
    error::{Error, Result},
};

/// The answer to a wallet that the node or the rules refuse: the reason when the operator can fix it.
fn check_failed(e: Error) -> Error {
    match e {
        Error::BadRequest(m) => Error::BadRequest(m),
        e => {
            e.log();
            Error::BadRequest("The node did not accept the wallet. Check the node under Networks and try again.".into())
        }
    }
}

fn wrong_family(network: &Network) -> Error {
    Error::BadRequest(match network.family.as_str() {
        "bitcoin" => "Bitcoin needs the account key (xpub) of a watch-only wallet, not an address.".into(),
        "monero" => "Monero needs the primary address and the private view key of a wallet.".into(),
        "evm" => "Ethereum, Base, Polygon and BNB Smart Chain share one cold wallet. Set the wallet of `evm`.".into(),
        _ => format!("{} needs an address of your wallet.", network.name),
    })
}

/// An address that Turmite saved.
pub struct SavedAddress {
    /// Lines for the operator.
    pub notes: Vec<String>,
    /// Why the check of the saved wallet failed.
    pub problem: Option<String>,
}

/// Save the address that gets the deposits of Tron, Solana or TON.
pub async fn save_address(app: &App, project_id: i64, network: &Network, address: &str, extra_id: Option<&str>) -> Result<SavedAddress> {
    if matches!(network.family.as_str(), "bitcoin" | "monero") || (cfg!(feature = "evm") && network.family == "evm") {
        return Err(wrong_family(network));
    }
    match crate::addresses::validate(app, network, address).await {
        Ok(true) => {}
        Ok(false) => return Err(Error::BadRequest(format!("This is not a valid {} address.", network.name))),
        Err(e) => {
            tracing::warn!(network = %network.code, error = %redact_error(&e.to_string()), "address check failed");
            return Err(Error::Unavailable(format!(
                "The {} node is not available, so Turmite cannot check the address. Try again later.",
                network.name
            )));
        }
    }
    app.store.upsert_project_wallet_address(project_id, network.network_id, address, extra_id).await?;
    let Some(driver) = app.drivers().get(&network.chain) else { return Ok(SavedAddress { notes: vec![], problem: None }) };
    let w = crate::addresses::wallet_context(app, project_id, network.network_id).await?;
    Ok(match driver.prepare_wallet(&w).await {
        Ok(notes) => SavedAddress { notes, problem: None },
        Err(e) => SavedAddress { notes: vec![], problem: Some(format!("Saved, but the wallet check failed: {}", e.public_message())) },
    })
}

/// Save a Bitcoin account key. With a node connected, the watch-only wallet is made first and the key is
/// saved only when the node accepts it. Returns the first receive addresses, or none without a node.
pub async fn save_bitcoin(app: &App, project_id: i64, network: &Network, xpub: &str) -> Result<Vec<String>> {
    if network.family != "bitcoin" {
        return Err(wrong_family(network));
    }
    let xpub = btc::parse_xpub(xpub, app.config.mode.is_mainnet()).map_err(Error::BadRequest)?;
    let mut addresses = Vec::new();
    if let Some(driver) = app.drivers().get(&network.chain) {
        let w = WalletContext { project_id, xpub: Some(xpub.clone()), ..Default::default() };
        addresses = driver.prepare_wallet(&w).await.map_err(check_failed)?;
    }
    app.store.set_project_wallet_keys(project_id, network.network_id, Some(&xpub), None, None, None).await?;
    app.store.set_wallet_check_addresses(project_id, network.network_id, &addresses).await?;
    app.store.set_project_wallet_enabled(project_id, network.network_id, true).await?;
    Ok(addresses)
}

/// Save a Monero view-only wallet. The view key is sealed and never shown again. Without `restore_height`,
/// a wallet that Turmite knows keeps its height, and a new one starts at the current block. Returns the height.
pub async fn save_monero(
    app: &App,
    project_id: i64,
    network: &Network,
    address: &str,
    view_key: &str,
    restore_height: Option<i64>,
) -> Result<i64> {
    if network.family != "monero" {
        return Err(wrong_family(network));
    }
    let network_id = network.network_id;
    xmr::check_primary_address(address, app.config.mode.is_mainnet()).map_err(Error::BadRequest)?;
    let view_key = Zeroizing::new(view_key.trim().to_ascii_lowercase());
    xmr::check_view_key(address, &view_key).map_err(Error::BadRequest)?;
    let driver = app.drivers().get(&network.chain);
    let restore_height = match restore_height.or(app.store.monero_restore_height(project_id, network_id, address).await?) {
        Some(h) if h >= 0 => h,
        Some(_) => return Err(Error::BadRequest("The restore height is a block number.".into())),
        None => {
            let Some(driver) = &driver else { return Err(Error::BadRequest("Enter the restore height.".into())) };
            let tip = driver.tip_height().await.map_err(|_| {
                Error::BadRequest("Enter the restore height. The wallet RPC cannot tell the current block height now.".into())
            })?;
            tip.max(0)
        }
    };
    if let Some(driver) = &driver {
        let w = WalletContext {
            project_id,
            file_project: Some(app.store.monero_file_project(project_id, network_id, address, restore_height).await?),
            address: Some(address.to_string()),
            view_key: Some(view_key.clone()),
            restore_height: Some(restore_height),
            ..Default::default()
        };
        driver.prepare_wallet(&w).await.map_err(check_failed)?;
    }
    app.store.upsert_project_wallet_address(project_id, network_id, address, None).await?;
    let sealed = app.sealer.seal_str("view_key", &view_key);
    app.store.set_project_wallet_keys(project_id, network_id, None, Some(&sealed), Some(restore_height), None).await?;
    Ok(restore_height)
}

/// The cold wallet of a project on every EVM network, and the deposit factory that belongs to it.
pub struct EvmWallet {
    pub address: String,
    pub factory: String,
}

/// Set the cold wallet of every EVM network of the project.
#[cfg(feature = "evm")]
pub async fn save_evm(app: &App, project_id: i64, address: &str) -> Result<EvmWallet> {
    let cold = crate::chains::evm::parse_address(address.trim())
        .ok_or_else(|| Error::BadRequest("This is not a valid EVM address. Check the upper and lower case letters.".into()))?;
    let wallet =
        EvmWallet { address: cold.to_checksum(None), factory: crate::chains::evm_factory::factory_address(cold).to_checksum(None) };
    app.store.set_evm_cold_wallet(project_id, &wallet.address, &wallet.factory).await?;
    Ok(wallet)
}

#[cfg(not(feature = "evm"))]
pub async fn save_evm(_app: &App, _project_id: i64, _address: &str) -> Result<EvmWallet> {
    Err(Error::BadRequest("This build has no EVM networks.".into()))
}
