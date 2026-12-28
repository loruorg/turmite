//! The public address of this server: where customers pay and where shops call the API.
//!
//! `TURMITE_SITE_URL` sets it. Without the variable, an admin sets it in the dashboard. The server then
//! starts without a public address, so the dashboard must open on the local network first, also over plain
//! HTTP. App stores of home servers need this: they give the user no variables and no shell.

use std::{
    net::IpAddr,
    sync::{RwLock, RwLockReadGuard},
    time::Duration,
};

use crate::{
    app::App,
    config::Config,
    db::PgStore,
    error::{Error, Result},
};

/// Address on a testnet server until an admin sets one.
const LOCAL_TEST_URL: &str = "http://localhost:8080";
const SETTING: &str = "site_url";
/// How soon the other processes of this server see a new address.
const FOLLOW: Duration = Duration::from_secs(5);

/// Name endings that public DNS gives to nobody. Tor encrypts the way to an `.onion` name.
const LOCAL_ENDINGS: [&str; 7] = [".local", ".localhost", ".lan", ".home", ".home.arpa", ".internal", ".onion"];

pub struct Site {
    mainnet: bool,
    source: Source,
}

enum Source {
    /// `TURMITE_SITE_URL`.
    Environment(String),
    /// Set in the dashboard. `None` until then.
    Dashboard(RwLock<Option<String>>),
}

impl Site {
    pub async fn load(config: &Config, store: &PgStore) -> Result<Self> {
        let source = match &config.site_url {
            Some(url) => Source::Environment(url.clone()),
            None => Source::Dashboard(RwLock::new(store.setting(SETTING).await?)),
        };
        Ok(Self { mainnet: config.mode.is_mainnet(), source })
    }

    /// The public address without a trailing slash. `None` on a mainnet server that has none yet.
    pub fn url(&self) -> Option<String> {
        match &self.source {
            Source::Environment(url) => Some(url.clone()),
            Source::Dashboard(url) => read(url).clone().or_else(|| (!self.mainnet).then(|| LOCAL_TEST_URL.to_string())),
        }
    }

    /// The address that an admin set, without the default of a testnet server.
    pub fn saved(&self) -> Option<String> {
        match &self.source {
            Source::Environment(url) => Some(url.clone()),
            Source::Dashboard(url) => read(url).clone(),
        }
    }

    /// True when an admin sets the address in the dashboard.
    pub fn set_in_dashboard(&self) -> bool {
        matches!(self.source, Source::Dashboard(_))
    }

    /// Host of the public address, lowercase, without the port.
    pub fn host(&self) -> Option<String> {
        url::Url::parse(&self.url()?).ok().and_then(|u| host_of(&u))
    }

    pub fn is_https(&self) -> bool {
        self.url().is_some_and(|u| u.starts_with("https://"))
    }

    pub async fn save(&self, store: &PgStore, address: &Address) -> Result<()> {
        let Source::Dashboard(current) = &self.source else {
            return Err(Error::Conflict("TURMITE_SITE_URL sets the public address of this server.".into()));
        };
        store.set_setting(SETTING, &address.url).await?;
        *current.write().unwrap_or_else(|e| e.into_inner()) = Some(address.url.clone());
        Ok(())
    }

    /// Read the address that another process of this server saved.
    pub async fn refresh(&self, store: &PgStore) -> Result<()> {
        if let Source::Dashboard(current) = &self.source {
            let saved = store.setting(SETTING).await?;
            *current.write().unwrap_or_else(|e| e.into_inner()) = saved;
        }
        Ok(())
    }
}

fn read(url: &RwLock<Option<String>>) -> RwLockReadGuard<'_, Option<String>> {
    url.read().unwrap_or_else(|e| e.into_inner())
}

/// The error for work that needs a public address when there is none.
pub fn no_address() -> Error {
    Error::Unavailable("This server has no public address yet. An admin sets it in the dashboard, under Server.".into())
}

/// Keep the address up to date in this process.
pub async fn follow(app: App) {
    let mut interval = tokio::time::interval(FOLLOW);
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        interval.tick().await;
        if let Err(e) = app.site.refresh(&app.store).await {
            tracing::warn!(error = %e, "cannot read the public address");
        }
    }
}

/// True for a host that only a local network, this machine or Tor can reach. `host` is lowercase, without
/// the port and without the brackets of an IPv6 address.
pub fn is_local_host(host: &str) -> bool {
    match host.parse::<IpAddr>().map(|ip| ip.to_canonical()) {
        // 100.64.0.0/10 is the range of private networks between devices, for example a VPN.
        Ok(IpAddr::V4(ip)) => {
            ip.is_private() || ip.is_loopback() || ip.is_link_local() || (ip.octets()[0] == 100 && (64..128).contains(&ip.octets()[1]))
        }
        Ok(IpAddr::V6(ip)) => ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local(),
        Err(_) => !host.is_empty() && (!host.contains('.') || LOCAL_ENDINGS.iter().any(|end| host.ends_with(end))),
    }
}

/// Host of a URL, lowercase, without the port and without the brackets of an IPv6 address.
fn host_of(url: &url::Url) -> Option<String> {
    url.host_str().map(|h| h.trim_start_matches('[').trim_end_matches(']').to_ascii_lowercase())
}

/// A public address that an admin typed, after the checks.
#[derive(Debug)]
pub struct Address {
    pub url: String,
    pub host: String,
}

impl Address {
    /// Read `https://pay.example.com`, with a port if necessary. The scheme can be left out. A path is not
    /// possible here: the routes need it at start, so only `TURMITE_SITE_URL` can have one.
    pub fn parse(mainnet: bool, input: &str) -> Result<Self> {
        let bad = |m: &str| Err(Error::BadRequest(m.into()));
        let input = input.trim();
        let full = if input.contains("://") { input.to_string() } else { format!("https://{input}") };
        let Some((url, host)) = url::Url::parse(&full).ok().and_then(|u| host_of(&u).map(|h| (u, h))) else {
            return bad("Enter a full address, for example https://pay.example.com.");
        };
        if url.scheme() != "https" && (mainnet || url.scheme() != "http") {
            return bad("The public address must start with https://.");
        }
        let only_host = url.path() == "/" && url.query().is_none() && url.fragment().is_none();
        if !only_host || !url.username().is_empty() || url.password().is_some() {
            return bad("Enter only the address, for example https://pay.example.com. A path is not possible here.");
        }
        if mainnet && is_local_host(&host) {
            return bad("Customers cannot open this address, because it exists only on your local network. Enter a public domain.");
        }
        Ok(Self { url: url.as_str().trim_end_matches('/').to_string(), host })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_hosts() {
        for host in [
            "umbrel",
            "umbrel.local",
            "localhost",
            "box.lan",
            "box.home.arpa",
            "abcdef.onion",
            "192.168.1.20",
            "10.0.0.4",
            "172.16.3.1",
            "127.0.0.1",
            "169.254.1.1",
            "100.101.102.103",
            "::1",
            "fd12:3456::1",
            "fe80::1",
            "::ffff:192.168.1.20",
        ] {
            assert!(is_local_host(host), "{host}");
        }
        for host in [
            "",
            "pay.example.com",
            "umbrel.local.example.com",
            "notlocal.com",
            "example.localx",
            "203.0.113.5",
            "172.32.0.1",
            "100.128.0.1",
            "2001:db8::1",
            "box.tailnet.ts.net",
        ] {
            assert!(!is_local_host(host), "{host}");
        }
    }

    #[test]
    fn addresses() {
        let ok = |mainnet, s: &str| Address::parse(mainnet, s).unwrap().url;
        assert_eq!(ok(true, " https://Pay.Example.com/ "), "https://pay.example.com");
        assert_eq!(ok(true, "pay.example.com"), "https://pay.example.com");
        assert_eq!(ok(true, "https://pay.example.com:8443"), "https://pay.example.com:8443");
        assert_eq!(ok(false, "http://umbrel.local:3456"), "http://umbrel.local:3456");
        for bad in [
            "",
            "http://pay.example.com",
            "ftp://pay.example.com",
            "https://pay.example.com/shop",
            "https://pay.example.com?x=1",
            "https://user:pass@pay.example.com",
            "https://umbrel.local",
            "https://192.168.1.20",
            "https://[fd00::1]",
            "https://",
            "javascript:alert(1)",
        ] {
            assert!(Address::parse(true, bad).is_err(), "{bad}");
        }
    }
}
