//! Request plumbing shared by every route.

use std::net::{IpAddr, SocketAddr};

use axum::{
    extract::{ConnectInfo, FromRequestParts, Request, State},
    http::{HeaderMap, HeaderValue, Method, header, request::Parts},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{
    app::App,
    error::Error,
    http::{checkout, hosts},
};

/// Strip the site URL path (`/pay` in `https://example.com/pay`) from the request path.
/// Requests without the prefix are served at the root.
pub fn strip_prefix(prefix: &str, mut req: Request) -> Request {
    if prefix.is_empty() {
        return req;
    }
    let path = req.uri().path();
    let rest = if path == prefix { Some("/") } else { path.strip_prefix(prefix).filter(|r| r.starts_with('/')) };
    if let Some(rest) = rest {
        let pq = match req.uri().query() {
            Some(q) => format!("{rest}?{q}"),
            None => rest.to_string(),
        };
        let mut parts = req.uri().clone().into_parts();
        if let Ok(p) = pq.parse() {
            parts.path_and_query = Some(p);
            if let Ok(uri) = axum::http::Uri::from_parts(parts) {
                *req.uri_mut() = uri;
            }
        }
    }
    req
}

/// The client address: the socket peer, or the rightmost untrusted `X-Forwarded-For` hop
/// when the peer is a trusted proxy. When every hop is trusted, the address that Cloudflare reports.
#[derive(Clone, Copy, Debug)]
pub struct ClientIp(pub IpAddr);

impl ClientIp {
    pub fn key(&self) -> String {
        self.0.to_string()
    }

    /// Key for rate limits. One IPv6 customer owns a whole /64, so the limit covers the /64.
    pub fn limit_key(&self) -> String {
        match self.0 {
            IpAddr::V4(ip) => ip.to_string(),
            IpAddr::V6(ip) => {
                let s = ip.segments();
                format!("{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3])
            }
        }
    }
}

pub fn client_ip(app: &App, peer: Option<IpAddr>, headers: &HeaderMap) -> IpAddr {
    let unspecified = IpAddr::from([0u8, 0, 0, 0]);
    let Some(peer) = peer else { return unspecified };
    // A socket on `[::]` shows IPv4 peers as `::ffff:a.b.c.d`.
    let peer = peer.to_canonical();
    let trusted = |ip: &IpAddr| app.config.trusted_proxies.iter().any(|n| n.contains(ip));
    let hops: Vec<&str> =
        headers.get_all("x-forwarded-for").iter().flat_map(|v| v.to_str().unwrap_or("").split(',')).map(str::trim).collect();
    let mut hops = hops.into_iter().rev();
    // From the nearest hop to the farthest. Each trusted hop vouches for the one before it. An entry
    // that is not an address ends the chain: what is left of it can be forged.
    let mut client = peer;
    while trusted(&client) {
        let Some(hop) = hops.next() else {
            // Traefik replaces the header with the address of Cloudflare, so the visitor is only in Cloudflare's own header.
            return cloudflare_visitor(headers).unwrap_or(client);
        };
        match parse_hop(hop) {
            Some(ip) => client = ip,
            None => break,
        }
    }
    client
}

/// The visitor as Cloudflare reports it. Anyone can send this header, so use it only behind a trusted hop.
fn cloudflare_visitor(headers: &HeaderMap) -> Option<IpAddr> {
    // Of several values, the last one is from the nearest proxy.
    headers.get_all("cf-connecting-ip").iter().next_back()?.to_str().ok().and_then(parse_hop)
}

/// True when `ip` is the address of a proxy that the server does not know, not of the visitor.
pub fn is_proxy_address(ip: ClientIp, headers: &HeaderMap) -> bool {
    !crate::netguard::is_public_ip(ip.0) || cloudflare_visitor(headers).is_some_and(|v| v != ip.0)
}

/// An address in `X-Forwarded-For`. Some proxies add the port.
fn parse_hop(s: &str) -> Option<IpAddr> {
    s.parse::<IpAddr>()
        .or_else(|_| s.parse::<SocketAddr>().map(|a| a.ip()))
        .or_else(|_| s.trim_start_matches('[').trim_end_matches(']').parse())
        .ok()
        .map(|ip: IpAddr| ip.to_canonical())
}

impl FromRequestParts<App> for ClientIp {
    type Rejection = std::convert::Infallible;
    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, Self::Rejection> {
        let peer = parts.extensions.get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip());
        Ok(ClientIp(client_ip(app, peer, &parts.headers)))
    }
}

/// The visitor's country as the proxy in front of the server reports it, when the peer is a trusted
/// proxy. `None` when no proxy reports it, or when the proxy does not know it.
#[derive(Clone, Copy, Debug)]
pub struct Country(pub Option<&'static str>);

const COUNTRY_HEADER: &str = "cf-ipcountry";

impl FromRequestParts<App> for Country {
    type Rejection = std::convert::Infallible;
    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, Self::Rejection> {
        let peer = parts.extensions.get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip().to_canonical());
        let trusted = peer.is_some_and(|ip| app.config.trusted_proxies.iter().any(|n| n.contains(&ip)));
        // Of several values, the last one is from the nearest proxy.
        let value = parts.headers.get_all(COUNTRY_HEADER).iter().next_back().filter(|_| trusted);
        Ok(Country(value.and_then(|v| v.to_str().ok()).and_then(crate::exchange::countries::code)))
    }
}

/// Who sent a checkout request.
#[derive(Clone, Debug)]
pub struct Visitor {
    pub ip: ClientIp,
    pub country: Country,
    pub user_agent: Option<String>,
    pub language: Option<String>,
}

impl FromRequestParts<App> for Visitor {
    type Rejection = std::convert::Infallible;
    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, Self::Rejection> {
        let ip = ClientIp::from_request_parts(parts, app).await?;
        let country = Country::from_request_parts(parts, app).await?;
        let text = |name| {
            let v = parts.headers.get(name)?;
            Some(String::from_utf8_lossy(v.as_bytes()).chars().take(500).collect::<String>())
        };
        Ok(Visitor { ip, country, user_agent: text(header::USER_AGENT), language: text(header::ACCEPT_LANGUAGE) })
    }
}

/// Which part of the server a path belongs to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Area {
    Api,
    Checkout,
    CheckoutFrame,
    Dashboard,
    Assets,
    /// The health check, for monitors at any host name.
    Health,
    Other,
}

pub fn area(path: &str) -> Area {
    if path.starts_with("/v1/") || path == "/v1" {
        Area::Api
    } else if (path.starts_with("/pay/") || path.starts_with("/x/")) && path.ends_with("/status") {
        Area::CheckoutFrame
    } else if path.starts_with("/pay/") || path.starts_with("/i/") || path.starts_with("/x/") {
        Area::Checkout
    } else if path.starts_with("/dashboard") || path == "/" {
        Area::Dashboard
    } else if path.starts_with("/assets/") || path.starts_with("/branding/") || path == "/favicon.svg" {
        Area::Assets
    } else if path == "/healthz" {
        Area::Health
    } else {
        Area::Other
    }
}

const CSP_CHECKOUT: &str = "default-src 'none'; style-src 'self'; style-src-attr 'unsafe-inline'; img-src 'self' data:; \
    font-src 'self'; frame-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'";
const CSP_FRAME: &str = "default-src 'none'; style-src 'self'; style-src-attr 'unsafe-inline'; img-src 'self' data:; \
    font-src 'self'; form-action 'self'; frame-ancestors 'self'; base-uri 'none'";
const CSP_DASHBOARD: &str = "default-src 'self'; script-src 'self'; style-src 'self'; style-src-attr 'unsafe-inline'; \
    img-src 'self' data:; font-src 'self'; connect-src 'self'; form-action 'self'; frame-src 'self'; frame-ancestors 'none'; base-uri 'none'";
const CSP_API: &str = "default-src 'none'; frame-ancestors 'none'";

/// Security headers, rate limits and the cross-site check for dashboard forms.
pub async fn guard(State(app): State<App>, req: Request, next: Next) -> Response {
    let area = area(req.uri().path());
    let here = req.uri().path_and_query().map(|p| app.path(p.as_str())).unwrap_or_default();
    let https = hosts::needs_https(&app, req.headers());
    let headers = req.headers().clone();
    let mut resp = checked(&app, area, req, next).await;
    if let Some(page) = crate::http::errors::page_for(&app, area, &here, &resp) {
        resp = page;
    }
    resp = checkout::branded_error(&app, &headers, resp).await;
    resp = hosts::neutral_api_error(&app, &headers, resp).await;
    add_headers(area, https, &mut resp);
    resp
}

async fn checked(app: &App, area: Area, req: Request, next: Next) -> Response {
    let peer = req.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip());
    let ip = ClientIp(client_ip(app, peer, req.headers()));

    let limiter = match area {
        Area::Api => Some(&app.limits.api),
        Area::Checkout | Area::CheckoutFrame => Some(&app.limits.checkout),
        _ => None,
    };
    if let Some(l) = limiter
        && !l.hit(&ip.limit_key())
    {
        return Error::TooManyRequests.into_response();
    }

    if let Some(resp) = hosts::refuse(app, req.headers(), area).await {
        return resp;
    }

    if area == Area::Dashboard && !matches!(*req.method(), Method::GET | Method::HEAD) && !hosts::same_origin(app, req.headers()) {
        let page = app.site.url().map_or("the dashboard".to_string(), |u| format!("{u}/dashboard"));
        let text = format!("Cross-site request refused. Open {page} and try again.");
        return crate::http::dashboard::DashError(Error::Forbidden(text)).into_response();
    }

    next.run(req).await
}

/// `https` is true when this response belongs to an HTTPS address.
fn add_headers(area: Area, https: bool, resp: &mut Response) {
    let h = resp.headers_mut();
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert("referrer-policy", HeaderValue::from_static("same-origin"));
    let (csp, frame) = match area {
        Area::Checkout => (CSP_CHECKOUT, "DENY"),
        Area::CheckoutFrame => (CSP_FRAME, "SAMEORIGIN"),
        Area::Dashboard => (CSP_DASHBOARD, "DENY"),
        Area::Api => (CSP_API, "DENY"),
        Area::Health | Area::Other => (CSP_CHECKOUT, "DENY"),
        Area::Assets => ("", "DENY"),
    };
    if !csp.is_empty() && !h.contains_key(header::CONTENT_SECURITY_POLICY) {
        h.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(csp));
    }
    if !h.contains_key(header::X_FRAME_OPTIONS) {
        h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static(frame));
    }
    if https {
        h.insert(header::STRICT_TRANSPORT_SECURITY, HeaderValue::from_static("max-age=31536000"));
        secure_cookies(h);
    }
    if matches!(area, Area::Dashboard | Area::Checkout | Area::CheckoutFrame) && !h.contains_key(header::CACHE_CONTROL) {
        h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
}

/// Add `Secure` to each cookie of a response.
fn secure_cookies(h: &mut HeaderMap) {
    let cookies: Vec<HeaderValue> = h.get_all(header::SET_COOKIE).iter().cloned().collect();
    h.remove(header::SET_COOKIE);
    for cookie in cookies {
        let secure = HeaderValue::from_bytes(&[cookie.as_bytes(), b"; Secure"].concat()).unwrap_or(cookie);
        h.append(header::SET_COOKIE, secure);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_prefix() {
        let req = Request::builder().uri("/pay/v1/status?x=1").body(axum::body::Body::empty()).unwrap();
        assert_eq!(strip_prefix("/pay", req).uri().to_string(), "/v1/status?x=1");
        let req = Request::builder().uri("/payx").body(axum::body::Body::empty()).unwrap();
        assert_eq!(strip_prefix("/pay", req).uri().to_string(), "/payx");
        let req = Request::builder().uri("/pay").body(axum::body::Body::empty()).unwrap();
        assert_eq!(strip_prefix("/pay", req).uri().to_string(), "/");
    }

    #[test]
    fn areas() {
        assert_eq!(area("/v1/payment"), Area::Api);
        assert_eq!(area("/pay/abc/status"), Area::CheckoutFrame);
        assert_eq!(area("/pay/abc"), Area::Checkout);
        assert_eq!(area("/x/abc/status"), Area::CheckoutFrame);
        assert_eq!(area("/x/abc"), Area::Checkout);
        assert_eq!(area("/dashboard/login"), Area::Dashboard);
        assert_eq!(area("/healthz"), Area::Health);
        assert_eq!(area("/healthz/x"), Area::Other);
    }
}
