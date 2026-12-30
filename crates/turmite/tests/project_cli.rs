//! `turmite project`: shops made from the shell, and what their customers see.

mod common;

use std::io::Cursor;

use common::TestApp;
use serde_json::{Value, json};
use turmite::{
    crypto::Sealer,
    project_cli::{Cli, ProjectCommand},
};

#[derive(clap::Parser)]
struct Args {
    #[command(subcommand)]
    command: ProjectCommand,
}

async fn run_with(t: &TestApp, args: &[&str], stdin: &[u8]) -> Result<String, String> {
    use clap::Parser;
    let args = Args::try_parse_from(std::iter::once("project").chain(args.iter().copied())).map_err(|e| e.to_string())?;
    let config = t.app.config.clone();
    let cli = Cli { sealer: Sealer::new(&config.secret), config, store: t.app.store.clone() };
    cli.run(args.command, &mut Cursor::new(stdin.to_vec())).await.map_err(|e| e.to_string())
}

async fn run(t: &TestApp, args: &[&str]) -> Result<String, String> {
    run_with(t, args, b"").await
}

fn png() -> Vec<u8> {
    let mut out = Vec::new();
    let img = image::RgbaImage::from_pixel(64, 64, image::Rgba([10, 90, 200, 255]));
    image::DynamicImage::ImageRgba8(img).write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
    out
}

#[tokio::test]
async fn a_new_shop_takes_payments_with_the_wallets_of_another_one() {
    let t = common::start(Default::default()).await;
    let (first, _) = t.project().await;
    let secret = turmite::hot::generate_secret("evm").unwrap();
    let address = turmite::hot::derive_address("evm", &secret, true).unwrap();
    let hot = turmite::hot::store(&t.app, "evm", "main", &address, &secret, None).await.unwrap();
    turmite::hot::assign(&t.app, first, "evm", hot).await.unwrap();

    let id = run(&t, &["create", " Second shop ", "--wallets-from", &first.to_string()]).await.unwrap();
    let pid: i64 = id.parse().expect("only the ID");
    let store = &t.app.store;
    assert_eq!(store.project(pid).await.unwrap().name, "Second shop");
    assert_eq!(store.enabled_asset_network_ids(pid).await.unwrap(), store.enabled_asset_network_ids(first).await.unwrap());
    assert_eq!(turmite::hot::address_for_project(&t.app, pid, "evm").await.unwrap(), Some((hot, address)));

    // The key works, belongs to the new project and is the only output.
    let key = run(&t, &["api-key", &id, "--label", "shop"]).await.unwrap();
    assert!(key.starts_with("tm_") && !key.contains(char::is_whitespace), "{key}");
    let (status, inv) = t.post("/v1/invoice", &key, &json!({ "price_amount": 5, "price_currency": "usd" })).await;
    assert_eq!(status, 201, "{inv}");

    let secret = run(&t, &["ipn-secret", &id]).await.unwrap();
    let sealed = store.project(pid).await.unwrap().ipn_secret;
    assert_eq!(*t.app.sealer.open_str("ipn_secret", &sealed).unwrap(), secret);
    let v: Value = serde_json::from_str(&run(&t, &["ipn-secret", &id, "--json"]).await.unwrap()).unwrap();
    assert_eq!(v, json!({ "project_id": pid, "ipn_secret": secret }));

    let list: Value = serde_json::from_str(&run(&t, &["list", "--json"]).await.unwrap()).unwrap();
    assert_eq!(list[1]["project_id"], pid);
    assert_eq!(list[1]["name"], "Second shop");
    assert_eq!(list[0]["tickers"], list[1]["tickers"]);
    assert_eq!(run(&t, &["list"]).await.unwrap().lines().count(), 2);

    assert!(run(&t, &["create", "X", "--wallets-from", "999"]).await.unwrap_err().contains("no project has this ID"));
    assert!(run(&t, &["create", "  "]).await.unwrap_err().contains("1 to 80"));
    assert_eq!(store.list_projects().await.unwrap().len(), 2, "a refused command makes no project");
}

#[tokio::test]
async fn projects_with_one_monero_wallet_share_its_file() {
    let t = common::start(Default::default()).await;
    let (first, _) = t.project().await;
    let store = &t.app.store;
    let net = store.list_networks().await.unwrap().into_iter().find(|n| n.chain == "monero").unwrap().network_id;
    let view_key = t.app.sealer.seal_str("view_key", "key");
    store.set_project_wallet_keys(first, net, None, Some(&view_key), Some(100), None).await.unwrap();
    let pid: i64 = run(&t, &["create", "Second", "--wallets-from", &first.to_string()]).await.unwrap().parse().unwrap();

    let file = |p: i64| {
        let app = &t.app;
        async move { turmite::addresses::wallet_context(app, p, net).await.unwrap().file_project }
    };
    assert_eq!((file(first).await, file(pid).await), (Some(first), Some(first)));

    // The first project moves to another wallet: the second one keeps the file.
    store.upsert_project_wallet_address(first, net, "other", None).await.unwrap();
    assert_eq!((file(first).await, file(pid).await), (Some(first), Some(first)));
    let address = store.project_wallet(pid, net).await.unwrap().unwrap().address.unwrap();
    assert_eq!(store.monero_restore_height(first, net, &address).await.unwrap(), Some(100), "from the second project");
}

#[tokio::test]
async fn a_checkout_domain_shows_only_the_shop() {
    let t = common::start(Default::default()).await;
    let (pid, key) = t.project().await;
    let id = pid.to_string();
    let r = run(
        &t,
        &[
            "set",
            &id,
            "--name",
            "Acme",
            "--checkout-domain",
            "Pay.Acme.example",
            "--support-email",
            "help@acme.example",
            "--payment-window",
            "30",
        ],
    )
    .await;
    assert_eq!(r.unwrap(), "Settings saved.");
    let theme = br##"{"light":{"page":"#fff","card":"#fff","text":"#111","accent":"#0a5ac8"},"credit":false}"##;
    run_with(&t, &["theme", &id], theme).await.unwrap();
    run_with(&t, &["logo", &id], &png()).await.unwrap();

    // Settings that the command did not name stay.
    run(&t, &["set", &id, "--return-hosts", "acme.example", "--return-url", "https://acme.example/thanks"]).await.unwrap();
    let b = t.app.store.branding(pid).await.unwrap();
    assert_eq!((b.name.as_str(), b.checkout_domain.as_deref()), ("Acme", Some("pay.acme.example")));
    assert_eq!((b.support_email.as_deref(), b.return_url.as_deref()), (Some("help@acme.example"), Some("https://acme.example/thanks")));
    assert_eq!(t.app.store.project(pid).await.unwrap().payment_expiry_minutes, 30);

    let page = |path: String| {
        let t = &t;
        async move {
            let r = t.client.get(t.url(&path)).header("host", "pay.acme.example").send().await.unwrap();
            (r.status().as_u16(), r.text().await.unwrap())
        }
    };
    let (_, inv) = t.post("/v1/invoice", &key, &json!({ "price_amount": 5, "price_currency": "usd" })).await;
    let path = url::Url::parse(inv["invoice_url"].as_str().unwrap()).unwrap().path().to_string();
    let logo = format!("<link rel=\"icon\" href=\"/branding/{pid}/logo-");
    for (path, want) in [(path, 200), ("/pay/unknown".to_string(), 404), ("/".to_string(), 404)] {
        let (status, html) = page(path.clone()).await;
        assert_eq!(status, want, "{path}");
        assert!(html.contains("Acme") && html.contains(&logo), "{path}: {html}");
        assert!(!html.to_lowercase().contains("turmite") && !html.contains("favicon.svg"), "{path}: {html}");
    }
    // The address of the server keeps its own error page.
    let html = t.client.get(t.url("/pay/unknown")).send().await.unwrap().text().await.unwrap();
    assert!(!html.contains("Acme") && html.contains("Payments by Turmite"));

    // Wrong values change nothing.
    for bad in [
        ["set", &id, "--return-url", "https://other.example/"],
        ["set", &id, "--checkout-domain", "127.0.0.1"],
        ["set", &id, "--signature-header", "content-type"],
        ["set", &id, "--payment-window", "1"],
    ] {
        assert!(run(&t, &bad).await.is_err(), "{bad:?}");
    }
    assert!(run_with(&t, &["theme", &id], br##"{"radius":40}"##).await.is_err());
    assert!(run(&t, &["logo", &id]).await.unwrap_err().contains("stdin is empty"));
    assert_eq!(t.app.store.branding(pid).await.unwrap().return_url, b.return_url);

    // An empty value removes a setting.
    run(&t, &["set", &id, "--checkout-domain", "", "--support-email", ""]).await.unwrap();
    let b = t.app.store.branding(pid).await.unwrap();
    assert_eq!((b.checkout_domain, b.support_email), (None, None));
}
