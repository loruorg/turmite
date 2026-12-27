//! The checkout with sample data, in a frame of the settings pages.

use axum::{
    Router,
    extract::{RawQuery, State},
    http::{HeaderValue, header},
    response::{IntoResponse, Response},
    routing::get,
};
use chrono::{Duration, Utc};
use rust_decimal::Decimal;

use super::{DashResult, Proj, render, theme_settings::theme_from_form};
use crate::{
    app::App,
    branding::Look,
    db::{BrandingRow, PaymentRow},
    domain::{PaymentStatus, Settlement},
    error::Error,
    http::checkout::{self, InvoicePage, PaymentFacts, PaymentPage},
    theme::{self, Mode, Named},
};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/p/{pid}/settings/preview", get(preview))
        .route("/p/{pid}/settings/preview/status", get(preview_status))
        .route("/p/{pid}/settings/preview/theme.css", get(preview_sheet))
}

/// Coins for the first page when the project has no wallet yet.
const SAMPLE_COINS: [&str; 6] = ["btc", "eth", "usdttrc20", "trx", "usdcsol", "xmr"];

const PREVIEW_CSP: &str = "default-src 'none'; style-src 'self'; style-src-attr 'unsafe-inline'; img-src 'self' data:; \
    font-src 'self'; frame-src 'self'; form-action 'none'; frame-ancestors 'self'; base-uri 'none'";

fn framed(mut r: Response) -> Response {
    let h = r.headers_mut();
    h.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(PREVIEW_CSP));
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("SAMEORIGIN"));
    r
}

/// The query of a preview: `state` is the page to show, `show` the palette of an automatic theme. The fields
/// of the theme form, if any, take the place of the saved theme.
struct View {
    query: String,
    state: String,
    /// The branding of the project with the theme to show.
    branding: BrandingRow,
}

impl View {
    async fn load(app: &App, p: &Proj, query: Option<String>) -> Result<Self, Error> {
        let query = query.unwrap_or_default();
        let mut branding = app.store.branding(p.project.project_id).await?;
        if let Some(t) = theme_from_form(&query)? {
            branding.theme = t;
        }
        let get = |name: &str| url::form_urlencoded::parse(query.as_bytes()).find(|(k, _)| k == name).map(|(_, v)| v.into_owned());
        if branding.theme.mode == Mode::Auto {
            branding.theme.mode = get("show").and_then(|v| Mode::parse(&v)).unwrap_or_default();
        }
        Ok(View { state: get("state").unwrap_or_default(), branding, query })
    }

    fn path(&self, app: &App, p: &Proj, file: &str) -> String {
        format!("{}/settings/preview/{file}?{}", p.base(app), self.query)
    }

    fn look(&self, app: &App, p: &Proj) -> Look {
        Look { stylesheet: self.path(app, p, "theme.css"), ..Look::new(app, &self.branding) }
    }
}

/// A sample payment in the given state.
fn sample(state: &str, an_id: i64, network_id: i64) -> PaymentRow {
    let now = Utc::now();
    let pay_amount = Decimal::new(153846, 8);
    let (status, confirmations, paid) = match state {
        "confirming" => (PaymentStatus::Confirming, 1, pay_amount),
        "partial" => (PaymentStatus::PartiallyPaid, 1, Decimal::new(61538, 8)),
        "paid" => (PaymentStatus::Finished, 3, pay_amount),
        "expired" => (PaymentStatus::Expired, 0, Decimal::ZERO),
        _ => (PaymentStatus::Waiting, 0, Decimal::ZERO),
    };
    PaymentRow {
        payment_id: 0,
        project_id: 0,
        invoice_id: None,
        token: "preview".into(),
        asset_network_id: an_id,
        network_id,
        purchase_id: "0".into(),
        order_id: Some("1042".into()),
        order_description: None,
        price_amount: Decimal::new(100, 0),
        price_currency: "usd".into(),
        pay_address: "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh".into(),
        payin_extra_id: None,
        pay_amount,
        actually_paid: paid,
        outcome_amount: None,
        network_fee_amount: Decimal::ZERO,
        status,
        status_seq: 0,
        settlement: Settlement::None,
        confirmations,
        ipn_callback_url: None,
        success_url: Some("https://shop.example/thanks".into()),
        cancel_url: None,
        rate: None,
        expires_at: if status == PaymentStatus::Expired { now - Duration::minutes(1) } else { now + Duration::minutes(42) },
        paid_at: None,
        created_at: now - Duration::minutes(18),
        updated_at: now,
    }
}

/// The page where the customer chooses a coin.
async fn sample_invoice(app: &App, p: &Proj, look: Look) -> Result<InvoicePage, Error> {
    let mut coins = checkout::enabled_coins(app, p.project.project_id).await?;
    if coins.is_empty() {
        coins = app.store.list_asset_networks().await?.into_iter().filter(|a| SAMPLE_COINS.contains(&a.ticker.as_str())).collect();
    }
    Ok(InvoicePage {
        title: format!("Pay {}", look.store),
        look,
        base: app.config.base_path().to_string(),
        token: "preview".into(),
        amount: checkout::fmt_fiat(Decimal::new(100, 0), "usd"),
        description: "Order 1042".into(),
        groups: checkout::coin_groups(&coins, None),
        error: String::new(),
        expired: false,
        cancel_url: String::new(),
        exchange: false,
    })
}

async fn preview(State(app): State<App>, p: Proj, RawQuery(query): RawQuery) -> DashResult {
    let v = View::load(&app, &p, query).await?;
    let look = v.look(&app, &p);
    if v.state == "choose" {
        return Ok(framed(render(&sample_invoice(&app, &p, look).await?)));
    }
    let an = app.store.asset_network_by_ticker("btc").await?;
    let pay = sample(&v.state, an.asset_network_id, an.network.network_id);
    let mut page = PaymentPage::new(&app, look, &pay, &an);
    page.frame_src = v.path(&app, &p, "status");
    page.wallet_link = "#".into();
    page.exchange_href = if pay.status == PaymentStatus::Waiting { "#".into() } else { String::new() };
    Ok(framed(render(&page)))
}

async fn preview_status(State(app): State<App>, p: Proj, RawQuery(query): RawQuery) -> DashResult {
    let v = View::load(&app, &p, query).await?;
    let mut an = app.store.asset_network_by_ticker("btc").await?;
    an.network.confirmations_required = 3;
    let pay = sample(&v.state, an.asset_network_id, an.network.network_id);
    let facts = PaymentFacts { status_changed_at: Utc::now(), return_url: None, invoice_href: String::new() };
    let mut frame = checkout::payment_frame(&app, v.look(&app, &p), &pay, &an, &facts, "");
    // The state of the sample never changes.
    frame.refresh_url = String::new();
    for a in &mut frame.actions {
        a.href = "#".into();
    }
    Ok(framed(render(&frame)))
}

/// The style sheet of the theme in the query. The header `x-theme-problem` says why it cannot be saved.
async fn preview_sheet(State(app): State<App>, p: Proj, RawQuery(query): RawQuery) -> DashResult {
    let v = View::load(&app, &p, query).await?;
    let mut r = theme::sheet(&v.branding.theme, &v.branding.theme_css).into_response();
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/css; charset=utf-8"));
    if let Err(e) = v.branding.theme.check()
        && let Ok(text) = HeaderValue::from_str(&e.public_message())
    {
        h.insert("x-theme-problem", text);
    }
    Ok(r)
}
