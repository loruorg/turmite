//! Rules for the settings of a project. The dashboard and the command line both use them.

use crate::{
    branding,
    config::Mode,
    crypto::{Sealer, random_hex},
    db::{BrandingUpdate, PgStore},
    error::{Error, Result},
    payments,
};

/// A project name without the spaces around it.
pub fn check_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(Error::BadRequest("Use a name of 1 to 80 characters.".into()));
    }
    Ok(name)
}

/// Make a project with a new IPN secret. `wallets_from`: a project whose wallets, network switches and
/// hot wallets the new one gets.
pub async fn create(store: &PgStore, sealer: &Sealer, name: &str, wallets_from: Option<i64>) -> Result<i64> {
    let secret = sealer.seal_str("ipn_secret", &random_hex(24));
    store.create_project_from(check_name(name)?, &secret, wallets_from).await
}

pub struct PaymentSettings {
    pub signature_header: String,
    pub payment_expiry: i32,
    pub invoice_expiry: i32,
}

/// Headers that HTTP or Turmite sets on each delivery. A signature in one of them breaks the request.
const RESERVED_HEADERS: [&str; 14] = [
    "accept",
    "accept-encoding",
    "connection",
    "content-encoding",
    "content-length",
    "content-type",
    "expect",
    "host",
    "keep-alive",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
    "user-agent",
];

fn valid_header_name(h: &str) -> bool {
    !h.is_empty()
        && !RESERVED_HEADERS.contains(&h)
        && h.len() <= 64
        && h.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && axum::http::HeaderName::from_bytes(h.as_bytes()).is_ok()
}

impl PaymentSettings {
    pub fn checked(self) -> Result<Self> {
        let header = self.signature_header.trim().to_ascii_lowercase();
        if !valid_header_name(&header) || header.starts_with("x-turmite-") && header != "x-turmite-sig" {
            return Err(Error::BadRequest(
                "Use a header name of letters, digits and dashes that HTTP does not use itself, for example x-turmite-sig.".into(),
            ));
        }
        if !(5..=10080).contains(&self.payment_expiry) || !(5..=43200).contains(&self.invoice_expiry) {
            return Err(Error::BadRequest("Payment expiry is 5 to 10080 minutes; invoice expiry is 5 to 43200 minutes.".into()));
        }
        Ok(Self { signature_header: header, ..self })
    }
}

/// Check the texts and links of the checkout.
pub fn check_checkout(mode: Mode, b: &BrandingUpdate) -> Result<()> {
    if b.message.as_ref().is_some_and(|m| m.chars().count() > branding::MAX_MESSAGE) {
        return Err(Error::BadRequest("The checkout message has more than 280 characters.".into()));
    }
    if b.support_email
        .as_ref()
        .is_some_and(|e| e.len() > 254 || !e.contains('@') || e.contains(char::is_whitespace) || e.contains(['<', '>', '"']))
    {
        return Err(Error::BadRequest("Enter a valid support email address.".into()));
    }
    for (name, v) in [("Support URL", &b.support_url), ("Return URL", &b.return_url)] {
        if payments::check_url(mode, name, v).is_err() {
            return Err(Error::BadRequest(format!("{name}: enter an https:// URL.")));
        }
    }
    if b.return_url.as_ref().is_some_and(|u| !branding::host_allowed(&b.return_hosts, u)) {
        return Err(Error::BadRequest("The return URL must use one of the allowed return hosts.".into()));
    }
    Ok(())
}

/// The host name of a checkout domain, or `None` for an empty input. `site_host`: the host of the public address.
pub fn parse_checkout_domain(input: &str, site_host: Option<&str>) -> Result<Option<String>> {
    let raw = input.trim().trim_end_matches('.').to_ascii_lowercase();
    let host = raw.strip_prefix("https://").unwrap_or(&raw).trim_end_matches('/');
    if host.is_empty() {
        return Ok(None);
    }
    if !branding::valid_host(host) {
        return Err(Error::BadRequest("Enter a host name, for example pay.example.com.".into()));
    }
    if Some(host) == site_host {
        return Err(Error::BadRequest("The checkout domain must differ from the site host.".into()));
    }
    Ok(Some(host.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signature_headers() {
        let check = |h: &str| {
            PaymentSettings { signature_header: h.into(), payment_expiry: 60, invoice_expiry: 1440 }.checked().map(|s| s.signature_header)
        };
        assert_eq!(check(" X-Shop-Sig ").unwrap(), "x-shop-sig");
        assert_eq!(check("x-turmite-sig").unwrap(), "x-turmite-sig");
        for bad in ["", "content-type", "x-turmite-signature", "two words"] {
            assert!(check(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn checkout_domains() {
        let parse = |s: &str| parse_checkout_domain(s, Some("pay.example.com"));
        assert_eq!(parse(" https://Pay.Shop.example/ ").unwrap().as_deref(), Some("pay.shop.example"));
        assert_eq!(parse("  ").unwrap(), None);
        assert!(parse("pay.example.com").is_err(), "the site host");
        assert!(parse("127.0.0.1").is_err());
    }
}
