//! A server without `TURMITE_SITE_URL`: an admin sets the public address in the dashboard.

mod common;

use common::{TestApp, TestOptions};
use reqwest::{Client, Response, header};
use serde_json::{Value, json};
use turmite::{
    Config, Error,
    config::Mode,
    payments::{self, CreateInvoice, CreatePayment},
    site::{Address, Site},
};

const LOCAL: &str = "umbrel.local:3456";
const PUBLIC: &str = "pay.shop.invalid";
const PASSWORD: &str = "a very long password";
const TOTP_SECRET: &[u8] = b"12345678901234567890";

async fn start(configure: fn(&mut Config)) -> TestApp {
    common::start(TestOptions { configure, ..Default::default() }).await
}

/// A mainnet server as an app store starts it.
async fn start_mainnet() -> TestApp {
    start(|c| {
        c.site_url = None;
        c.setup_code = Some("the-code-of-the-app-store".into());
        c.mode = Mode::Mainnet;
    })
    .await
}

struct Browser<'a> {
    t: &'a TestApp,
    client: Client,
    host: &'a str,
    origin: String,
    cookie: String,
}

impl<'a> Browser<'a> {
    fn new(t: &'a TestApp, host: &'a str, origin: &str) -> Self {
        let client = Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
        Self { t, client, host, origin: origin.into(), cookie: String::new() }
    }

    async fn get(&self, path: &str) -> Response {
        self.client.get(self.t.url(path)).header(header::HOST, self.host).header(header::COOKIE, &self.cookie).send().await.unwrap()
    }

    async fn post(&self, path: &str, form: &[(&str, &str)]) -> Response {
        self.client
            .post(self.t.url(path))
            .header(header::HOST, self.host)
            .header(header::ORIGIN, &self.origin)
            .header(header::COOKIE, &self.cookie)
            .form(form)
            .send()
            .await
            .unwrap()
    }

    fn keep_cookie(&mut self, r: &Response) -> String {
        let cookie = r.headers()[header::SET_COOKIE].to_str().unwrap().to_string();
        self.cookie = cookie.split(';').next().unwrap().to_string();
        cookie
    }
}

fn location(r: &Response) -> &str {
    r.headers().get(header::LOCATION).map(|v| v.to_str().unwrap()).unwrap_or_default()
}

fn flash(r: &Response) -> String {
    let all: Vec<&str> = r.headers().get_all(header::SET_COOKIE).iter().map(|v| v.to_str().unwrap()).collect();
    let raw = all.iter().find_map(|c| c.strip_prefix("turmite_flash=")).unwrap_or_default().split(';').next().unwrap().to_string();
    url::form_urlencoded::parse(format!("x={raw}").as_bytes()).next().map(|(_, v)| v.into_owned()).unwrap_or_default()
}

fn setup_form(code: &str) -> [(&str, &str); 4] {
    [("code", code), ("email", "root@example.com"), ("password", PASSWORD), ("password2", PASSWORD)]
}

/// The root account, signed in at the local address.
async fn root(t: &TestApp) -> Browser<'_> {
    let mut b = Browser::new(t, LOCAL, "http://umbrel.local:3456");
    let r = b.post("/dashboard/setup", &setup_form("the-code-of-the-app-store")).await;
    assert_eq!(location(&r), "/dashboard", "{}", r.status());
    let cookie = b.keep_cookie(&r);
    assert!(!cookie.contains("Secure"), "a browser drops a Secure cookie on plain HTTP: {cookie}");
    assert!(r.headers().get(header::STRICT_TRANSPORT_SECURITY).is_none(), "the header would break other apps of the device");
    b
}

async fn turn_on_two_factor(t: &TestApp) {
    let id = t.app.store.user_by_email("root@example.com").await.unwrap().unwrap().user_id;
    t.app.store.set_pending_totp(id, &t.app.sealer.seal("totp", TOTP_SECRET)).await.unwrap();
    t.app.store.enable_totp(id, 0).await.unwrap();
}

/// A code for the time step `ahead` of now. Each code works once.
fn totp(ahead: u64) -> String {
    turmite::auth::totp::code(TOTP_SECRET, chrono::Utc::now().timestamp() as u64 + ahead * 30)
}

fn invoice() -> CreateInvoice {
    CreateInvoice { price_amount: 10.into(), price_currency: "usd".into(), ..Default::default() }
}

#[tokio::test]
async fn setup_uses_the_chosen_code() {
    let t = start_mainnet().await;
    let b = Browser::new(&t, LOCAL, "http://umbrel.local:3456");
    let html = b.get("/dashboard/setup").await.text().await.unwrap();
    assert!(html.contains("TURMITE_SETUP_CODE") && !html.contains("the-code-of-the-app-store"), "{html}");
    let mut without = t.app.config.clone();
    without.setup_code = None;
    let derived = turmite::auth::setup_code(&without);
    assert_eq!(b.post("/dashboard/setup", &setup_form(&derived)).await.status(), 403, "only the chosen code works");
    assert_eq!(b.get("/dashboard/setup?code=the-code-of-the-app-store").await.status(), 200);
    root(&t).await;

    // The log names the variable and never shows its value.
    let steps = turmite::auth::setup_steps(&t.app.config, None);
    assert!(steps.contains("TURMITE_SETUP_CODE") && !steps.contains("the-code-of-the-app-store"), "{steps}");
    assert!(turmite::auth::setup_steps(&without, None).contains(&derived));
    assert_eq!(
        turmite::auth::setup_link(&t.app.config, "https://pay.example.com"),
        "https://pay.example.com/dashboard/setup?code=the-code-of-the-app-store"
    );
}

#[tokio::test]
async fn only_local_hosts_open_the_dashboard_before_an_address_is_set() {
    let t = start_mainnet().await;
    for host in [LOCAL, "umbrel", "localhost:8080", "192.168.1.20:3456", "[fd00::5]:3456", "abcdefabcdef.onion"] {
        assert_eq!(Browser::new(&t, host, "").get("/dashboard/setup").await.status(), 200, "{host}");
    }
    for host in ["evil.example.com", "203.0.113.5:8080", "umbrel.local.example.com", PUBLIC] {
        let b = Browser::new(&t, host, &format!("http://{host}"));
        let r = b.get("/dashboard/setup").await;
        assert_eq!(r.status(), 403, "{host}");
        assert!(r.text().await.unwrap().contains("local network"));
        assert_eq!(b.post("/dashboard/setup", &setup_form("the-code-of-the-app-store")).await.status(), 403, "{host}");
        assert_eq!(b.get("/healthz").await.status(), 200, "{host}");
        assert_eq!(b.get("/no-such-page").await.status(), 403, "{host}");
    }
    assert_eq!(t.app.store.user_count().await.unwrap(), 0);
}

#[tokio::test]
async fn forms_must_come_from_the_same_host_and_port() {
    let t = start_mainnet().await;
    let form = setup_form("the-code-of-the-app-store");
    for origin in ["http://umbrel.local:8123", "http://umbrel.local", "http://evil.example.com", "http://umbrel:3456", "null", ""] {
        let r = Browser::new(&t, LOCAL, origin).post("/dashboard/setup", &form).await;
        assert_eq!(r.status(), 403, "origin {origin:?}");
    }
    assert_eq!(t.app.store.user_count().await.unwrap(), 0);
    // The device can serve the same port over HTTPS.
    let r = Browser::new(&t, LOCAL, "https://umbrel.local:3456").post("/dashboard/setup", &form).await;
    assert_eq!(location(&r), "/dashboard");
}

#[tokio::test]
async fn customers_cannot_pay_before_an_address_is_set() {
    let t = start_mainnet().await;
    let (pid, key) = t.project().await;
    let r = payments::create_invoice(&t.app, pid, invoice()).await;
    assert!(matches!(r, Err(Error::Unavailable(_))), "{r:?}");
    let req = CreatePayment { price_amount: 10.into(), price_currency: "usd".into(), pay_currency: "btc".into(), ..Default::default() };
    assert!(matches!(payments::create_payment(&t.app, pid, req).await, Err(Error::Unavailable(_))));

    let b = Browser::new(&t, LOCAL, "");
    let r = b.client.get(t.url("/v1/currencies")).header(header::HOST, LOCAL).header("x-api-key", &key).send().await.unwrap();
    assert_eq!(r.status(), 503);
    assert!(r.json::<Value>().await.unwrap()["message"].as_str().unwrap().contains("no public address"));
    assert_eq!(b.get("/pay/some-token").await.status(), 503);

    // The dashboard says so. A project with its own checkout domain does not need the address.
    let admin = root(&t).await;
    let html = admin.get(&format!("/dashboard/p/{pid}")).await.text().await.unwrap();
    assert!(html.contains("no public address") && html.contains("Set the public address of this server"), "{html}");
    let r = admin.post(&format!("/dashboard/p/{pid}/invoices"), &[("amount", "10"), ("currency", "usd"), ("description", "")]).await;
    assert!(flash(&r).starts_with("error|This server has no public address"), "{}", flash(&r));
    t.app.store.set_checkout_domain(pid, Some("pay.other.invalid")).await.unwrap();
    let i = payments::create_invoice(&t.app, pid, invoice()).await.unwrap();
    let url = payments::invoice_json(&t.app, &i).await.unwrap()["invoice_url"].as_str().unwrap().to_string();
    assert!(url.starts_with("https://pay.other.invalid/i/"), "{url}");
    let shop = Browser::new(&t, "pay.other.invalid", "");
    assert_eq!(shop.get(&format!("/i/{}", i.token)).await.status(), 200);
    assert_eq!(shop.get("/dashboard").await.status(), 404);
}

#[tokio::test]
async fn an_admin_sets_the_address() {
    let t = start_mainnet().await;
    let (pid, key) = t.project().await;
    let admin = root(&t).await;
    let save = |address: &'static str, code: String| {
        let admin = &admin;
        async move { flash(&admin.post("/dashboard/admin/address", &[("address", address), ("totp", &code)]).await) }
    };

    assert!(save("https://pay.shop.invalid", String::new()).await.contains("two-factor"), "mainnet needs two-factor first");
    turn_on_two_factor(&t).await;
    assert!(save("https://pay.shop.invalid", String::new()).await.starts_with("error"));
    assert_eq!(t.app.site.url(), None);
    let answer = save("https://pay.shop.invalid", totp(0)).await;
    assert!(answer.contains("Address saved, but Turmite got no answer"), "{answer}");
    assert_eq!(t.app.site.url().as_deref(), Some("https://pay.shop.invalid"));
    let audit = t.app.store.list_audit(None, turmite::db::Page::new(20, 0)).await.unwrap();
    assert!(audit.iter().any(|a| a.action == "server.address"));

    // Another process of the same server, after its next look and after a restart.
    assert_eq!(Site::load(&t.app.config, &t.app.store).await.unwrap().url().as_deref(), Some("https://pay.shop.invalid"));

    // Links, checkout and API are at the public address only.
    let i = payments::create_invoice(&t.app, pid, invoice()).await.unwrap();
    let link = payments::invoice_json(&t.app, &i).await.unwrap()["invoice_url"].as_str().unwrap().to_string();
    assert!(link.starts_with("https://pay.shop.invalid/i/"), "{link}");
    let public = Browser::new(&t, PUBLIC, "https://pay.shop.invalid");
    let r = public.get(&format!("/i/{}", i.token)).await;
    assert_eq!(r.status(), 200);
    assert!(r.headers().get(header::STRICT_TRANSPORT_SECURITY).is_some());
    let api = |host: &'static str| t.client.get(t.url("/v1/currencies")).header(header::HOST, host).header("x-api-key", &key).send();
    assert_eq!(api(PUBLIC).await.unwrap().status(), 200);
    let r = api(LOCAL).await.unwrap();
    assert_eq!(r.status(), 403);
    assert!(r.json::<Value>().await.unwrap()["message"].as_str().unwrap().contains("https://pay.shop.invalid"));
    assert_eq!(admin.get(&format!("/i/{}", i.token)).await.status(), 403);

    // The local dashboard still works, and its notice is gone.
    let html = admin.get(&format!("/dashboard/p/{pid}")).await.text().await.unwrap();
    assert!(!html.contains("no public address"), "{html}");

    // Sign-in at the public address keeps its cookies on HTTPS. A page of the plain HTTP address cannot sign in.
    let form = [("email", "root@example.com"), ("password", PASSWORD)];
    let mut public = public;
    let r = public.post("/dashboard/login", &form).await;
    assert_eq!(location(&r), "/dashboard/login/code");
    assert!(public.keep_cookie(&r).ends_with("; Secure"));
    let r = public.post("/dashboard/login/code", &[("code", &totp(1))]).await;
    assert_eq!(location(&r), "/dashboard");
    let cookies: Vec<_> = r.headers().get_all(header::SET_COOKIE).iter().collect();
    assert!(cookies.len() == 2 && cookies.iter().all(|c| c.to_str().unwrap().ends_with("; Secure")), "{cookies:?}");
    let plain = Browser::new(&t, PUBLIC, "http://pay.shop.invalid");
    assert_eq!(plain.post("/dashboard/login", &form).await.status(), 403);
    assert_eq!(Browser::new(&t, "evil.example.com", "http://evil.example.com").post("/dashboard/login", &form).await.status(), 403);
}

#[tokio::test]
async fn the_address_and_checkout_domains_differ() {
    let t = start(|c| c.site_url = None).await;
    let (pid, _) = t.project().await;
    let mut admin = Browser::new(&t, LOCAL, "http://umbrel.local:3456");
    let r = admin.post("/dashboard/setup", &setup_form(&turmite::auth::setup_code(&t.app.config))).await;
    admin.keep_cookie(&r);
    let domain = format!("/dashboard/p/{pid}/settings/domain");
    let r = admin.post(&domain, &[("domain", "pay.other.invalid"), ("totp", "")]).await;
    assert!(flash(&r).starts_with("ok"), "{}", flash(&r));
    let r = admin.post("/dashboard/admin/address", &[("address", "pay.other.invalid")]).await;
    assert!(flash(&r).contains("checkout domain"), "{}", flash(&r));
    let r = admin.post("/dashboard/admin/address", &[("address", "pay.shop.invalid")]).await;
    assert!(flash(&r).contains("Address saved"), "{}", flash(&r));
    let r = admin.post(&domain, &[("domain", PUBLIC), ("totp", "")]).await;
    assert!(flash(&r).starts_with("error"), "{}", flash(&r));
}

#[tokio::test]
async fn a_testnet_server_works_at_localhost_without_an_address() {
    let t = start(|c| c.site_url = None).await;
    let (_, key) = t.project().await;
    let (status, i) = t.post("/v1/invoice", &key, &json!({ "price_amount": 5, "price_currency": "usd" })).await;
    assert_eq!(status, 201, "{i}");
    let url = i["invoice_url"].as_str().unwrap();
    let path = url.strip_prefix("http://localhost:8080").expect(url);
    assert_eq!(t.client.get(t.url(path)).send().await.unwrap().status(), 200);
    assert!(Address::parse(false, "http://umbrel.local:3456").is_ok());
}

#[tokio::test]
async fn the_variable_wins_over_the_dashboard() {
    let t = start(|_| {}).await;
    let b = {
        let mut b = Browser::new(&t, "", &t.base);
        b.host = t.base.strip_prefix("http://").unwrap();
        let r = b.post("/dashboard/setup", &setup_form(&turmite::auth::setup_code(&t.app.config))).await;
        b.keep_cookie(&r);
        b
    };
    let html = b.get("/dashboard/admin/address").await.text().await.unwrap();
    assert!(html.contains("TURMITE_SITE_URL") && !html.contains("name=\"address\""), "{html}");
    let r = b.post("/dashboard/admin/address", &[("address", "https://pay.shop.invalid")]).await;
    assert!(flash(&r).contains("TURMITE_SITE_URL"), "{}", flash(&r));
    assert_eq!(t.app.site.url().as_deref(), Some(t.base.as_str()));
}
