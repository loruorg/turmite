//! First run, client addresses behind proxies, error pages, hostile text, header names.

mod common;

use common::TestApp;
use reqwest::{Client, Response, header};
use serde_json::json;

fn browser() -> Client {
    Client::builder().cookie_store(true).redirect(reqwest::redirect::Policy::none()).build().unwrap()
}

async fn post(t: &TestApp, c: &Client, path: &str, form: &[(&str, &str)]) -> Response {
    c.post(t.url(path)).header(header::ORIGIN, &t.base).form(form).send().await.unwrap()
}

fn location(r: &Response) -> String {
    r.headers().get(header::LOCATION).map(|v| v.to_str().unwrap().to_string()).unwrap_or_default()
}

fn setup_form(code: &str) -> [(&str, &str); 4] {
    [("code", code), ("email", "root@example.com"), ("password", "a very long password"), ("password2", "a very long password")]
}

async fn root(t: &TestApp) -> Client {
    let c = browser();
    let code = turmite::auth::setup_code(&t.app.config);
    assert_eq!(location(&post(t, &c, "/dashboard/setup", &setup_form(&code)).await), "/dashboard");
    c
}

#[tokio::test]
async fn setup_needs_the_code() {
    let t = common::start(Default::default()).await;
    let c = browser();
    // Without the code there is no form, only the way to get the link.
    let html = c.get(t.url("/dashboard/setup")).send().await.unwrap().text().await.unwrap();
    assert!(html.contains("turmite setup-link") && !html.contains("name=\"password\""), "{html}");
    let code = turmite::auth::setup_code(&t.app.config);
    assert!(!html.contains(&code));
    for wrong in ["", "wrong", &code[..31]] {
        let r = post(&t, &c, "/dashboard/setup", &setup_form(wrong)).await;
        assert!(r.status() != 303, "code {wrong:?}");
        assert!(!r.text().await.unwrap().contains(&code));
    }
    assert_eq!(t.app.store.user_count().await.unwrap(), 0);

    // The link opens the form, and a mistake in the form keeps the code.
    let link = turmite::auth::setup_link(&t.app.config, &t.base);
    assert_eq!(link, format!("{}/dashboard/setup?code={code}", t.base));
    let html = c.get(&link).send().await.unwrap().text().await.unwrap();
    assert!(html.contains("name=\"password\"") && html.contains(&code));
    let r = post(&t, &c, "/dashboard/setup", &[("code", &code), ("email", "a@b.c"), ("password", "short"), ("password2", "short")]).await;
    assert!(r.text().await.unwrap().contains(&code));

    assert_eq!(location(&post(&t, &c, "/dashboard/setup", &setup_form(&code)).await), "/dashboard");
    // Now the code opens nothing.
    assert_eq!(location(&browser().get(&link).send().await.unwrap()), "/dashboard/login");
    assert_eq!(location(&post(&t, &browser(), "/dashboard/setup", &setup_form(&code)).await), "/dashboard/login");
    assert_eq!(t.app.store.user_count().await.unwrap(), 1);
}

#[tokio::test]
async fn wrong_setup_codes_are_limited_per_address() {
    let t = common::start(Default::default()).await;
    let code = turmite::auth::setup_code(&t.app.config);
    let get =
        |ip: &'static str, code: String| t.client.get(t.url(&format!("/dashboard/setup?code={code}"))).header("x-forwarded-for", ip).send();
    for _ in 0..10 {
        assert_eq!(get("203.0.113.5", "bad".into()).await.unwrap().status(), 403);
    }
    assert_eq!(get("203.0.113.5", code.clone()).await.unwrap().status(), 429);
    // The operator at another address is not locked out.
    assert_eq!(get("203.0.113.6", code).await.unwrap().status(), 200);
}

#[tokio::test]
async fn parallel_wrong_two_factor_codes_do_not_pass_the_lock() {
    let t = common::start(Default::default()).await;
    let uid = t.app.store.create_user("a@example.com", "x", "root").await.unwrap();
    let secret = b"12345678901234567890";
    t.app.store.set_pending_totp(uid, &t.app.sealer.seal("totp", secret)).await.unwrap();
    t.app.store.enable_totp(uid, 0).await.unwrap();
    let user = t.app.store.user(uid).await.unwrap();
    let now = chrono::Utc::now().timestamp() as u64;
    let good: Vec<String> = (-2i64..3).map(|i| turmite::auth::totp::code(secret, (now as i64 + i * 30) as u64)).collect();
    let mut tries = tokio::task::JoinSet::new();
    for code in (0..60).map(|i| format!("{:06}", i * 13)).filter(|c| !good.contains(c)) {
        let (app, user) = (t.app.clone(), user.clone());
        tries.spawn(async move { turmite::auth::check_totp(&app, &user, &code).await.unwrap_err().to_string() });
    }
    let answers = tries.join_all().await;
    assert_eq!(answers.iter().filter(|a| a.contains("wrong or was already used")).count(), 5, "{answers:?}");
    let right = turmite::auth::totp::code(secret, now);
    assert!(turmite::auth::check_totp(&t.app, &user, &right).await.unwrap_err().to_string().contains("Too many"));
    // An empty field is no guess.
    t.app.limits.totp.reset(&format!("totp:{uid}"));
    for _ in 0..20 {
        assert!(turmite::auth::check_totp(&t.app, &user, "").await.unwrap_err().to_string().contains("6-digit"));
    }
    turmite::auth::check_totp(&t.app, &user, &right).await.unwrap();
}

#[tokio::test]
async fn client_address_behind_proxies() {
    use turmite::http::middleware::{ClientIp, client_ip};
    let t = common::start(Default::default()).await;
    let cloudflare = |peer: &str, xff: &[&str], visitor: Option<&str>| {
        let mut h = axum::http::HeaderMap::new();
        if let Some(v) = visitor {
            h.append("cf-connecting-ip", v.parse().unwrap());
        }
        for v in xff {
            h.append("x-forwarded-for", v.parse().unwrap());
        }
        client_ip(&t.app, Some(peer.parse().unwrap()), &h).to_string()
    };
    let ip = |peer: &str, xff: &[&str]| cloudflare(peer, xff, None);
    // Direct visitor: the header is a lie.
    assert_eq!(ip("198.51.100.7", &["1.1.1.1"]), "198.51.100.7");
    // Caddy or Traefik on the Docker network.
    assert_eq!(ip("172.18.0.3", &["198.51.100.7"]), "198.51.100.7");
    assert_eq!(ip("::ffff:172.18.0.3", &["198.51.100.7"]), "198.51.100.7");
    assert_eq!(ip("172.18.0.3", &["1.1.1.1, 198.51.100.7"]), "198.51.100.7", "the visitor sent the first entry");
    assert_eq!(ip("172.18.0.3", &["1.1.1.1", "198.51.100.7, 10.0.0.2"]), "198.51.100.7", "two headers, two proxies");
    assert_eq!(ip("172.18.0.3", &["198.51.100.7:5123"]), "198.51.100.7");
    assert_eq!(ip("172.18.0.3", &["[2001:db8::1]:443"]), "2001:db8::1");
    // Nothing before an entry that is no address counts.
    assert_eq!(ip("172.18.0.3", &["1.1.1.1, unknown"]), "172.18.0.3");
    // Visitors of the private network stay apart.
    assert_eq!(ip("172.18.0.3", &["192.168.1.20"]), "192.168.1.20");
    assert_eq!(ip("172.18.0.3", &[]), "172.18.0.3");

    // Cloudflare, then a proxy that replaces the header. The last address is of Cloudflare (here 10.9.0.1, trusted).
    let visitor = Some("203.0.113.50");
    assert_eq!(cloudflare("172.18.0.3", &["10.9.0.1"], visitor), "203.0.113.50");
    assert_eq!(cloudflare("172.18.0.3", &["2001:db8::9, 10.9.0.1"], visitor), "2001:db8::9", "a proxy that keeps the header");
    // A visitor who is not behind Cloudflare can send the header too.
    assert_eq!(cloudflare("172.18.0.3", &["198.51.100.7"], visitor), "198.51.100.7");
    assert_eq!(cloudflare("198.51.100.7", &[], visitor), "198.51.100.7");
    assert_eq!(cloudflare("172.18.0.3", &["1.1.1.1, unknown"], visitor), "172.18.0.3");

    let key = |s: &str| ClientIp(s.parse().unwrap()).limit_key();
    assert_eq!(key("2a01:4f8:1:2:3::4"), key("2a01:4f8:1:2:ffff::1"));
    assert_ne!(key("2a01:4f8:1:2::1"), key("2a01:4f8:1:3::1"));
}

#[tokio::test]
async fn errors_are_pages_with_a_way_out() {
    let t = common::start(Default::default()).await;
    let c = root(&t).await;
    for (path, status) in [
        ("/dashboard/nothing-here", 404),
        ("/dashboard/p/abc", 404),
        ("/dashboard/p/1/payments/abc", 400),
        ("/dashboard/p/1/payments?page=x", 400),
        ("/dashboard/admin/nodes/1/delete", 405),
        ("/nothing-here", 404),
    ] {
        let r = c.get(t.url(path)).send().await.unwrap();
        assert_eq!(r.status(), status, "{path}");
        assert!(r.headers().contains_key("content-security-policy") && r.headers()["x-frame-options"] == "DENY", "{path}");
        let html = r.text().await.unwrap();
        assert!(html.starts_with("<!doctype html>") && html.contains("/dashboard\""), "{path}: {html}");
    }
    let r = post(&t, &c, "/dashboard/projects/new", &[("wrong", "field")]).await;
    assert_eq!(r.status(), 422);
    assert!(r.text().await.unwrap().starts_with("<!doctype html>"));
    let r = c.post(t.url("/dashboard/projects/new")).form(&[("name", "x")]).send().await.unwrap();
    assert_eq!(r.status(), 403);
    assert!(r.headers().contains_key("content-security-policy"));
    assert!(r.text().await.unwrap().contains(&format!("{}/dashboard", t.base)), "the page names the right address");
    // Customers get a customer page, the API keeps its JSON.
    let r = c.get(t.url("/pay/none/more")).send().await.unwrap();
    assert!(r.text().await.unwrap().contains("payment link"));
    assert_eq!(t.get("/v1/none", "").await.1["code"], "NOT_FOUND");
}

#[tokio::test]
async fn a_busy_or_broken_server_does_not_stop_the_status_frame() {
    let t = common::start(Default::default()).await;
    let (_, key) = t.project().await;
    let body = json!({ "price_amount": 100, "price_currency": "usd", "pay_currency": "btc" });
    let id = common::pid(&t.post("/v1/payment", &key, &body).await.1);
    let token = t.app.store.payment_any(id).await.unwrap().unwrap().token;
    let frame = format!("/pay/{token}/status?seen=waiting");
    for _ in 0..300 {
        t.app.limits.checkout.hit("203.0.113.9");
    }
    let get = |path: String| t.client.get(t.url(&path)).header("x-forwarded-for", "203.0.113.9").send();
    let r = get(frame.clone()).await.unwrap();
    assert_eq!(r.status(), 429);
    assert_eq!(r.headers()["x-frame-options"], "SAMEORIGIN");
    let html = r.text().await.unwrap();
    assert!(html.contains(&format!("url={frame}")), "{html}");
    let r = get(format!("/pay/{token}")).await.unwrap();
    assert_eq!((r.status().as_u16(), r.headers()["retry-after"].to_str().unwrap()), (429, "60"));
    assert!(r.text().await.unwrap().contains("Try again in a minute"));

    t.app.store.pool.close().await;
    let r = t.client.get(t.url(&frame)).send().await.unwrap();
    assert_eq!(r.status(), 500);
    assert!(r.text().await.unwrap().contains("http-equiv=\"refresh\""));
}

#[tokio::test]
async fn an_invoice_is_paid_once() {
    let t = common::start(Default::default()).await;
    let (pid, key) = t.project().await;
    let (_, inv) = t.post("/v1/invoice", &key, &json!({ "price_amount": 100, "price_currency": "usd" })).await;
    let path = url::Url::parse(inv["invoice_url"].as_str().unwrap()).unwrap().path().to_string();
    let choose = |coin: &'static str| t.client.post(t.url(&path)).form(&[("currency", coin)]).send();
    let first = location(&choose("btc").await.unwrap());
    // Another coin is fine while nothing arrived.
    let second = location(&choose("eth").await.unwrap());
    assert_ne!(first, second);
    let filter = turmite::db::PaymentFilter::default();
    let (rows, _) = t.app.store.list_payments(pid, &filter, turmite::db::Page::new(10, 0)).await.unwrap();
    let btc = rows.iter().find(|p| first.ends_with(&p.token)).unwrap();
    // A part of the money arrives on the first payment, then the rest.
    for amount in [btc.pay_amount / rust_decimal::Decimal::TWO, btc.pay_amount / rust_decimal::Decimal::TWO] {
        t.deposit(btc.payment_id, &amount.to_string(), 100).await;
        assert_eq!(location(&t.client.get(t.url(&path)).send().await.unwrap()), first);
        assert_eq!(location(&choose("eth").await.unwrap()), first);
        let page = t.client.get(t.url(&first)).send().await.unwrap().text().await.unwrap();
        assert!(!page.contains("Choose another coin"));
    }
    let (_, total) = t.app.store.list_payments(pid, &filter, turmite::db::Page::new(10, 0)).await.unwrap();
    assert_eq!(total, 2);
}

#[tokio::test]
async fn hostile_text_stays_text() {
    let t = common::start(Default::default()).await;
    let c = root(&t).await;
    let (pid, key) = t.project().await;
    let evil = "\"'><script>alert(1)</script><img src=x onerror=alert(1)>{{7*7}}";
    t.app.store.rename_project(pid, evil).await.unwrap();
    let update = turmite::db::BrandingUpdate { message: Some(evil.into()), support_email: Some(evil.into()), ..Default::default() };
    t.app.store.save_branding(pid, &update).await.unwrap();
    let body = json!({ "price_amount": 9, "price_currency": "usd", "order_id": evil, "order_description": evil,
        "success_url": "https://shop.example/?a=\"><script>", "cancel_url": "https://shop.example/?a='><script>" });
    let (status, inv) = t.post("/v1/invoice", &key, &body).await;
    assert_eq!(status, 201, "{inv}");
    let invoice = url::Url::parse(inv["invoice_url"].as_str().unwrap()).unwrap().path().to_string();
    let mut body = body;
    body["pay_currency"] = "btc".into();
    let id = common::pid(&t.post("/v1/payment", &key, &body).await.1);
    let token = t.app.store.payment_any(id).await.unwrap().unwrap().token;
    post(&t, &c, &format!("/dashboard/p/{pid}/keys"), &[("label", evil)]).await;
    t.deposit(id, "1", 100).await;
    let p = format!("/dashboard/p/{pid}");
    for path in [
        invoice,
        format!("/pay/{token}"),
        format!("/pay/{token}/status?seen={}", url::form_urlencoded::byte_serialize(evil.as_bytes()).collect::<String>()),
        format!("/x/{token}?q=%22%3E%3Cscript%3Ealert(1)%3C/script%3E"),
        p.clone(),
        format!("{p}/payments"),
        format!("{p}/payments?order=%22%3E%3Cscript%3Ealert(1)%3C/script%3E&status=%22%3E%3Cscript%3E"),
        format!("{p}/payments/{id}"),
        format!("{p}/invoices"),
        format!("{p}/keys"),
        format!("{p}/webhooks"),
        format!("{p}/settings"),
        format!("{p}/settings/checkout"),
        "/dashboard/admin/audit".into(),
        "/dashboard/admin/hot-wallets".into(),
    ] {
        let html = c.get(t.url(&path)).send().await.unwrap().text().await.unwrap();
        assert!(!html.contains("<script>") && !html.contains("<img src=x"), "{path}");
    }
    for bad in ["javascript:alert(1)", "data:text/html,x", "https://user:pass@shop.example/", "//shop.example"] {
        let (status, _) = t.post("/v1/invoice", &key, &json!({ "price_amount": 9, "price_currency": "usd", "success_url": bad })).await;
        assert_eq!(status, 400, "{bad}");
    }
}

#[tokio::test]
async fn the_signature_header_cannot_break_deliveries() {
    let t = common::start(Default::default()).await;
    let c = root(&t).await;
    let pid = t.app.store.list_projects().await.unwrap()[0].project_id;
    let path = format!("/dashboard/p/{pid}/settings");
    for (name, ok) in [("host", false), ("Content-Length", false), ("x-turmite-event", false), ("a b", false), ("x-shop-sig", true)] {
        let form = [("name", "Shop"), ("signature_header", name), ("payment_expiry", "60"), ("invoice_expiry", "60")];
        post(&t, &c, &path, &form).await;
        let saved = t.app.store.project(pid).await.unwrap().signature_header == name.to_lowercase();
        assert_eq!(saved, ok, "{name}");
    }
}

#[tokio::test]
async fn static_files_get_new_urls_with_a_new_version() {
    let t = common::start(Default::default()).await;
    let html = t.client.get(t.url("/dashboard/setup")).send().await.unwrap().text().await.unwrap();
    let href = html.split("href=\"").find(|s| s.contains("dashboard.css")).unwrap().split('"').next().unwrap().to_string();
    assert!(href.ends_with(turmite::http::assets::version()), "{href}");
    let r = t.client.get(t.url(&href)).send().await.unwrap();
    assert_eq!(r.headers()["cache-control"], "public, max-age=31536000, immutable");
    let r = t.client.get(t.url("/assets/dashboard.css?v=old")).send().await.unwrap();
    assert_eq!((r.status().as_u16(), r.headers()["cache-control"].to_str().unwrap()), (200, "public, max-age=3600"));
}
