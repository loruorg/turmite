//! A checkout domain whose theme does not show "Payments by Turmite" names Turmite nowhere.

mod common;

use std::io::Cursor;

use common::TestApp;
use reqwest::Method;
use serde_json::{Value, json};
use turmite::theme::Theme;

const DOMAIN: &str = "pay.acme.example";

/// Status, headers as text and body of a request to the checkout domain.
async fn send(t: &TestApp, method: Method, path: &str, key: &str, body: Option<&Value>) -> (u16, String, Vec<u8>) {
    let mut r = t.client.request(method, t.url(path)).header("host", DOMAIN).header("x-forwarded-proto", "https");
    if !key.is_empty() {
        r = r.header("x-api-key", key);
    }
    if let Some(b) = body {
        r = r.json(b);
    }
    let r = r.send().await.unwrap();
    let headers = r.headers().iter().map(|(k, v)| format!("{k}: {}\n", v.to_str().unwrap_or(""))).collect();
    (r.status().as_u16(), headers, r.bytes().await.unwrap().to_vec())
}

fn names_turmite(headers: &str, body: &[u8]) -> bool {
    format!("{headers}{}", String::from_utf8_lossy(body)).to_lowercase().contains("turmite")
}

fn png() -> Vec<u8> {
    let mut out = Vec::new();
    let img = image::RgbaImage::from_pixel(32, 32, image::Rgba([10, 90, 200, 255]));
    image::DynamicImage::ImageRgba8(img).write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
    out
}

/// A shop with its own domain. Returns its ID and API key.
async fn shop(t: &TestApp, credit: bool) -> (i64, String) {
    let (pid, key) = t.project().await;
    t.app.store.rename_project(pid, "Acme").await.unwrap();
    t.app.store.set_checkout_domain(pid, Some(DOMAIN)).await.unwrap();
    t.app.store.save_theme(pid, &Theme { credit, ..Default::default() }).await.unwrap();
    (pid, key)
}

fn path_of(url: &Value) -> String {
    url::Url::parse(url.as_str().unwrap()).unwrap().path().to_string()
}

fn rpc(method: &str, params: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })
}

#[tokio::test]
async fn no_public_answer_names_turmite() {
    let t = common::start(Default::default()).await;
    let (pid, key) = shop(&t, false).await;
    let order = json!({ "price_amount": 5, "price_currency": "usd", "pay_currency": "btc" });
    let (_, payment) = t.post("/v1/payment", &key, &order).await;
    let (_, invoice) = t.post("/v1/invoice", &key, &json!({ "price_amount": 5, "price_currency": "usd" })).await;
    let pay = path_of(&payment["payment_url"]);
    let frame = format!("{pay}/status");

    let get = |path: &str, key: &str, status: u16| (Method::GET, path.to_string(), key.to_string(), None, status);
    let post = |path: &str, key: &str, body: Value, status: u16| (Method::POST, path.to_string(), key.to_string(), Some(body), status);
    let requests = vec![
        get(&pay, "", 200),
        get(&frame, "", 200),
        get(&path_of(&invoice["invoice_url"]), "", 200),
        // Pages that do not exist, and the ones of the dashboard.
        get("/", "", 404),
        get("/pay/unknown", "", 404),
        get("/pay/unknown/status", "", 404),
        get("/x/unknown", "", 404),
        get("/dashboard", "", 404),
        get("/dashboard/login", "", 404),
        post("/dashboard/login", "", json!({}), 404),
        get("/robots.txt", "", 404),
        get("/favicon.ico", "", 404),
        // Files.
        get("/assets/checkout.css", "", 200),
        get("/assets/transitions.css", "", 200),
        get("/assets/fonts/inter-core.woff2", "", 200),
        get("/assets/dashboard.css", "", 404),
        get("/assets/dashboard.js", "", 404),
        get("/assets/favicon.svg", "", 404),
        get("/favicon.svg", "", 404),
        get("/healthz", "", 200),
        // The API: errors with and without a key.
        get("/v1/status", "", 200),
        get("/v1/currencies", "", 200),
        get("/v1/nothing", "", 404),
        get("/v1/invoice", "", 405),
        get("/v1/payment/1", "", 401),
        get("/v1/payment/1", "tm_wrong", 401),
        get("/v1/payment/1", &key, 404),
        get("/v1/payout", &key, 401),
        post("/v1/invoice", "", json!({}), 401),
        post("/v1/invoice", &key, json!({}), 400),
        post("/v1/payment", &key, json!({ "price_amount": 5, "price_currency": "usd", "pay_currency": "nope" }), 400),
        post("/v1/demo/deposit", &key, json!({ "payment_id": "1" }), 404),
        post("/v1/auth", "", json!({ "email": "a@example.com", "password": "x" }), 401),
        // The MCP endpoint.
        post("/v1/mcp", "", rpc("initialize", json!({ "protocolVersion": "2025-11-25" })), 200),
        post("/v1/mcp", "", rpc("tools/list", json!({})), 200),
        post("/v1/mcp", "", rpc("nothing", json!({})), 200),
        post("/v1/mcp", "", rpc("tools/call", json!({ "name": "nothing" })), 200),
        post("/v1/mcp", "", rpc("tools/call", json!({ "name": "get_balance" })), 200),
        post("/v1/mcp", "tm_wrong", rpc("tools/call", json!({ "name": "get_balance" })), 200),
        post("/v1/mcp", "tm_wrong", rpc("tools/list", json!({})), 401),
        post("/v1/mcp", &key, rpc("tools/call", json!({ "name": "list_coins" })), 200),
    ];
    for (method, path, key, body, want) in requests {
        let (status, headers, answer) = send(&t, method.clone(), &path, &key, body.as_ref()).await;
        let text = String::from_utf8_lossy(&answer);
        assert_eq!(status, want, "{method} {path}: {text}");
        assert!(!names_turmite(&headers, &answer), "{method} {path} {body:?}: {headers}{text}");
    }

    // The answers still say what to do.
    let (_, _, body) = send(&t, Method::POST, "/v1/invoice", "", Some(&json!({}))).await;
    let error: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!((&error["code"], &error["message"]), (&json!("AUTH_REQUIRED"), &json!("Send your API key in the x-api-key header.")));
    let (_, _, body) = send(&t, Method::POST, "/v1/mcp", "", Some(&rpc("initialize", json!({})))).await;
    let answer: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(answer["result"]["serverInfo"]["name"], "Acme");
    assert!(answer["result"]["instructions"].as_str().unwrap().contains("payments of Acme"));

    // One cell in the middle of the grid, not the mark.
    let (_, _, html) = send(&t, Method::GET, &frame, "", None).await;
    assert_eq!(String::from_utf8_lossy(&html).matches("<i class=\"t\"").count(), 1);

    // With a logo, the icon is the logo.
    let (logo, hash) = turmite::branding::process_logo(&png()).unwrap();
    t.app.store.set_logo(pid, Some((&logo, &hash)), None).await.unwrap();
    for path in ["/favicon.svg", "/assets/favicon.svg"] {
        let (status, headers, body) = send(&t, Method::GET, path, "", None).await;
        assert_eq!((status, body == logo), (200, true), "{path}");
        assert!(headers.contains("content-type: image/png"), "{headers}");
    }
}

#[tokio::test]
async fn other_hosts_and_themes_keep_the_name() {
    let t = common::start(Default::default()).await;
    let (pid, key) = shop(&t, true).await;
    let order = json!({ "price_amount": 5, "price_currency": "usd", "pay_currency": "btc" });
    let (_, payment) = t.post("/v1/payment", &key, &order).await;
    let frame = format!("{}/status", path_of(&payment["payment_url"]));
    let (_, _, html) = send(&t, Method::GET, &frame, "", None).await;
    assert_eq!(String::from_utf8_lossy(&html).matches("<i class=\"t\"").count(), 5);
    let (status, _, icon) = send(&t, Method::GET, "/favicon.svg", "", None).await;
    assert!(status == 200 && icon.starts_with(b"<svg"));
    let (_, _, body) = send(&t, Method::POST, "/v1/invoice", "", Some(&json!({}))).await;
    assert!(String::from_utf8_lossy(&body).contains("turmite project api-key"));
    // No checkout domain has the files of the dashboard.
    assert_eq!(send(&t, Method::GET, "/assets/dashboard.js", "", None).await.0, 404);

    // The address of the server answers for the server, also when the shop has its own brand.
    t.app.store.save_theme(pid, &Theme { credit: false, ..Default::default() }).await.unwrap();
    let at = |path: &'static str| {
        let t = &t;
        async move { t.client.get(t.url(path)).send().await.unwrap() }
    };
    assert_eq!(at("/assets/dashboard.js").await.status(), 200);
    assert!(at("/favicon.svg").await.text().await.unwrap().starts_with("<svg"));
    assert!(at("/v1/nothing").await.text().await.unwrap().contains("https://turmite.com/docs/merchant-api.md"));
    assert!(at("/pay/unknown").await.text().await.unwrap().contains("Payments by Turmite"));
}
