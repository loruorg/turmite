//! Add the RPC nodes of the server. The dashboard and the command line both use this.

use crate::{
    app::App,
    chains::registry::{redact_error, redact_url},
    domain::Network,
    error::{Error, Result},
};

pub struct Added {
    pub node_id: i64,
    /// URL without credentials and keys.
    pub url: String,
    /// The network has a node that answers.
    pub connected: bool,
    /// Why the new node does not answer.
    pub error: Option<String>,
}

/// Save a node and connect to it. A node that does not answer stays saved: Turmite tries it again.
pub async fn add(app: &App, network: &Network, url: &str, label: &str) -> Result<Added> {
    let url = url.trim();
    let parsed = url::Url::parse(url)
        .ok()
        .filter(|u| matches!(u.scheme(), "http" | "https"))
        .ok_or_else(|| Error::BadRequest("Enter a full URL with http:// or https://.".into()))?;
    let label = match label.trim() {
        "" => parsed.host_str().unwrap_or("node"),
        l => l,
    };
    let priority = app.store.list_nodes(Some(network.network_id)).await?.len() as i32;
    let node_id = app.store.add_node(network.network_id, label, &app.sealer.seal_str("node_url", url), &redact_url(url), priority).await?;
    let _ = app.refresh_drivers().await;
    let nodes = app.store.list_nodes(Some(network.network_id)).await?;
    Ok(Added {
        node_id,
        url: redact_url(url),
        connected: app.drivers().get(&network.chain).is_some(),
        error: nodes.iter().find(|n| n.node_id == node_id).and_then(|n| n.last_error.as_deref()).map(redact_error),
    })
}
