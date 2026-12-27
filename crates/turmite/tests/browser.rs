//! The checkout in a real browser with JavaScript off (tests/browser/checkout.mjs). Needs Node.js:
//!
//! ```sh
//! cd crates/turmite/tests/browser && npm ci && npx playwright install --only-shell chromium
//! cargo test --test browser -- --ignored
//! ```

mod common;

use std::process::Stdio;

use common::TestApp;
use serde_json::json;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use turmite::{db::PaymentRow, exchange::stub::Stub};

struct Shop {
    t: TestApp,
    stub: Stub,
    key: String,
    invoice: String,
}

fn token(url: &str) -> &str {
    url.rsplit('/').next().unwrap()
}

fn path(url: &serde_json::Value) -> String {
    url::Url::parse(url.as_str().unwrap()).unwrap().path().to_string()
}

impl Shop {
    /// The payment of a payment page or of a swap page.
    async fn payment(&self, url: &str) -> PaymentRow {
        let store = &self.t.app.store;
        if let Some(p) = store.payment_by_token(token(url)).await.unwrap() {
            return p;
        }
        let swap = store.trade_by_token(token(url)).await.unwrap().expect("payment or swap");
        store.payment_any(swap.payment_id).await.unwrap().unwrap()
    }

    async fn new_invoice(&mut self) -> String {
        let body = json!({ "price_amount": 100, "price_currency": "usd", "order_description": "Two mugs",
            "success_url": "https://shop.example/thanks", "cancel_url": "https://shop.example/cart" });
        let (status, inv) = self.t.post("/v1/invoice", &self.key, &body).await;
        assert_eq!(status, 201, "{inv}");
        self.invoice = path(&inv["invoice_url"]);
        self.invoice.clone()
    }

    async fn new_payment(&self) -> String {
        let body = json!({ "price_amount": 100, "price_currency": "usd", "pay_currency": "usdttrc20" });
        path(&self.t.post("/v1/payment", &self.key, &body).await.1["payment_url"])
    }

    async fn sql(&self, query: &'static str, id: i64) {
        sqlx::query(query).bind(id).execute(&self.t.app.store.pool).await.unwrap();
    }

    async fn run(&mut self, command: &str) -> String {
        let words: Vec<&str> = command.split(' ').collect();
        match words[..] {
            ["invoice"] => return self.new_invoice().await,
            ["invoice-again"] => return self.invoice.clone(),
            ["deposit", url, part, confirmations] => {
                let p = self.payment(url).await;
                let amount = (p.pay_amount * part.parse::<rust_decimal::Decimal>().unwrap()).normalize();
                self.t.deposit(p.payment_id, &amount.to_string(), confirmations.parse().unwrap()).await;
            }
            // The same transaction again, with more confirmations.
            ["confirm", url, confirmations] => {
                let p = self.payment(url).await;
                let net = self.t.app.store.network(p.network_id).await.unwrap();
                let tx = self.t.app.store.payment_transactions(p.payment_id).await.unwrap().remove(0);
                let driver = self.t.app.drivers().get(&net.chain).unwrap();
                let seen = turmite::chains::driver::Observation {
                    chain_tx_key: tx.txid.clone(),
                    txid: tx.txid,
                    vout: None,
                    amount: tx.amount,
                    confirmations: confirmations.parse().unwrap(),
                    block_height: None,
                };
                turmite::chains::driver::as_mock(&driver).unwrap().inject(&p.pay_address, seen).await;
                turmite::worker::process_payment(&self.t.app, p.payment_id).await.unwrap();
            }
            ["expire", url] => {
                let id = self.payment(url).await.payment_id;
                self.sql("UPDATE payments SET expires_at = now() - interval '1 minute' WHERE payment_id = $1", id).await;
                self.t.tick().await;
            }
            ["swap"] => {
                let pay = self.new_payment().await;
                let r = self.t.client.post(self.t.url(&pay.replace("/pay/", "/x/"))).form(&[("coin", "ltc:Mainnet"), ("refund", "")]);
                return r.send().await.unwrap().headers()["location"].to_str().unwrap().to_string();
            }
            ["swap", url, status] => {
                let swap = self.t.app.store.trade_by_token(token(url)).await.unwrap().unwrap();
                self.stub.set_status(&swap.trade_id, status);
                turmite::exchange::refresh_trade(&self.t.app, &swap).await.unwrap();
            }
            ["bad-link"] => return "/pay/0000".into(),
            ["bad-path"] => return "/i/a/b/c".into(),
            ["expired-invoice"] => {
                let url = self.new_invoice().await;
                let id = self.t.app.store.invoice_by_token(token(&url)).await.unwrap().unwrap().invoice_id;
                self.sql("UPDATE invoices SET expires_at = now() - interval '1 minute' WHERE invoice_id = $1", id).await;
                return url;
            }
            ["closed-swap"] => {
                let url = self.new_payment().await;
                let id = self.payment(&url).await.payment_id;
                self.sql("UPDATE payments SET status = 'expired' WHERE payment_id = $1", id).await;
                return url.replace("/pay/", "/x/");
            }
            ["busy", on] => {
                self.t.app.limits.checkout.reset("127.0.0.1");
                for _ in 0..if on == "on" { 301 } else { 0 } {
                    self.t.app.limits.checkout.hit("127.0.0.1");
                }
            }
            _ => panic!("unknown command: {command}"),
        }
        String::new()
    }
}

#[tokio::test]
#[ignore = "needs Node.js and Playwright, see the top of this file"]
async fn checkout_works_without_javascript() {
    let stub = Stub::start(false).await.unwrap();
    let t = common::start(common::TestOptions { exchange_base: Some(stub.base.clone()), ..Default::default() }).await;
    let (pid, key) = t.project().await;
    t.app.store.rename_project(pid, "Königliche Porzellan- und Keramikmanufaktur Süd GmbH المتجر").await.unwrap();
    turmite::exchange::demo_setup(&t.app, pid).await.unwrap();
    let btc = t.app.store.list_networks().await.unwrap().into_iter().find(|n| n.code == "BTC").unwrap();
    t.app.store.set_network_confirmations(btc.network_id, 2).await.unwrap();
    let mut shop = Shop { t, stub, key, invoice: String::new() };

    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/browser");
    let shots = std::env::temp_dir().join("turmite-checkout");
    std::fs::create_dir_all(&shots).unwrap();
    let mut script = tokio::process::Command::new("node")
        .args([format!("{dir}/checkout.mjs"), shop.t.base.clone(), shots.display().to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .expect("start node");
    let mut stdin = script.stdin.take().unwrap();
    let mut lines = BufReader::new(script.stdout.take().unwrap()).lines();
    let mut finished = false;
    while let Some(line) = lines.next_line().await.unwrap() {
        println!("{line}");
        finished |= line == "done";
        if let Some(command) = line.strip_prefix("> ") {
            let answer = shop.run(command).await;
            stdin.write_all(format!("ok {answer}\n").as_bytes()).await.unwrap();
        }
    }
    assert!(script.wait().await.unwrap().success() && finished, "the browser script failed; screenshots are in {}", shots.display());
}
