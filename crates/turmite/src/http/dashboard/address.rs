//! Server, Public address: where customers pay and where shops call the API.

use std::time::Duration;

use askama::Template;
use axum::{Form, Router, extract::State, routing::get};
use serde::Deserialize;

use super::{DashResult, Shell, User, err_redirect, ok_redirect, page};
use crate::{app::App, site::Address};

/// How long the check of a new address waits for an answer.
const CHECK_TIMEOUT: Duration = Duration::from_secs(6);

pub fn routes() -> Router<App> {
    Router::new().route("/admin/address", get(address_page).post(save_address))
}

#[derive(Template)]
#[template(path = "dashboard/address.html")]
struct AddressPage {
    shell: Shell,
    address: String,
    editable: bool,
}

async fn address_page(State(app): State<App>, user: User) -> DashResult {
    user.require_admin()?;
    let shell = Shell::new(&app, &user, None, "address", "Public address").await;
    let address = app.site.saved().unwrap_or_default();
    Ok(page(&app, &AddressPage { shell, address, editable: app.site.set_in_dashboard() }))
}

#[derive(Deserialize)]
struct AddressForm {
    address: String,
    #[serde(default)]
    totp: String,
}

async fn save_address(State(app): State<App>, user: User, Form(f): Form<AddressForm>) -> DashResult {
    user.require_admin()?;
    let back = app.path("/dashboard/admin/address");
    // Who controls the address controls where customers pay.
    if let Err(e) = user.check_totp(&app, Some(&f.totp)).await {
        return Ok(err_redirect(&app, &back, &e.public_message()));
    }
    let address = match Address::parse(app.config.mode.is_mainnet(), &f.address) {
        Ok(a) => a,
        Err(e) => return Ok(err_redirect(&app, &back, &e.public_message())),
    };
    if app.store.project_for_checkout_domain(&address.host).await?.is_some() {
        return Ok(err_redirect(&app, &back, "A project has this host name as its checkout domain. Enter another one."));
    }
    let before = app.site.saved();
    if let Err(e) = app.site.save(&app.store, &address).await {
        return Ok(err_redirect(&app, &back, &e.public_message()));
    }
    let address = address.url;
    user.audit(&app, None, "server.address", "server", None, serde_json::json!({ "from": before, "to": address })).await;
    if answers(&app, &address).await {
        Ok(ok_redirect(&app, &back, "Address saved. Turmite answers there."))
    } else {
        Ok(err_redirect(
            &app,
            &back,
            &format!("Address saved, but Turmite got no answer at {address}/healthz. Check the domain and the tunnel or proxy."),
        ))
    }
}

/// True when a Turmite server answers at the address.
async fn answers(app: &App, address: &str) -> bool {
    let request = app.http.get(format!("{address}/healthz")).timeout(CHECK_TIMEOUT).send();
    match request.await {
        Ok(r) if r.status().is_success() => r.text().await.is_ok_and(|body| body.trim() == "ok"),
        _ => false,
    }
}
