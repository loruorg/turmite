//! HTTP server: merchant API, checkout, dashboard and static assets.

pub mod assets;
pub mod checkout;
pub mod dashboard;
pub mod errors;
pub mod glyphs;
pub mod hosts;
pub mod mcp;
pub mod merchant;
pub mod middleware;
pub mod payouts_api;
pub mod views;

use std::net::SocketAddr;

use axum::{
    Router,
    extract::Request,
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use tower::ServiceExt;
use tower_http::trace::TraceLayer;

use crate::{app::App, error::Result};

/// Site URL path, for pages rendered without the app at hand.
pub static BASE_PATH: std::sync::OnceLock<String> = std::sync::OnceLock::new();

pub fn router(app: App) -> Router {
    let _ = BASE_PATH.set(app.config.base_path().to_string());
    Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/", get(root))
        .merge(merchant::routes().merge(payouts_api::routes()).merge(mcp::routes()).method_not_allowed_fallback(api_method_not_allowed))
        .merge(checkout::routes())
        .merge(assets::routes())
        .nest("/dashboard", dashboard::routes())
        .fallback(not_found)
        .layer(axum::middleware::from_fn_with_state(app.clone(), middleware::guard))
        .layer(TraceLayer::new_for_http())
        .with_state(app)
}

async fn root(axum::extract::State(app): axum::extract::State<App>) -> Redirect {
    Redirect::to(&app.path("/dashboard"))
}

async fn not_found(method: axum::http::Method, uri: axum::http::Uri) -> Response {
    if middleware::area(uri.path()) == middleware::Area::Api {
        let path: String = uri.path().chars().take(200).collect();
        return crate::error::Error::NoEndpoint(format!("{method} {path}"))
            .hint("The endpoints are at https://turmite.com/docs/merchant-api.md")
            .into_response();
    }
    (StatusCode::NOT_FOUND, "Not found.").into_response()
}

async fn api_method_not_allowed() -> Response {
    crate::error::Error::MethodNotAllowed.into_response()
}

/// Base URL of a project's customer pages: `https://<checkout domain>` when the project has one,
/// else the public address of the server. The site URL path applies on both. `None` when there is neither.
pub fn checkout_base(app: &App, checkout_domain: Option<&str>) -> Option<String> {
    match checkout_domain.filter(|d| !d.is_empty()) {
        Some(d) => Some(format!("https://{d}{}", app.config.base_path())),
        None => app.site.url(),
    }
}

/// Public link to a payment page.
pub fn payment_url(app: &App, checkout_domain: Option<&str>, token: &str) -> Option<String> {
    checkout_base(app, checkout_domain).map(|base| format!("{base}/pay/{token}"))
}

/// Public link to an invoice page.
pub fn invoice_url(app: &App, checkout_domain: Option<&str>, token: &str) -> Option<String> {
    checkout_base(app, checkout_domain).map(|base| format!("{base}/i/{token}"))
}

/// Serve until the process stops.
pub async fn serve(app: App) -> Result<()> {
    let listener = tokio::net::TcpListener::bind(app.config.listen)
        .await
        .map_err(|e| crate::error::Error::Internal(format!("bind {}: {e}", app.config.listen)))?;
    tracing::info!(listen = %app.config.listen, site_url = app.site.url(), "turmite listening");
    let prefix = app.config.base_path().to_string();
    let service = router(app).map_request(move |req: Request| middleware::strip_prefix(&prefix, req));
    axum::serve(listener, axum::ServiceExt::into_make_service_with_connect_info::<SocketAddr>(service))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|e| crate::error::Error::Internal(e.to_string()))
}

pub async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = term => {},
    }
}
