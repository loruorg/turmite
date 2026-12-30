//! Project settings for the checkout: message, support, return URLs, the exchange and the checkout domain.

use askama::Template;
use axum::{
    Form, Router,
    extract::State,
    routing::{get, post},
};
use rust_decimal::Decimal;
use serde::Deserialize;

use super::{DashResult, Proj, ProjectRole, Shell, err_redirect, ok_redirect, page};
use crate::{
    app::App,
    branding,
    db::{BrandingRow, BrandingUpdate, ExchangeSettings},
    error::Error,
    exchange,
    http::middleware::Country,
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/p/{pid}/settings/checkout", get(checkout_page).post(save_checkout))
        .route("/p/{pid}/settings/exchange", get(exchange_page).post(save_exchange))
        .route("/p/{pid}/settings/exchange/remove-key", post(remove_exchange_key))
        .route("/p/{pid}/settings/domain", get(domain_page).post(save_domain))
}

// ---- checkout --------------------------------------------------------------------

#[derive(Template)]
#[template(path = "dashboard/settings_checkout.html")]
struct CheckoutPage {
    shell: Shell,
    pid: i64,
    tab: &'static str,
    b: BrandingRow,
    hosts: String,
    can_edit: bool,
    preview: String,
}

async fn checkout_page(State(app): State<App>, p: Proj) -> DashResult {
    let pid = p.project.project_id;
    let b = app.store.branding(pid).await?;
    let shell = Shell::new(&app, &p.user, Some(&p.project), "settings", "Checkout settings").await;
    Ok(page(
        &app,
        &CheckoutPage {
            shell,
            pid,
            tab: "checkout",
            hosts: b.return_hosts.join("\n"),
            b,
            can_edit: p.role >= ProjectRole::Admin,
            preview: format!("{}/settings/preview?state=waiting", p.base(&app)),
        },
    ))
}

#[derive(Deserialize)]
struct CheckoutForm {
    #[serde(default)]
    message: String,
    #[serde(default)]
    support_email: String,
    #[serde(default)]
    support_url: String,
    #[serde(default)]
    return_url: String,
    #[serde(default)]
    return_hosts: String,
}

pub(super) fn opt(s: &str) -> Option<String> {
    Some(s.trim().to_string()).filter(|s| !s.is_empty())
}

pub(super) fn check_link(app: &App, name: &str, v: &Option<String>) -> Result<(), Error> {
    crate::payments::check_url(app, name, v)
}

async fn save_checkout(State(app): State<App>, p: Proj, Form(f): Form<CheckoutForm>) -> DashResult {
    p.require(ProjectRole::Admin)?;
    let back = format!("{}/settings/checkout", p.base(&app));
    let message = opt(&f.message);
    if message.as_ref().is_some_and(|m| m.chars().count() > branding::MAX_MESSAGE) {
        return Ok(err_redirect(&app, &back, "The checkout message has more than 280 characters."));
    }
    let support_email = opt(&f.support_email);
    if support_email
        .as_ref()
        .is_some_and(|e| e.len() > 254 || !e.contains('@') || e.contains(char::is_whitespace) || e.contains(['<', '>', '"']))
    {
        return Ok(err_redirect(&app, &back, "Enter a valid support email address."));
    }
    let (support_url, return_url) = (opt(&f.support_url), opt(&f.return_url));
    for (name, v) in [("Support URL", &support_url), ("Return URL", &return_url)] {
        if check_link(&app, name, v).is_err() {
            return Ok(err_redirect(&app, &back, &format!("{name}: enter an https:// URL.")));
        }
    }
    let return_hosts = match branding::parse_hosts(&f.return_hosts) {
        Ok(h) => h,
        Err(e) => return Ok(err_redirect(&app, &back, &e.public_message())),
    };
    if let Some(u) = &return_url
        && !branding::host_allowed(&return_hosts, u)
    {
        return Ok(err_redirect(&app, &back, "The return URL must use one of the allowed return hosts."));
    }
    let pid = p.project.project_id;
    let update = BrandingUpdate { message, support_email, support_url, return_url, return_hosts };
    app.store.save_branding(pid, &update).await?;
    p.audit(
        &app,
        "project.checkout",
        "project",
        Some(&pid.to_string()),
        serde_json::json!({ "return_url": update.return_url, "return_hosts": update.return_hosts }),
    )
    .await;
    Ok(ok_redirect(&app, &back, "Checkout settings saved."))
}

// ---- exchange --------------------------------------------------------------------

#[derive(Template)]
#[template(path = "dashboard/settings_exchange.html")]
struct ExchangePage {
    shell: Shell,
    pid: i64,
    tab: &'static str,
    enabled: bool,
    key_set: bool,
    markup: String,
    min_kyc: String,
    coins: String,
    hidden_countries: String,
    /// The country of this request. Empty when the server does not get it.
    country: &'static str,
    coin_count: usize,
    supported: bool,
    can_edit: bool,
    markups: Vec<&'static str>,
    ratings: Vec<&'static str>,
}

async fn exchange_page(State(app): State<App>, country: Country, p: Proj) -> DashResult {
    let pid = p.project.project_id;
    let s = app.store.exchange_settings(pid).await?;
    let coin_count = app.store.exchange_coins().await?.len();
    let shell = Shell::new(&app, &p.user, Some(&p.project), "settings", "Exchange settings").await;
    Ok(page(
        &app,
        &ExchangePage {
            shell,
            pid,
            tab: "exchange",
            enabled: s.enabled,
            key_set: s.key_sealed.is_some(),
            markup: s.markup.normalize().to_string(),
            min_kyc: s.min_kyc,
            coins: s.coins.join(", "),
            hidden_countries: s.hidden_countries.join(", ").to_ascii_lowercase(),
            country: country.0.unwrap_or_default(),
            coin_count,
            supported: exchange::supported(&app),
            can_edit: p.role >= ProjectRole::Admin,
            markups: exchange::MARKUPS.to_vec(),
            ratings: exchange::KYC_RATINGS.to_vec(),
        },
    ))
}

#[derive(Deserialize)]
struct ExchangeForm {
    #[serde(default)]
    enabled: Option<String>,
    #[serde(default)]
    api_key: String,
    #[serde(default)]
    markup: String,
    #[serde(default)]
    min_kyc: String,
    #[serde(default)]
    coins: String,
    #[serde(default)]
    countries: String,
    #[serde(default)]
    totp: String,
}

async fn save_exchange(State(app): State<App>, p: Proj, Form(f): Form<ExchangeForm>) -> DashResult {
    p.require(ProjectRole::Admin)?;
    let back = format!("{}/settings/exchange", p.base(&app));
    if let Err(e) = p.user.check_totp(&app, Some(&f.totp)).await {
        return Ok(err_redirect(&app, &back, &e.public_message()));
    }
    let Some(markup) = exchange::MARKUPS.iter().find(|m| **m == f.markup.trim()).and_then(|m| m.parse::<Decimal>().ok()) else {
        return Ok(err_redirect(&app, &back, "Choose a markup of 0, 1, 1.65 or 3 %."));
    };
    let min_kyc = f.min_kyc.trim().to_ascii_uppercase();
    if !exchange::KYC_RATINGS.contains(&min_kyc.as_str()) {
        return Ok(err_redirect(&app, &back, "Choose a KYC rating from A to D."));
    }
    let mut coins: Vec<String> = Vec::new();
    for c in f.coins.split([',', ' ', '\n']).map(|c| c.trim().to_ascii_lowercase()).filter(|c| !c.is_empty()) {
        if c.len() > 40 || !c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b':' || b == b'-' || b == b'_') {
            return Ok(err_redirect(&app, &back, &format!("`{c}` is not a coin ticker.")));
        }
        if !coins.contains(&c) {
            coins.push(c);
        }
    }
    let hidden_countries = match exchange::countries::parse(&f.countries) {
        Ok(list) => list,
        Err(entry) => {
            let text = format!("`{entry}` is not a country code. Use two letters, such as `us` or `gb`, or `europe`.");
            return Ok(err_redirect(&app, &back, &text));
        }
    };
    let pid = p.project.project_id;
    let key = f.api_key.trim();
    let sealed = if key.is_empty() {
        None
    } else {
        if key.len() > 200 || key.contains(char::is_whitespace) {
            return Ok(err_redirect(&app, &back, "The API key is not valid."));
        }
        if exchange::supported(&app) {
            let client = exchange::client_for_key(&app, key);
            if let Err(e) = exchange::refresh_coins_with(&app, &client).await {
                return Ok(err_redirect(&app, &back, &format!("The exchange did not accept the key: {}", e.public_message())));
            }
        }
        Some(app.sealer.seal_str("trocador_key", key))
    };
    let enabled = f.enabled.is_some();
    let has_key = sealed.is_some() || app.store.exchange_settings(pid).await?.key_sealed.is_some();
    if enabled && !has_key {
        return Ok(err_redirect(&app, &back, "Enter a Trocador API key to turn the exchange on."));
    }
    let key_changed = sealed.is_some();
    let settings = ExchangeSettings { enabled, key_sealed: sealed, markup, min_kyc, coins, hidden_countries };
    app.store.save_exchange_settings(pid, &settings).await?;
    if enabled && let Err(e) = exchange::refresh_coins_if_stale(&app).await {
        tracing::warn!(error = %e, "exchange coin list refresh failed");
    }
    p.audit(
        &app,
        "project.exchange",
        "project",
        Some(&pid.to_string()),
        serde_json::json!({
            "enabled": enabled,
            "key_changed": key_changed,
            "markup": markup.to_string(),
            "min_kyc": settings.min_kyc,
            "coins": settings.coins,
            "hidden_countries": settings.hidden_countries,
        }),
    )
    .await;
    Ok(ok_redirect(&app, &back, "Exchange settings saved."))
}

#[derive(Deserialize)]
struct TotpForm {
    #[serde(default)]
    totp: String,
}

async fn remove_exchange_key(State(app): State<App>, p: Proj, Form(f): Form<TotpForm>) -> DashResult {
    p.require(ProjectRole::Admin)?;
    let back = format!("{}/settings/exchange", p.base(&app));
    if let Err(e) = p.user.check_totp(&app, Some(&f.totp)).await {
        return Ok(err_redirect(&app, &back, &e.public_message()));
    }
    let pid = p.project.project_id;
    app.store.clear_exchange_key(pid).await?;
    p.audit(&app, "project.exchange_key_remove", "project", Some(&pid.to_string()), serde_json::json!({})).await;
    Ok(ok_redirect(&app, &back, "API key removed. The exchange is off."))
}

// ---- checkout domain ---------------------------------------------------------------

#[derive(Template)]
#[template(path = "dashboard/settings_domain.html")]
struct DomainPage {
    shell: Shell,
    pid: i64,
    tab: &'static str,
    domain: String,
    site_host: String,
    is_admin: bool,
    example: String,
}

async fn domain_page(State(app): State<App>, p: Proj) -> DashResult {
    let pid = p.project.project_id;
    let domain = app.store.checkout_domain(pid).await?.unwrap_or_default();
    let shell = Shell::new(&app, &p.user, Some(&p.project), "settings", "Checkout domain").await;
    Ok(page(
        &app,
        &DomainPage {
            shell,
            pid,
            tab: "domain",
            example: crate::http::payment_url(&app, Some(if domain.is_empty() { "pay.example.com" } else { &domain }), "…")
                .unwrap_or_default(),
            domain,
            site_host: app.site.host().unwrap_or_default(),
            is_admin: p.user.is_admin(),
        },
    ))
}

#[derive(Deserialize)]
struct DomainForm {
    #[serde(default)]
    domain: String,
    #[serde(default)]
    totp: String,
}

async fn save_domain(State(app): State<App>, p: Proj, Form(f): Form<DomainForm>) -> DashResult {
    p.user.require_admin()?;
    let back = format!("{}/settings/domain", p.base(&app));
    if let Err(e) = p.user.check_totp(&app, Some(&f.totp)).await {
        return Ok(err_redirect(&app, &back, &e.public_message()));
    }
    let raw = f.domain.trim().trim_end_matches('.').to_ascii_lowercase();
    let raw = raw.strip_prefix("https://").unwrap_or(&raw).trim_end_matches('/').to_string();
    let domain = (!raw.is_empty()).then_some(raw);
    if let Some(d) = &domain {
        if !branding::valid_host(d) {
            return Ok(err_redirect(&app, &back, "Enter a host name, for example pay.example.com."));
        }
        if Some(d) == app.site.host().as_ref() {
            return Ok(err_redirect(&app, &back, "The checkout domain must differ from the site host."));
        }
    }
    let pid = p.project.project_id;
    if let Err(e) = app.store.set_checkout_domain(pid, domain.as_deref()).await {
        return Ok(err_redirect(&app, &back, &e.public_message()));
    }
    p.audit(&app, "project.checkout_domain", "project", Some(&pid.to_string()), serde_json::json!({ "domain": domain })).await;
    Ok(ok_redirect(&app, &back, if domain.is_some() { "Checkout domain saved." } else { "Checkout domain removed." }))
}
