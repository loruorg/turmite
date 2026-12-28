use askama::Template;
use axum::{
    Form, Router,
    extract::{Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use chrono::{Duration, Utc};
use serde::Deserialize;

use super::{DashResult, SESSION_IDLE_HOURS, User, cookie_path, read_cookie, render, session_cookie};
use crate::{
    app::App,
    auth,
    crypto::{random_hex, sha256_hex},
    db::UserRow,
    error::Error,
    http::middleware::ClientIp,
};

const PENDING_COOKIE: &str = "turmite_login";

pub fn routes() -> Router<App> {
    Router::new()
        .route("/setup", get(setup_page).post(setup))
        .route("/login", get(login_page).post(login))
        .route("/login/code", get(code_page).post(code))
        .route("/logout", post(logout))
}

#[derive(Template)]
#[template(path = "dashboard/auth.html")]
struct AuthPage {
    base: String,
    mode: &'static str,
    error: String,
    email: String,
    /// The setup code, sent with the setup form.
    setup_code: String,
    /// The operator chose the setup code with `TURMITE_SETUP_CODE`.
    chosen_code: bool,
    testnet: bool,
}

fn auth_page(app: &App, mode: &'static str, error: &str, email: &str) -> Response {
    render(&AuthPage {
        base: app.config.base_path().to_string(),
        mode,
        error: error.to_string(),
        email: email.to_string(),
        setup_code: if mode == "setup" { auth::setup_code(&app.config) } else { String::new() },
        chosen_code: app.config.setup_code.is_some(),
        testnet: !app.config.mode.is_mainnet(),
    })
}

/// Check the code of a setup link. Only the operator can make the link, so a stranger who finds a new
/// server cannot take the root account. Returns the page to show instead when the code is not right.
fn check_setup_code(app: &App, ip: &ClientIp, code: &str) -> Result<(), Box<Response>> {
    let key = ip.limit_key();
    let refuse = |status: StatusCode, error: &str| {
        let mut r = auth_page(app, "setup-code", error, "");
        *r.status_mut() = status;
        Err(Box::new(r))
    };
    if app.limits.setup.is_blocked(&key) {
        return refuse(StatusCode::TOO_MANY_REQUESTS, "Too many wrong codes. Wait 15 minutes.");
    }
    let code = code.trim();
    if code.is_empty() {
        return refuse(StatusCode::OK, "");
    }
    if !crate::crypto::ct_eq(code.as_bytes(), auth::setup_code(&app.config).as_bytes()) {
        app.limits.setup.hit(&key);
        return refuse(StatusCode::FORBIDDEN, "This setup code is wrong.");
    }
    Ok(())
}

#[derive(Deserialize, Default)]
struct SetupQuery {
    #[serde(default)]
    code: String,
}

#[derive(Deserialize)]
struct SetupForm {
    #[serde(default)]
    code: String,
    email: String,
    password: String,
    password2: String,
}

async fn setup_page(State(app): State<App>, ip: ClientIp, Query(q): Query<SetupQuery>) -> DashResult {
    if app.store.user_count().await? > 0 {
        return Ok(Redirect::to(&app.path("/dashboard/login")).into_response());
    }
    if let Err(page) = check_setup_code(&app, &ip, &q.code) {
        return Ok(*page);
    }
    Ok(auth_page(&app, "setup", "", ""))
}

/// The first account becomes root and gets a first project.
async fn setup(State(app): State<App>, ip: ClientIp, headers: HeaderMap, Form(f): Form<SetupForm>) -> DashResult {
    if app.store.user_count().await? > 0 {
        return Ok(Redirect::to(&app.path("/dashboard/login")).into_response());
    }
    if let Err(page) = check_setup_code(&app, &ip, &f.code) {
        return Ok(*page);
    }
    let email = f.email.trim().to_string();
    if !email.contains('@') || email.len() > 254 {
        return Ok(auth_page(&app, "setup", "Enter a valid email address.", &email));
    }
    if f.password != f.password2 {
        return Ok(auth_page(&app, "setup", "The passwords do not match.", &email));
    }
    if let Err(e) = auth::check_password_policy(&f.password) {
        return Ok(auth_page(&app, "setup", &e.public_message(), &email));
    }
    let hash = auth::hash_password(&f.password).await?;
    let user_id = match app.store.create_user(&email, &hash, "root").await {
        Ok(id) => id,
        Err(Error::Conflict(_)) => return Ok(Redirect::to(&app.path("/dashboard/login")).into_response()),
        Err(e) => return Err(e.into()),
    };
    if app.store.list_projects().await?.is_empty() {
        let secret = app.sealer.seal_str("ipn_secret", &random_hex(24));
        app.store.create_project("My shop", &secret).await?;
    }
    app.store
        .insert_audit(
            Some(user_id),
            None,
            "user",
            "user.setup",
            "user",
            Some(&user_id.to_string()),
            &serde_json::json!({}),
            Some(&ip.key()),
        )
        .await?;
    start_session(&app, user_id, &ip, &headers).await
}

#[derive(Deserialize)]
struct LoginForm {
    email: String,
    password: String,
}

async fn login_page(State(app): State<App>, user: Option<User>) -> DashResult {
    if user.is_some() {
        return Ok(Redirect::to(&app.path("/dashboard")).into_response());
    }
    if app.store.user_count().await? == 0 {
        return Ok(Redirect::to(&app.path("/dashboard/setup")).into_response());
    }
    Ok(auth_page(&app, "login", "", ""))
}

async fn login(State(app): State<App>, ip: ClientIp, headers: HeaderMap, Form(f): Form<LoginForm>) -> DashResult {
    let email = f.email.trim().to_lowercase();
    if email.len() > 254 {
        return Ok(auth_page(&app, "login", "Wrong email or password.", ""));
    }
    if !app.limits.login.hit(&format!("ip:{}", ip.limit_key())) || !app.limits.login.hit(&format!("email:{email}")) {
        return Ok(auth_page(&app, "login", "Too many attempts. Wait a minute.", &email));
    }
    let user = app.store.user_by_email(&email).await?;
    let hash = user.as_ref().map(|u| u.password_hash.clone()).unwrap_or_else(|| auth::DUMMY_HASH.clone());
    let valid = auth::verify_password(&f.password, &hash).await;
    let user = match (valid, user) {
        (true, Some(u)) if u.disabled_at.is_none() => u,
        _ => return Ok(auth_page(&app, "login", "Wrong email or password.", &email)),
    };
    if user.totp_enabled {
        let mut r = Redirect::to(&app.path("/dashboard/login/code")).into_response();
        r.headers_mut().append(header::SET_COOKIE, pending_cookie(&app, &user, 300));
        return Ok(r);
    }
    start_session(&app, user.user_id, &ip, &headers).await
}

fn pending_value(app: &App, user: &UserRow, exp: i64) -> String {
    let body = format!("{}.{exp}", user.user_id);
    let mac = app.sealer.mac("login", format!("{body}.{}", user.password_hash).as_bytes());
    format!("{body}.{mac}")
}

fn pending_cookie(app: &App, user: &UserRow, max_age: i64) -> HeaderValue {
    let exp = Utc::now().timestamp() + max_age;
    let value = format!(
        "{PENDING_COOKIE}={}; Path={}; Max-Age={max_age}; HttpOnly; SameSite=Strict",
        pending_value(app, user, exp),
        cookie_path(app)
    );
    HeaderValue::from_str(&value).expect("ascii")
}

async fn pending_user(app: &App, headers: &HeaderMap) -> Option<UserRow> {
    let raw = read_cookie(headers, PENDING_COOKIE)?;
    let mut parts = raw.splitn(3, '.');
    let user_id: i64 = parts.next()?.parse().ok()?;
    let exp: i64 = parts.next()?.parse().ok()?;
    if exp < Utc::now().timestamp() {
        return None;
    }
    let user = app.store.user(user_id).await.ok()?;
    let want = pending_value(app, &user, exp);
    crate::crypto::ct_eq(want.as_bytes(), raw.as_bytes()).then_some(user)
}

async fn code_page(State(app): State<App>, headers: HeaderMap) -> DashResult {
    if pending_user(&app, &headers).await.is_none() {
        return Ok(Redirect::to(&app.path("/dashboard/login")).into_response());
    }
    Ok(auth_page(&app, "code", "", ""))
}

#[derive(Deserialize)]
struct CodeForm {
    code: String,
}

async fn code(State(app): State<App>, ip: ClientIp, headers: HeaderMap, Form(f): Form<CodeForm>) -> DashResult {
    let Some(user) = pending_user(&app, &headers).await else {
        return Ok(Redirect::to(&app.path("/dashboard/login")).into_response());
    };
    match auth::check_totp(&app, &user, &f.code).await {
        Ok(()) => {
            let mut r = start_session(&app, user.user_id, &ip, &headers).await?;
            r.headers_mut().append(header::SET_COOKIE, pending_cookie(&app, &user, 0));
            Ok(r)
        }
        Err(e @ (Error::BadRequest(_) | Error::Forbidden(_))) => Ok(auth_page(&app, "code", &e.public_message(), "")),
        Err(e) => Err(e.into()),
    }
}

async fn start_session(app: &App, user_id: i64, ip: &ClientIp, headers: &HeaderMap) -> DashResult {
    let token = random_hex(32);
    let ua = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok());
    let expires = Utc::now() + Duration::hours(SESSION_IDLE_HOURS);
    app.store.create_session(&sha256_hex(token.as_bytes()), user_id, Some(&ip.key()), ua, expires).await?;
    app.store.touch_login(user_id).await?;
    app.store
        .insert_audit(
            Some(user_id),
            None,
            "user",
            "user.login",
            "user",
            Some(&user_id.to_string()),
            &serde_json::json!({}),
            Some(&ip.key()),
        )
        .await?;
    let mut r = Redirect::to(&app.path("/dashboard")).into_response();
    r.headers_mut().append(header::SET_COOKIE, session_cookie(app, &token, 7 * 24 * 3600));
    Ok(r)
}

async fn logout(State(app): State<App>, user: Option<User>) -> DashResult {
    if let Some(u) = user {
        app.store.delete_session(&u.session_hash).await?;
    }
    let mut r = Redirect::to(&app.path("/dashboard/login")).into_response();
    r.headers_mut().append(header::SET_COOKIE, session_cookie(&app, "", 0));
    Ok(r)
}
