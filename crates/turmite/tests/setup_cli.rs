//! The commands that set up payments from the shell: nodes, wallets, hot wallets and the check.

mod common;

use common::{TestApp, TestOptions};
use serde_json::{Value, json};
use turmite::{
    App, Options,
    chains::{
        AssetContext, DriverRegistry, PaymentDriver,
        driver::{DerivedAddress, Observation, SweepRequest, SweepResult, WalletContext},
        registry,
    },
    config::Role,
    error::Error,
    setup_cli::{Cli, SetupCommand},
};

#[derive(clap::Parser)]
struct Line {
    #[command(subcommand)]
    command: Commands,
}

/// The commands as `main.rs` has them.
#[derive(clap::Subcommand)]
enum Commands {
    Node {
        #[command(subcommand)]
        command: turmite::setup_cli::NodeCommand,
    },
    Wallet {
        #[command(subcommand)]
        command: turmite::setup_cli::WalletCommand,
    },
    HotWallet {
        #[command(subcommand)]
        command: turmite::setup_cli::HotWalletCommand,
    },
    Webhook {
        #[command(subcommand)]
        command: turmite::setup_cli::WebhookCommand,
    },
    Check(turmite::setup_cli::CheckArgs),
}

/// Run a command line and return what it prints, or its error.
async fn run(t: &TestApp, line: &str, stdin: &str) -> Result<String, String> {
    run_in(&t.app, line, stdin).await
}

async fn run_in(app: &App, line: &str, stdin: &str) -> Result<String, String> {
    let words = std::iter::once("turmite").chain(line.split_whitespace());
    let command = match <Line as clap::Parser>::try_parse_from(words).map_err(|e| e.to_string())?.command {
        Commands::Node { command } => SetupCommand::Node(command),
        Commands::Wallet { command } => SetupCommand::Wallet(command),
        Commands::HotWallet { command } => SetupCommand::HotWallet(command),
        Commands::Webhook { command } => SetupCommand::Webhook(command),
        Commands::Check(args) => SetupCommand::Check(args),
    };
    Cli { app: app.clone() }.run(command, &mut stdin.as_bytes()).await.map_err(|e| e.to_string())
}

async fn json(t: &TestApp, line: &str) -> Value {
    serde_json::from_str(&run(t, &format!("{line} --json"), "").await.unwrap()).unwrap()
}

async fn empty_project(t: &TestApp) -> i64 {
    let secret = t.app.sealer.seal_str("ipn_secret", "test-ipn-secret");
    t.app.store.create_project("Test shop", &secret).await.unwrap()
}

const EVM: &str = "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045";

#[tokio::test]
async fn a_shop_from_nothing_to_its_first_invoice() {
    let t = common::start(Default::default()).await;

    let check = json(&t, "check").await;
    let commands: Vec<_> = check["todo"].as_array().unwrap().iter().map(|x| x["command"].as_str().unwrap_or_default()).collect();
    assert_eq!(commands, ["turmite setup-link", "turmite project create \"My shop\""]);

    let id = empty_project(&t).await;
    let check = json(&t, "check").await;
    assert_eq!(check["projects"][0]["accepts"], json!([]));
    assert!(check["projects"][0]["todo"][0]["command"].as_str().unwrap().starts_with(&format!("turmite wallet set {id}")));

    let evm = json(&t, &format!("wallet set {id} evm --address {EVM}")).await;
    assert_eq!(evm["pays_to"], EVM);
    assert!(evm["factory"].as_str().unwrap().starts_with("0x"));
    let wallets = json(&t, &format!("wallet list {id}")).await;
    let networks: Vec<_> = wallets.as_array().unwrap().iter().map(|w| w["network"].as_str().unwrap()).collect();
    assert_eq!(networks, ["ethereum", "base", "polygon", "bsc"]);

    let project = json(&t, &format!("check {id}")).await["projects"][0].clone();
    assert!(project["accepts"].as_array().unwrap().contains(&json!("usdcbase")), "{project}");
    let commands: Vec<_> = project["todo"].as_array().unwrap().iter().map(|x| x["command"].as_str().unwrap()).collect();
    assert_eq!(commands, [format!("turmite hot-wallet create {id} evm"), format!("turmite project api-key {id}")]);

    let hot = json(&t, &format!("hot-wallet create {id} evm")).await;
    assert!(hot["address"].as_str().unwrap().starts_with("0x"));
    assert!(run(&t, &format!("hot-wallet create {id} evm"), "").await.unwrap_err().contains("already"));
    assert_eq!(json(&t, "hot-wallet list").await[0]["projects"], json!([id]));

    let (key, _) = t.app.store.create_api_key(id, "shop", None).await.unwrap();
    assert_eq!(json(&t, &format!("check {id}")).await["projects"][0]["todo"], json!([]));
    let (status, invoice) = t.post("/v1/invoice", &key, &json!({ "price_amount": 25, "price_currency": "usd" })).await;
    assert_eq!(status, 201, "{invoice}");

    let actions: Vec<(String, Value)> =
        sqlx::query_as("SELECT action, data FROM audit_log ORDER BY audit_id").fetch_all(&t.app.store.pool).await.unwrap();
    let names: Vec<_> = actions.iter().map(|(a, _)| a.as_str()).collect();
    assert_eq!(names, ["wallet.set", "hot_wallet.generate", "hot_wallet.assign"]);
    assert!(actions.iter().all(|(_, d)| d["via"] == "cli"));
}

#[tokio::test]
async fn it_refuses_what_the_dashboard_refuses() {
    let t = common::start(Default::default()).await;
    let id = empty_project(&t).await;
    let fails = async |line: String, wanted: &str| {
        let e = run(&t, &line, "").await.unwrap_err();
        assert!(e.contains(wanted), "{line}: {e}");
    };
    fails(format!("wallet set {id} evm --address 0x123"), "not a valid EVM address").await;
    fails(format!("wallet set {id} base --address {EVM}"), "`evm`").await;
    fails(format!("wallet set {id} tron --address nonsense"), "not a valid").await;
    fails(format!("wallet set {id} bitcoin --address tb1qexample"), "--xpub").await;
    fails(format!("wallet set {id} bitcoin --xpub nonsense"), "").await;
    fails(format!("wallet set {id} monero --address 5abc --view-key -"), "stdin is empty").await;
    fails(format!("wallet set {id} doge --address x"), "the networks are bitcoin, monero").await;
    fails("wallet set 999 evm --address 0x1".into(), "turmite project list").await;
    fails(format!("hot-wallet create {id} bitcoin"), "evm, tron, solana, ton").await;
    fails("node add base ftp://node".into(), "http://").await;
    assert_eq!(json(&t, &format!("wallet list {id}")).await, json!([]));
}

#[tokio::test]
async fn a_node_that_does_not_answer_is_a_step_to_do() {
    let t = common::start(TestOptions { drivers: None, ..Default::default() }).await;
    let id = empty_project(&t).await;
    run(&t, &format!("wallet set {id} evm --address {EVM}"), "").await.unwrap();
    let todo = json(&t, &format!("check {id}")).await["projects"][0]["todo"].clone();
    assert_eq!(todo[0]["command"], "turmite node add <network> <URL>", "one step for the four EVM networks: {todo}");
    assert!(todo[0]["need"].as_str().unwrap().contains("ethereum, base, polygon, bsc"), "{todo}");
    assert_eq!(todo.as_array().unwrap().len(), 2, "{todo}");

    // The key in the URL comes from stdin and is in no answer.
    let out = run(&t, "node add base - --json", "http://user:secret-key@127.0.0.1:9/\n").await.unwrap();
    let node: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(node["connected"], false);
    let list = run(&t, "node list --json", "").await.unwrap();
    assert!(!out.contains("secret-key") && !list.contains("secret-key"), "{out} {list}");
    let list: Value = serde_json::from_str(&list).unwrap();
    let base = list.as_array().unwrap().iter().find(|n| n["network"] == "base").unwrap();
    assert!(base["nodes"][0]["error"].is_string(), "{base}");

    let todo = json(&t, &format!("check {id}")).await["projects"][0]["todo"].clone();
    assert!(todo.as_array().unwrap().iter().any(|x| x["need"] == "No node of Base Sepolia answers."), "{todo}");
}

#[tokio::test]
async fn a_program_can_pay_on_a_demo_server() {
    let t = common::start(TestOptions { drivers: None, demo: true, ..Default::default() }).await;
    let id = t.app.store.list_projects().await.unwrap()[0].project_id;
    let (key, _) = t.app.store.create_api_key(id, "shop", None).await.unwrap();
    let order = json!({ "price_amount": 100, "price_currency": "usd", "pay_currency": "btc" });
    let payment = common::pid(&t.post("/v1/payment", &key, &order).await.1);

    let (status, p) = t.post("/v1/demo/deposit", &key, &json!({ "payment_id": payment, "amount": "0.0004" })).await;
    assert_eq!((status, p["payment_status"].as_str()), (200, Some("partially_paid")), "{p}");
    let (status, p) = t.post("/v1/demo/deposit", &key, &json!({ "payment_id": payment.to_string() })).await;
    assert_eq!((status, p["payment_status"].as_str()), (200, Some("finished")), "the default pays the rest: {p}");
    let (status, p) = t.post("/v1/demo/deposit", &key, &json!({ "payment_id": payment })).await;
    assert_eq!(status, 400, "nothing is due any more: {p}");

    // A deposit without confirmations waits. A later call confirms it.
    let waiting = common::pid(&t.post("/v1/payment", &key, &order).await.1);
    let (_, p) = t.post("/v1/demo/deposit", &key, &json!({ "payment_id": waiting, "confirmations": 0 })).await;
    assert_eq!(p["payment_status"], "confirming", "{p}");
    let (status, p) = t.post("/v1/demo/deposit", &key, &json!({ "payment_id": waiting })).await;
    assert_eq!((status, p["payment_status"].as_str()), (200, Some("finished")), "{p}");
    assert_eq!(p["actually_paid"], json!(0.001), "it confirms the deposit and pays nothing more: {p}");
    let (status, e) = t.post("/v1/demo/deposit", &key, &json!({ "invoice_id": 1 })).await;
    assert!(status == 400 && e["message"].as_str().unwrap().contains("/v1/invoice-payment"), "{e}");

    // The command line sees the simulated chains of the other process.
    assert!(!turmite::demo::is_demo(&t.app.store).await.unwrap());
    turmite::demo::remember(&t.app).await.unwrap();
    assert!(turmite::demo::is_demo(&t.app.store).await.unwrap());
    let todo = json(&t, &format!("check {id}")).await["projects"][0]["todo"].clone();
    assert_eq!(todo, json!([]), "the demo needs no hot wallet");
    assert!(run(&t, &format!("hot-wallet create {id} evm"), "").await.unwrap_err().contains("the demo needs no hot wallet"));
}

#[tokio::test]
async fn a_real_server_has_no_demo_deposits() {
    let t = common::start(Default::default()).await;
    let (_, key) = t.project().await;
    let (status, e) = t.post("/v1/demo/deposit", &key, &json!({ "payment_id": 1 })).await;
    assert_eq!((status, e["code"].as_str()), (404, Some("NOT_FOUND")));
    let (status, e) = t.get("/v1/invoices?token=secret", &key).await;
    assert_eq!(status, 404);
    let message = e["message"].as_str().unwrap();
    assert!(message.contains("GET /v1/invoices.") && !message.contains("secret"), "{message}");
}

/// The address of a Base Sepolia node that only tells its chain.
async fn base_node() -> String {
    let answer = async |axum::Json(r): axum::Json<Value>| axum::Json(json!({ "jsonrpc": "2.0", "id": r["id"], "result": "0x14a34" }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let router = axum::Router::new().route("/", axum::routing::post(answer));
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    url
}

#[tokio::test]
async fn the_server_soon_uses_a_node_of_the_command_line() {
    let t = common::start(TestOptions { drivers: None, ..Default::default() }).await;
    tokio::spawn(registry::follow_nodes(t.app.clone()));
    // The command line is another process on the same database.
    let options = Options { role: Some(Role::Api), ..Default::default() };
    let shell = App::start(t.app.config.clone(), options).await.unwrap();

    let id = empty_project(&t).await;
    let (key, _) = t.app.store.create_api_key(id, "shop", None).await.unwrap();
    run_in(&shell, &format!("wallet set {id} evm --address {EVM}"), "").await.unwrap();
    let added = run_in(&shell, &format!("node add base {}", base_node().await), "").await.unwrap();
    assert_eq!(added, "Node added. Base Sepolia is connected.");

    let coin = json!("ethbase");
    for _ in 0..40 {
        let (_, r) = t.get("/v1/currencies", &key).await;
        if r["currencies"].as_array().unwrap().contains(&coin) {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }
    panic!("the API does not offer {coin} 10 seconds after the command");
}

/// A Tron node that takes the address and then fails on the wallet.
struct BadWallet;

#[async_trait::async_trait]
impl PaymentDriver for BadWallet {
    fn chain(&self) -> &str {
        "tron"
    }
    async fn validate_address(&self, _address: &str) -> turmite::Result<bool> {
        Ok(true)
    }
    async fn prepare_wallet(&self, _w: &WalletContext) -> turmite::Result<Vec<String>> {
        Err(Error::BadRequest("the account is frozen".into()))
    }
    async fn derive_deposit(&self, _w: &WalletContext, _index: u64) -> turmite::Result<DerivedAddress> {
        Err(Error::NotFound)
    }
    async fn observe(
        &self,
        _w: &WalletContext,
        _address: &str,
        _extra: Option<&str>,
        _asset: &AssetContext,
    ) -> turmite::Result<Vec<Observation>> {
        Ok(vec![])
    }
    async fn sweep(&self, _w: &WalletContext, _req: &SweepRequest, _asset: &AssetContext) -> turmite::Result<SweepResult> {
        Err(Error::NotFound)
    }
}

#[tokio::test]
async fn a_saved_wallet_is_in_the_audit_log_when_its_check_fails() {
    let mut drivers = DriverRegistry::new();
    drivers.insert(std::sync::Arc::new(BadWallet));
    let t = common::start(TestOptions { drivers: Some(drivers), ..Default::default() }).await;
    let id = empty_project(&t).await;
    let error = run(&t, &format!("wallet set {id} tron --address TJRabPrwbZy45sbavfcjinPJC18kjpRTv8"), "").await.unwrap_err();
    assert!(error.contains("Saved, but the wallet check failed: the account is frozen"), "{error}");
    assert_eq!(json(&t, &format!("wallet list {id}")).await[0]["network"], "tron");
    let saved: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'wallet.set'").fetch_one(&t.app.store.pool).await.unwrap();
    assert_eq!(saved, 1);
}

#[tokio::test]
async fn the_list_of_webhooks_says_why_one_failed() {
    let t = common::start(Default::default()).await;
    let (id, key) = t.project().await;
    assert_eq!(json(&t, &format!("webhook list {id}")).await, json!([]));

    // Nothing listens on this port, as with the `localhost` of a computer seen from a container.
    let order =
        json!({ "price_amount": 100, "price_currency": "usd", "pay_currency": "btc", "ipn_callback_url": "http://127.0.0.1:9/ipn" });
    let payment = common::pid(&t.post("/v1/payment", &key, &order).await.1);
    t.deposit(payment, "0.001", 10).await;
    t.tick().await;
    let sent = json(&t, &format!("webhook list {id}")).await;
    let failed = sent.as_array().unwrap().iter().find(|d| d["status"] == "failed").unwrap_or_else(|| panic!("{sent}"));
    assert_eq!(failed["url"], "http://127.0.0.1:9/ipn");
    assert!(failed["error"].is_string() && failed["next_try_at"].is_string(), "{failed}");
    assert!(run(&t, &format!("webhook list {id}"), "").await.unwrap().contains("failed"));
}
