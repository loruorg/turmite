//! Who can do what: every dashboard route against every role, and one project against the data of
//! another.

mod common;

use common::TestApp;
use serde_json::json;

/// The lowest account that a route accepts.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Min {
    /// Any signed-in user.
    User,
    ReadOnly,
    Developer,
    ProjectAdmin,
    Admin,
    Root,
}
use Min::*;

/// (method, path, lowest role, form). `{...}` parts are filled in by `fill`.
const ROUTES: &[(&str, &str, Min, &str)] = &[
    ("GET", "/account", User, ""),
    ("POST", "/account/password", User, "current=x&password=y&password2=z"),
    ("POST", "/account/2fa/start", User, ""),
    ("POST", "/account/2fa/confirm", User, "code=000000"),
    ("POST", "/account/2fa/disable", User, "code=000000"),
    ("GET", "/p/{pid}", ReadOnly, ""),
    ("GET", "/p/{pid}/payments", ReadOnly, ""),
    ("GET", "/p/{pid}/payments/{payment}", ReadOnly, ""),
    ("POST", "/p/{pid}/payments/{payment}/simulate", Developer, "amount=1&confirmations=0"),
    ("POST", "/p/{pid}/payments/{payment}/refunded", ProjectAdmin, "totp="),
    ("POST", "/p/{pid}/payments/{payment}/mark-paid", ProjectAdmin, "totp="),
    ("GET", "/p/{pid}/invoices", ReadOnly, ""),
    ("POST", "/p/{pid}/invoices", Developer, "amount=5&currency=usd&description=x"),
    ("GET", "/p/{pid}/wallets", ReadOnly, ""),
    ("POST", "/p/{pid}/wallets/{nid}", ProjectAdmin, "address=x"),
    ("POST", "/p/{pid}/wallets/{nid}/bitcoin", ProjectAdmin, "xpub=x"),
    ("POST", "/p/{pid}/wallets/{nid}/monero", ProjectAdmin, "address=x&view_key=y"),
    ("POST", "/p/{pid}/wallets/{nid}/toggle", ProjectAdmin, "enabled=1"),
    ("POST", "/p/{pid}/wallets/evm", ProjectAdmin, "address=x"),
    ("POST", "/p/{pid}/wallets/evm/{nid}/deploy", ProjectAdmin, "totp="),
    ("GET", "/p/{pid}/keys", ReadOnly, ""),
    ("POST", "/p/{pid}/keys", ProjectAdmin, "label=x"),
    ("POST", "/p/{pid}/keys/{key}/revoke", Developer, ""),
    ("GET", "/p/{pid}/webhooks", ReadOnly, ""),
    ("POST", "/p/{pid}/webhooks", Developer, "url=http://127.0.0.1:9/hook"),
    ("POST", "/p/{pid}/webhooks/{hook}/test", Developer, ""),
    ("POST", "/p/{pid}/webhooks/deliveries/{delivery}/retry", Developer, ""),
    ("POST", "/p/{pid}/webhooks/{hook}/delete", Developer, ""),
    ("GET", "/p/{pid}/payouts", ReadOnly, ""),
    ("GET", "/p/{pid}/payouts/new", ReadOnly, ""),
    ("POST", "/p/{pid}/payouts", ProjectAdmin, "currency=eth&address=x&amount=1"),
    ("GET", "/p/{pid}/payouts/address-book", ReadOnly, ""),
    ("POST", "/p/{pid}/payouts/address-book", ProjectAdmin, "network={nid}&label=x&address=y"),
    ("POST", "/p/{pid}/payouts/address-book/{id}/delete", ProjectAdmin, "totp="),
    ("GET", "/p/{pid}/payouts/limits", ReadOnly, ""),
    ("POST", "/p/{pid}/payouts/limits", ProjectAdmin, "min_usd=0&auto_approve_usd=0&hourly_usd=0&daily_usd=0"),
    ("GET", "/p/{pid}/payouts/{id}", ReadOnly, ""),
    ("POST", "/p/{pid}/payouts/{id}/approve", ProjectAdmin, "totp="),
    ("POST", "/p/{pid}/payouts/{id}/confirm", ProjectAdmin, "code=1"),
    ("POST", "/p/{pid}/payouts/{id}/reject", ProjectAdmin, "totp="),
    ("POST", "/p/{pid}/payouts/{id}/cancel", ProjectAdmin, "totp="),
    ("POST", "/p/{pid}/payouts/{id}/resolve", ProjectAdmin, "outcome=sent"),
    ("GET", "/p/{pid}/settings", ReadOnly, ""),
    ("POST", "/p/{pid}/settings", ProjectAdmin, "name=Shop&signature_header=x-turmite-sig&payment_expiry=60&invoice_expiry=60"),
    ("POST", "/p/{pid}/settings/ipn-secret", Developer, "totp="),
    ("POST", "/p/{pid}/settings/ipn-secret/rotate", ProjectAdmin, "totp="),
    ("GET", "/p/{pid}/settings/checkout", ReadOnly, ""),
    ("POST", "/p/{pid}/settings/checkout", ProjectAdmin, "message=x"),
    ("GET", "/p/{pid}/settings/theme", ReadOnly, ""),
    ("POST", "/p/{pid}/settings/theme", ProjectAdmin, "mode=auto"),
    ("POST", "/p/{pid}/settings/theme/json", ProjectAdmin, "json={}"),
    ("POST", "/p/{pid}/settings/theme/css", ProjectAdmin, "css=&totp="),
    ("MULTIPART", "/p/{pid}/settings/theme/logo", ProjectAdmin, ""),
    ("GET", "/p/{pid}/settings/preview", ReadOnly, ""),
    ("GET", "/p/{pid}/settings/preview/status", ReadOnly, ""),
    ("GET", "/p/{pid}/settings/preview/theme.css", ReadOnly, ""),
    ("GET", "/p/{pid}/settings/exchange", ReadOnly, ""),
    ("POST", "/p/{pid}/settings/exchange", ProjectAdmin, "markup=0&min_kyc=C"),
    ("POST", "/p/{pid}/settings/exchange/remove-key", ProjectAdmin, "totp="),
    ("GET", "/p/{pid}/settings/domain", ReadOnly, ""),
    ("POST", "/p/{pid}/settings/domain", Admin, "domain="),
    ("GET", "/p/{pid}/team", ReadOnly, ""),
    ("POST", "/p/{pid}/team", ProjectAdmin, "email=nobody@example.com&role=developer"),
    ("POST", "/p/{pid}/team/{uid}/remove", ProjectAdmin, ""),
    ("GET", "/projects/new", Admin, ""),
    ("POST", "/projects/new", Admin, "name=New"),
    ("GET", "/admin/hot-wallets", Admin, ""),
    ("POST", "/admin/hot-wallets/generate", Admin, "family=none&label=x"),
    ("POST", "/admin/hot-wallets/import", Admin, "family=none&label=x&secret=y"),
    ("POST", "/admin/hot-wallets/assign", Admin, "project={pid}&family=evm&wallet="),
    ("GET", "/admin/users", Admin, ""),
    ("POST", "/admin/users", Admin, "email=x&password=y&role=member"),
    ("POST", "/admin/users/{uid}/role", Root, "role=member"),
    ("POST", "/admin/users/{uid}/disable", Admin, "disabled=0"),
    ("POST", "/admin/users/{uid}/reset-2fa", Root, "totp="),
    ("GET", "/admin/address", Admin, ""),
    ("POST", "/admin/address", Admin, "address=x"),
    ("GET", "/admin/networks", Admin, ""),
    ("POST", "/admin/networks/{nid}", Admin, "confirmations=3&enabled=1"),
    ("POST", "/admin/networks/{nid}/nodes", Admin, "url=http://127.0.0.1:9"),
    ("POST", "/admin/networks/{nid}/tokens", Admin, "x=1"),
    ("POST", "/admin/networks/{nid}/tokens/add", Admin, "symbol=USDC&ticker=x&decimals=6&contract=y"),
    ("POST", "/admin/nodes/{id}/delete", Admin, "totp="),
    ("GET", "/admin/audit", Admin, ""),
    ("GET", "/admin/updates", Admin, ""),
    // Not run for an allowed role: it asks GitHub.
    ("NOCALL", "/admin/updates/check", Admin, ""),
    ("POST", "/admin/updates/settings", Admin, "enabled=1"),
    ("POST", "/admin/updates/dismiss", Admin, ""),
];

/// Routes for visitors without an account.
const PUBLIC: &[&str] = &["/", "/setup", "/login", "/login/code", "/logout"];

struct Shop {
    pid: i64,
    key_id: i64,
    api_key: String,
    hook: i64,
    delivery: i64,
    payment: i64,
    invoice: String,
}

async fn shop(t: &TestApp) -> Shop {
    let (pid, api_key) = t.project().await;
    let key_id = t.app.store.list_api_keys(pid).await.unwrap()[0].api_key_id;
    let secret = t.app.sealer.seal_str("webhook_secret", "s");
    let hook = t.app.store.add_webhook_endpoint(pid, "http://127.0.0.1:9/hook", &secret).await.unwrap();
    let body = json!({ "price_amount": 100, "price_currency": "usd", "pay_currency": "btc" });
    let payment = common::pid(&t.post("/v1/payment", &api_key, &body).await.1);
    let (_, inv) = t.post("/v1/invoice", &api_key, &json!({ "price_amount": 5, "price_currency": "usd" })).await;
    let delivery =
        t.app.store.list_deliveries(pid, turmite::db::Page::new(1, 0)).await.unwrap().first().expect("delivery").webhook_delivery_id;
    Shop { pid, key_id, api_key, hook, delivery, payment, invoice: inv["id"].as_str().unwrap().into() }
}

async fn session(t: &TestApp, email: &str, role: &str) -> (i64, String) {
    let uid = t.app.store.create_user(email, "unused", role).await.unwrap();
    let token = turmite::crypto::random_hex(24);
    let hash = turmite::crypto::sha256_hex(token.as_bytes());
    t.app.store.create_session(&hash, uid, None, None, chrono::Utc::now() + chrono::Duration::hours(1)).await.unwrap();
    (uid, format!("turmite_session={token}"))
}

async fn call(t: &TestApp, cookie: &str, method: &str, path: &str, form: &str) -> reqwest::Response {
    let url = t.url(&format!("/dashboard{path}"));
    let r = if method == "GET" { t.client.get(url) } else { t.client.post(url).header("origin", &t.base) };
    let r = match method {
        "GET" => r,
        "MULTIPART" => r.header("content-type", "multipart/form-data; boundary=b").body("--b--\r\n"),
        _ => r.header("content-type", "application/x-www-form-urlencoded").body(form.to_string()),
    };
    r.header("cookie", cookie).send().await.unwrap()
}

#[tokio::test]
async fn every_route_checks_the_role() {
    let t = common::start(Default::default()).await;
    let s = shop(&t).await;
    let nid = t.app.store.list_networks().await.unwrap()[0].network_id;
    let (target, _) = session(&t, "target@example.com", "member").await;
    let fill = |p: &str| {
        p.replace("{pid}", &s.pid.to_string())
            .replace("{nid}", &nid.to_string())
            .replace("{uid}", &target.to_string())
            .replace("{key}", &s.key_id.to_string())
            .replace("{hook}", &s.hook.to_string())
            .replace("{delivery}", &s.delivery.to_string())
            .replace("{payment}", &s.payment.to_string())
            .replace("{id}", "987654")
    };
    let mut accounts = vec![];
    for (email, role, project_role, level) in [
        ("outsider@example.com", "member", None, User),
        ("reader@example.com", "member", Some("read_only"), ReadOnly),
        ("developer@example.com", "member", Some("developer"), Developer),
        ("shopadmin@example.com", "member", Some("project_admin"), ProjectAdmin),
        ("admin@example.com", "admin", None, Admin),
        ("root@example.com", "root", None, Root),
    ] {
        let (uid, cookie) = session(&t, email, role).await;
        if let Some(r) = project_role {
            t.app.store.set_member(s.pid, uid, r).await.unwrap();
        }
        accounts.push((level, cookie));
    }

    for (method, path, min, form) in ROUTES {
        let (url, form) = (fill(path), fill(form));
        let r = call(&t, "", method, &url, &form).await;
        let to = r.headers().get("location").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        assert_eq!((r.status().as_u16(), to.as_str()), (303, "/dashboard/login"), "{method} {path} without a session");
        for (level, cookie) in accounts.iter().filter(|(l, _)| l < min) {
            let status = call(&t, cookie, method, &url, &form).await.status().as_u16();
            // An outsider must not learn that the project exists.
            let want = if path.starts_with("/p/") && *level == User { 404 } else { 403 };
            assert_eq!(status, want, "{method} {path} as {level:?}");
        }
        if *method != "NOCALL" {
            let (level, cookie) = accounts.iter().find(|(l, _)| l == min).unwrap();
            let status = call(&t, cookie, method, &url, &form).await.status().as_u16();
            assert!(!matches!(status, 403 | 405 | 415 | 422 | 500..), "{method} {path} as {level:?}: {status}");
        }
    }
}

/// The table above must name each route in the code.
#[test]
fn the_role_table_is_complete() {
    let norm = |p: &str| {
        let parts = p.split('/').map(|s| if s.starts_with('{') { "{}" } else { s });
        parts.collect::<Vec<_>>().join("/")
    };
    let known: Vec<(bool, String)> = ROUTES.iter().map(|(m, p, _, _)| (*m == "GET", norm(p))).collect();
    let mut seen = 0;
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src/http/dashboard")).unwrap() {
        let source = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        for part in source.split(".route(\"").skip(1) {
            let (path, rest) = part.split_once('"').unwrap();
            let handlers = rest.split(".route(").next().unwrap().lines().next().unwrap();
            if PUBLIC.contains(&path) {
                continue;
            }
            seen += 1;
            for (is_get, call) in [(true, "get("), (false, "post(")] {
                if handlers.contains(call) {
                    assert!(known.contains(&(is_get, norm(path))), "add {call}) {path} to ROUTES");
                }
            }
        }
    }
    assert!(seen > 50, "found only {seen} routes");
}

#[tokio::test]
async fn a_project_cannot_touch_another_project() {
    let t = common::start(Default::default()).await;
    let (a, b) = (shop(&t).await, shop(&t).await);
    let (uid, cookie) = session(&t, "a@example.com", "member").await;
    t.app.store.set_member(a.pid, uid, "project_admin").await.unwrap();
    let (other, _) = session(&t, "b@example.com", "member").await;
    t.app.store.set_member(b.pid, other, "developer").await.unwrap();
    let nets = t.app.store.list_networks().await.unwrap();
    let eth = nets.iter().find(|n| n.code == "ETH").unwrap();
    let book =
        t.app.store.add_payout_address(b.pid, eth.network_id, "b", "0x0000000000000000000000000000000000000001", None, Some(other)).await;
    let book = book.unwrap();

    // The path names project A, the ids belong to project B.
    let base = format!("/p/{}", a.pid);
    for (method, path, form) in [
        ("GET", format!("/payments/{}", b.payment), ""),
        ("POST", format!("/payments/{}/mark-paid", b.payment), "totp="),
        ("POST", format!("/payments/{}/refunded", b.payment), "totp="),
        ("POST", format!("/keys/{}/revoke", b.key_id), ""),
        ("POST", format!("/webhooks/{}/delete", b.hook), ""),
        ("POST", format!("/webhooks/{}/test", b.hook), ""),
        ("POST", format!("/webhooks/deliveries/{}/retry", b.delivery), ""),
        ("POST", format!("/payouts/address-book/{book}/delete"), "totp="),
        ("POST", format!("/team/{other}/remove"), ""),
    ] {
        let r = call(&t, &cookie, method, &format!("{base}{path}"), form).await;
        assert!(r.status() != 200 && !r.status().is_server_error(), "{method} {path}: {}", r.status());
    }
    let store = &t.app.store;
    assert_eq!(store.payment(b.pid, b.payment).await.unwrap().unwrap().status.as_str(), "waiting");
    assert!(store.list_api_keys(b.pid).await.unwrap()[0].revoked_at.is_none());
    assert_eq!(store.list_webhook_endpoints(b.pid).await.unwrap().len(), 1);
    assert_eq!(store.list_payout_addresses(b.pid).await.unwrap().len(), 1);
    assert_eq!(store.list_members(b.pid).await.unwrap().len(), 1);
    let events = store.list_deliveries(b.pid, turmite::db::Page::new(100, 0)).await.unwrap();
    assert!(events.iter().all(|d| d.event_type != "test"), "no test event for project B");

    // The merchant API with the key of project A.
    assert_eq!(t.get(&format!("/v1/payment/{}", b.payment), &a.api_key).await.0, 404);
    let (status, _) = t.post("/v1/invoice-payment", &a.api_key, &json!({ "iid": b.invoice, "pay_currency": "btc" })).await;
    assert_eq!(status, 404);
    let (_, list) = t.get("/v1/payment?limit=100", &a.api_key).await;
    assert!(list["data"].as_array().unwrap().iter().all(|p| p["payment_id"] != b.payment));
    // The logo of B needs B's hash, and a page of B is not on a checkout domain of A.
    store.set_checkout_domain(a.pid, Some("pay.a.example")).await.unwrap();
    let token = store.payment(b.pid, b.payment).await.unwrap().unwrap().token;
    let r = t.client.get(t.url(&format!("/pay/{token}"))).header("host", "pay.a.example").send().await.unwrap();
    assert_eq!(r.status(), 404);
}
