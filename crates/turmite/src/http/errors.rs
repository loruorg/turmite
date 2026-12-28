//! Error pages for browsers. Extractors, the router and the rate limits answer with plain text or
//! JSON. A person gets a page with a way out instead.

use askama::Template;
use axum::{
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};

use crate::{
    app::App,
    error::Error,
    http::{checkout::PageError, dashboard, middleware::Area},
};

/// Seconds until a status frame that failed loads again.
const FRAME_RETRY_SECS: u32 = 10;

#[derive(Template)]
#[template(path = "checkout/frame_retry.html")]
struct FrameRetry<'a> {
    base: &'a str,
    refresh_url: &'a str,
    seconds: u32,
}

fn is_html(r: &Response) -> bool {
    r.headers().get(header::CONTENT_TYPE).is_some_and(|v| v.as_bytes().starts_with(b"text/html"))
}

fn error_for(status: StatusCode) -> Error {
    match status {
        StatusCode::NOT_FOUND => Error::NotFound,
        StatusCode::TOO_MANY_REQUESTS => Error::TooManyRequests,
        StatusCode::METHOD_NOT_ALLOWED => Error::MethodNotAllowed,
        StatusCode::PAYLOAD_TOO_LARGE => Error::BadRequest("The upload is too large.".into()),
        s if s.is_server_error() => Error::Unavailable("The server has a problem. Try again in a minute.".into()),
        _ => Error::BadRequest("The server cannot read this request. Go back and try again.".into()),
    }
}

/// The page to send in place of `resp`, when `resp` is an error that a browser shows badly. `here` is
/// the path of the request.
pub fn page_for(app: &App, area: Area, here: &str, resp: &Response) -> Option<Response> {
    let status = resp.status();
    if !status.is_client_error() && !status.is_server_error() {
        return None;
    }
    let mut page = match area {
        Area::Api | Area::Assets => return None,
        // The frame reloads itself. An error without a reload would stop the live status for good.
        Area::CheckoutFrame if status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS => {
            dashboard::render(&FrameRetry { base: app.config.base_path(), refresh_url: here, seconds: FRAME_RETRY_SECS })
        }
        _ if is_html(resp) => return None,
        Area::Checkout | Area::CheckoutFrame => PageError::from(error_for(status)).into_response(),
        Area::Dashboard | Area::Health | Area::Other => dashboard::DashError(error_for(status)).into_response(),
    };
    *page.status_mut() = status;
    for name in [header::ALLOW, header::RETRY_AFTER] {
        if let Some(v) = resp.headers().get(&name) {
            page.headers_mut().insert(name, v.clone());
        }
    }
    if status == StatusCode::TOO_MANY_REQUESTS && !page.headers().contains_key(header::RETRY_AFTER) {
        page.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("60"));
    }
    Some(page)
}
