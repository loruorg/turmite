//! Which pages each host name serves, and from where the dashboard takes a form.
//!
//! A project's checkout domain serves only the customer pages and the merchant API. With
//! `TURMITE_SITE_URL`, every other host serves everything, because the reverse proxy decides who gets here.
//! When the address is set in the dashboard, the server can be open on a local network without a proxy. Then
//! the public address serves everything, a local host serves the dashboard, and no other host serves pages.

use axum::{
    body::Body,
    http::{HeaderMap, header},
    response::{IntoResponse, Response},
};

use super::{checkout::PageError, dashboard::DashError, middleware::Area};
use crate::{
    app::App,
    db::BrandingRow,
    error::{self, Error, Result, WithoutHint},
    site,
};

/// Host of a request, lowercase, without the port.
pub fn request_host(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get(header::HOST)?.to_str().ok()?;
    let host = match raw.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or(""),
        None => raw.rsplit_once(':').map_or(raw, |(h, _)| h),
    };
    Some(host.trim_end_matches('.').to_ascii_lowercase()).filter(|h| !h.is_empty())
}

/// The project whose checkout domain served this request, if any.
pub async fn checkout_domain_project(app: &App, headers: &HeaderMap) -> Result<Option<i64>> {
    match request_host(headers) {
        Some(host) if Some(&host) != app.site.host().as_ref() => app.store.project_for_checkout_domain(&host).await,
        _ => Ok(None),
    }
}

/// The project whose checkout domain served this request, when its theme does not show "Payments by Turmite".
/// Then no public answer on this domain names Turmite.
pub async fn own_brand(app: &App, headers: &HeaderMap) -> Result<Option<BrandingRow>> {
    match checkout_domain_project(app, headers).await? {
        Some(pid) => Ok(Some(app.store.branding(pid).await?).filter(|b| !b.theme.credit)),
        None => Ok(None),
    }
}

/// An API error for a domain with its own brand: without the hint that names Turmite.
pub async fn neutral_api_error(app: &App, headers: &HeaderMap, resp: Response) -> Response {
    let Some(WithoutHint { code, message }) = resp.extensions().get::<WithoutHint>().cloned() else { return resp };
    // When the database does not answer, the short text is right on every host.
    if matches!(own_brand(app, headers).await, Ok(None)) {
        return resp;
    }
    let (mut parts, _) = resp.into_parts();
    parts.headers.remove(header::CONTENT_LENGTH);
    let body = error::body(parts.status, code, &message);
    Response::from_parts(parts, Body::from(body.to_string()))
}

/// True when the cookies of this request must stay on HTTPS. A local host can use plain HTTP.
pub fn needs_https(app: &App, headers: &HeaderMap) -> bool {
    app.site.is_https() && (!app.site.set_in_dashboard() || request_host(headers) == app.site.host())
}

/// The error to send when this host does not serve this part of the server.
pub async fn refuse(app: &App, headers: &HeaderMap, area: Area) -> Option<Response> {
    let error = match check(app, headers, area).await {
        Ok(()) => return None,
        Err(e) => e,
    };
    Some(match area {
        Area::Api => error.into_response(),
        // A checkout domain shows its visitors no part of the dashboard, so its error is a checkout page.
        Area::Dashboard if !matches!(error, Error::NotFound) => DashError(error).into_response(),
        _ => PageError::from(error).into_response(),
    })
}

async fn check(app: &App, headers: &HeaderMap, area: Area) -> Result<()> {
    let on_checkout_domain = match area {
        Area::Assets | Area::Health => return Ok(()),
        // `check_host` compares the project of each customer page with the domain.
        Area::Api | Area::Checkout | Area::CheckoutFrame if !app.site.set_in_dashboard() => return Ok(()),
        _ => checkout_domain_project(app, headers).await?.is_some(),
    };
    if on_checkout_domain {
        return if matches!(area, Area::Dashboard | Area::Other) { Err(Error::NotFound) } else { Ok(()) };
    }
    let host = request_host(headers).unwrap_or_default();
    if !app.site.set_in_dashboard() || app.site.host().is_some_and(|public| public == host) {
        return Ok(());
    }
    let local = site::is_local_host(&host);
    match area {
        Area::Api | Area::Checkout | Area::CheckoutFrame if local && !app.config.mode.is_mainnet() => Ok(()),
        Area::Api | Area::Checkout | Area::CheckoutFrame => Err(match app.site.url() {
            Some(url) => Error::Forbidden(format!("Payments and the API work only at {url}.")),
            None => site::no_address(),
        }),
        _ if local => Ok(()),
        _ => Err(Error::Forbidden(
            "Open the dashboard on your local network or at the public address of this server. To use another address, \
             set TURMITE_SITE_URL."
                .into(),
        )),
    }
}

/// True when a dashboard form comes from this server's own pages.
pub fn same_origin(app: &App, headers: &HeaderMap) -> bool {
    let from = headers
        .get(header::ORIGIN)
        .or_else(|| headers.get(header::REFERER))
        .and_then(|v| v.to_str().ok())
        .and_then(|v| url::Url::parse(v).ok());
    let Some(from) = from else { return false };
    let site = app.site.url().and_then(|u| url::Url::parse(&u).ok());
    if site.as_ref().is_some_and(|s| s.origin() == from.origin()) {
        return true;
    }
    if app.site.set_in_dashboard() {
        // Another site cannot use a local name, so a page of this host is a page of this server. The public
        // address does not get this rule: its pages must come over HTTPS.
        return request_host(headers).is_some_and(|h| site::is_local_host(&h)) && is_requested_host(headers, &from);
    }
    // On testnet, a browser on localhost may use another port than the site URL (dev servers).
    let is_loopback = |u: &url::Url| matches!(u.host_str(), Some("localhost") | Some("127.0.0.1"));
    !app.config.mode.is_mainnet() && is_loopback(&from) && site.as_ref().is_some_and(is_loopback)
}

/// True when `from` has the host and the port of the `Host` header.
fn is_requested_host(headers: &HeaderMap, from: &url::Url) -> bool {
    let Some(host) = headers.get(header::HOST).and_then(|v| v.to_str().ok()) else { return false };
    // The scheme of `from` gives the port when the header has none.
    url::Url::parse(&format!("{}://{host}", from.scheme())).is_ok_and(|requested| requested.origin() == from.origin())
}
