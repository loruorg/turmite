//! `turmite node`, `turmite wallet`, `turmite hot-wallet`, `turmite webhook` and `turmite check`: set up payments from the shell of
//! the server, without a browser. A coding agent can do each step, because no command asks a question.
//!
//! A person who can run these commands has the secrets of the server already, so they need no two-factor code.
//! The audit log has each change, with `"via": "cli"`.

use std::io::Read;

use clap::{Args, Subcommand};
use serde_json::{Value, json};
use zeroize::Zeroizing;

use crate::{
    app::{App, Options},
    chains::DriverRegistry,
    config::{Config, Role},
    db::{Page, PgStore, ProjectRow},
    demo,
    domain::{Network, ProjectWallet},
    error::{Error, Result},
    hot, nodes, payments,
    payouts::{PAYOUT_FAMILIES, family_has_payouts},
    wallets,
};

#[derive(Subcommand)]
pub enum NodeCommand {
    /// List the networks and their nodes.
    List {
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
    /// Add an RPC node to a network and connect to it.
    Add {
        /// bitcoin, monero, ethereum, base, polygon, bsc, tron, solana or ton.
        network: String,
        /// URL of the node, with its key. `-` reads it from stdin.
        url: String,
        /// Name of the node in the dashboard. Default: the host name.
        #[arg(long, default_value = "")]
        label: String,
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
pub enum WalletCommand {
    /// List the wallets of a project.
    List {
        /// Project ID.
        project: i64,
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
    /// Set where a network sends the money of a project.
    Set(WalletArgs),
}

#[derive(Args)]
pub struct WalletArgs {
    /// Project ID.
    project: i64,
    /// bitcoin, monero, tron, solana or ton. `evm` sets Ethereum, Base, Polygon and BNB Smart Chain together.
    network: String,
    /// Address of your wallet: every network except Bitcoin.
    #[arg(long)]
    address: Option<String>,
    /// Bitcoin: the account public key (xpub or zpub).
    #[arg(long)]
    xpub: Option<String>,
    /// Monero: the private view key. `-` reads it from stdin.
    #[arg(long, value_name = "KEY")]
    view_key: Option<String>,
    /// Monero: the block to scan from. Default: the current block.
    #[arg(long, value_name = "BLOCK")]
    restore_height: Option<i64>,
    /// TON: the memo that the address needs.
    #[arg(long)]
    memo: Option<String>,
    /// Print JSON.
    #[arg(long)]
    json: bool,
}

#[derive(Subcommand)]
pub enum HotWalletCommand {
    /// List the hot wallets.
    List {
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
    /// Make a hot wallet for a project. It pays the network fees of sweeps. Prints the address to fund.
    Create {
        /// Project ID.
        project: i64,
        /// evm, tron, solana or ton.
        family: String,
        /// Name of the wallet in the dashboard.
        #[arg(long, default_value = "Fees")]
        label: String,
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
pub enum WebhookCommand {
    /// List the last webhooks of a project, the newest first, with the answer of the shop.
    List {
        /// Project ID.
        project: i64,
        /// How many, 1 to 500.
        #[arg(long, default_value_t = 20)]
        limit: i64,
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Args)]
pub struct CheckArgs {
    /// Project ID. Default: every project.
    project: Option<i64>,
    /// Print JSON.
    #[arg(long)]
    json: bool,
}

pub enum SetupCommand {
    Node(NodeCommand),
    Wallet(WalletCommand),
    HotWallet(HotWalletCommand),
    Webhook(WebhookCommand),
    Check(CheckArgs),
}

pub async fn run(command: SetupCommand) -> Result<()> {
    let config = Config::from_env()?;
    // The chains of a demo server are simulated in its own process. No node answers for them.
    let simulated = demo::is_demo(&PgStore::connect(&config.database_url).await?).await?;
    let options = Options { role: Some(Role::Api), drivers: simulated.then(DriverRegistry::all_mock), ..Default::default() };
    let out = Cli { app: App::start(config, options).await? }.run(command, &mut std::io::stdin()).await?;
    println!("{out}");
    Ok(())
}

/// Something that a person or an agent still has to do.
struct Todo {
    need: String,
    /// The command that does it, when one does.
    command: Option<String>,
}

impl Todo {
    fn new(need: impl Into<String>, command: impl Into<String>) -> Self {
        Self { need: need.into(), command: Some(command.into()) }
    }

    fn json(&self) -> Value {
        json!({ "need": self.need, "command": self.command })
    }

    fn text(&self) -> String {
        match &self.command {
            Some(c) => format!("- {}\n    {c}", self.need),
            None => format!("- {}", self.need),
        }
    }
}

pub struct Cli {
    pub app: App,
}

impl Cli {
    /// Run one command and return what it prints.
    pub async fn run(&self, command: SetupCommand, stdin: &mut (dyn Read + Send)) -> Result<String> {
        match command {
            SetupCommand::Node(NodeCommand::List { json }) => self.list_nodes(json).await,
            SetupCommand::Node(NodeCommand::Add { network, url, label, json }) => {
                let url = argument(url, stdin)?;
                self.add_node(&network, &url, &label, json).await
            }
            SetupCommand::Wallet(WalletCommand::List { project, json }) => self.list_wallets(project, json).await,
            SetupCommand::Wallet(WalletCommand::Set(args)) => self.set_wallet(args, stdin).await,
            SetupCommand::HotWallet(HotWalletCommand::List { json }) => self.list_hot_wallets(json).await,
            SetupCommand::HotWallet(HotWalletCommand::Create { project, family, label, json }) => {
                self.create_hot_wallet(project, &family, &label, json).await
            }
            SetupCommand::Webhook(WebhookCommand::List { project, limit, json }) => self.list_webhooks(project, limit, json).await,
            SetupCommand::Check(args) => self.check(args).await,
        }
    }

    // ---- nodes -----------------------------------------------------------------

    async fn list_nodes(&self, json: bool) -> Result<String> {
        let all = self.app.store.list_nodes(None).await?;
        let drivers = self.app.drivers();
        let networks: Vec<Value> = self
            .networks()
            .await?
            .iter()
            .map(|n| {
                let nodes: Vec<Value> = all
                    .iter()
                    .filter(|x| x.network_id == n.network_id)
                    .map(|x| {
                        let failed = x.last_error_at.is_some_and(|e| x.last_ok_at.is_none_or(|ok| e > ok));
                        json!({ "node_id": x.node_id, "label": x.label, "url": x.url_display, "error": x.last_error.as_ref().filter(|_| failed) })
                    })
                    .collect();
                json!({ "network": n.chain, "name": n.name, "connected": drivers.get(&n.chain).is_some(), "nodes": nodes })
            })
            .collect();
        if json {
            return Ok(Value::from(networks).to_string());
        }
        let mut lines = Vec::new();
        for n in &networks {
            let state = if n["connected"] == true { "connected" } else { "not connected" };
            lines.push(format!("{}\t{state}", text(&n["network"])));
            for x in n["nodes"].as_array().into_iter().flatten() {
                let error = x["error"].as_str().map(|e| format!("\t{e}")).unwrap_or_default();
                lines.push(format!("  {}\t{}{error}", x["node_id"], text(&x["url"])));
            }
        }
        Ok(lines.join("\n"))
    }

    async fn add_node(&self, network: &str, url: &str, label: &str, json: bool) -> Result<String> {
        let network = self.network(network).await?;
        let node = nodes::add(&self.app, &network, url, label).await?;
        self.audit(None, "node.add", "node", &node.node_id.to_string(), json!({ "network": network.code, "url": node.url })).await?;
        let data = json!({ "node_id": node.node_id, "network": network.chain, "connected": node.connected, "error": node.error });
        Ok(if json {
            data.to_string()
        } else if node.connected {
            format!("Node added. {} is connected.", network.name)
        } else {
            let error = node.error.unwrap_or_else(|| "it did not answer".into());
            format!("Node added, but {} is not connected: {error}", network.name)
        })
    }

    // ---- wallets ---------------------------------------------------------------

    async fn list_wallets(&self, project: i64, json: bool) -> Result<String> {
        self.project(project).await?;
        let view_keys = self.app.store.wallets_with_view_key(project).await?;
        let saved = self.app.store.project_wallets(project).await?;
        let mut lines = Vec::new();
        for n in self.networks().await? {
            let Some(w) = saved.iter().find(|w| w.network_id == n.network_id && has_wallet(&n, w, &view_keys)) else { continue };
            let to = if n.family == "bitcoin" { &w.xpub } else { &w.address };
            lines.push(json!({ "network": n.chain, "pays_to": to, "memo": w.address_extra_id, "enabled": w.is_enabled }));
        }
        if json {
            return Ok(Value::from(lines).to_string());
        }
        let row = |w: &Value| {
            let off = if w["enabled"] == true { "" } else { "\toff" };
            format!("{}\t{}{off}", text(&w["network"]), text(&w["pays_to"]))
        };
        Ok(lines.iter().map(row).collect::<Vec<_>>().join("\n"))
    }

    async fn set_wallet(&self, a: WalletArgs, stdin: &mut (dyn Read + Send)) -> Result<String> {
        let project = self.project(a.project).await?.project_id;
        let missing = |what: &str| Error::BadRequest(format!("give {what}; see `turmite wallet set --help`"));
        let address = || a.address.as_deref().map(str::trim).filter(|v| !v.is_empty()).ok_or_else(|| missing("--address"));

        if a.network.eq_ignore_ascii_case("evm") {
            let w = wallets::save_evm(&self.app, project, address()?).await?;
            let data = json!({ "address": w.address, "factory": w.factory });
            self.audit(Some(project), "wallet.set", "network", "evm", data).await?;
            let message = format!("Ethereum, Base, Polygon and BNB Smart Chain now pay {}.", w.address);
            let data = json!({ "project_id": project, "network": "evm", "pays_to": w.address, "factory": w.factory });
            return Ok(print(a.json, &data, &message));
        }

        let network = self.network(&a.network).await?;
        let mut problem = None;
        let (pays_to, notes, audit) = match network.family.as_str() {
            "bitcoin" => {
                let xpub = a.xpub.as_deref().ok_or_else(|| missing("--xpub"))?;
                let first = wallets::save_bitcoin(&self.app, project, &network, xpub).await?;
                let notes = match first.as_slice() {
                    [] => vec!["Connect a node, then run this again to see the first addresses.".into()],
                    _ => vec![format!("Compare the first receive addresses with your wallet: {}.", first.join(", "))],
                };
                (xpub.trim().to_string(), notes, json!({ "xpub": shorten(xpub.trim()) }))
            }
            "monero" => {
                let address = address()?;
                let key = Zeroizing::new(argument(a.view_key.ok_or_else(|| missing("--view-key"))?, stdin)?);
                let height = wallets::save_monero(&self.app, project, &network, address, &key, a.restore_height).await?;
                let data = json!({ "address": address, "restore_height": height });
                (address.to_string(), vec![format!("It scans from block {height}.")], data)
            }
            _ => {
                let address = address()?;
                let memo = a.memo.as_deref().map(str::trim).filter(|m| !m.is_empty());
                let saved = wallets::save_address(&self.app, project, &network, address, memo).await?;
                problem = saved.problem;
                (address.to_string(), saved.notes, json!({ "address": address, "extra_id": memo }))
            }
        };
        self.audit(Some(project), "wallet.set", "network", &network.code, audit).await?;
        if let Some(problem) = problem {
            return Err(Error::BadRequest(problem));
        }
        let message = std::iter::once(format!("{} now pays {pays_to}.", network.name)).chain(notes.clone()).collect::<Vec<_>>().join("\n");
        Ok(print(a.json, &json!({ "project_id": project, "network": network.chain, "pays_to": pays_to, "notes": notes }), &message))
    }

    // ---- hot wallets -------------------------------------------------------------

    async fn list_hot_wallets(&self, json: bool) -> Result<String> {
        let used = hot::assignments(&self.app).await?;
        let lines: Vec<Value> = hot::list(&self.app)
            .await?
            .iter()
            .map(|w| {
                let projects: Vec<i64> = used.iter().filter(|(_, _, id)| *id == w.hot_wallet_id).map(|(p, _, _)| *p).collect();
                json!({ "hot_wallet_id": w.hot_wallet_id, "family": w.family, "label": w.label, "address": w.address, "projects": projects })
            })
            .collect();
        if json {
            return Ok(Value::from(lines).to_string());
        }
        Ok(lines
            .iter()
            .map(|w| format!("{}\t{}\t{}", w["hot_wallet_id"], text(&w["family"]), text(&w["address"])))
            .collect::<Vec<_>>()
            .join("\n"))
    }

    async fn create_hot_wallet(&self, project: i64, family: &str, label: &str, json: bool) -> Result<String> {
        let project = self.project(project).await?.project_id;
        let family = family.trim().to_ascii_lowercase();
        if !family_has_payouts(&family) {
            return Err(Error::BadRequest(format!("the family must be one of {}", PAYOUT_FAMILIES.join(", "))));
        }
        if let Some((_, address)) = hot::address_for_project(&self.app, project, &family).await? {
            return Err(Error::Conflict(format!("the project has a hot wallet for {family} already: {address}")));
        }
        if demo::is_demo(&self.app.store).await? {
            return Err(Error::BadRequest("the demo needs no hot wallet: its chains are simulated and have no fees".into()));
        }
        let label: String = label.trim().chars().take(80).collect();
        let secret = hot::generate_secret(&family)?;
        let address = hot::derive_address(&family, &secret, !self.app.config.mode.is_mainnet())?;
        let id = hot::store(&self.app, &family, if label.is_empty() { "Fees" } else { &label }, &address, &secret, None).await?;
        hot::assign(&self.app, project, &family, id).await?;
        let data = json!({ "family": family, "address": address });
        self.audit(None, "hot_wallet.generate", "hot_wallet", &id.to_string(), data.clone()).await?;
        self.audit(Some(project), "hot_wallet.assign", "hot_wallet", &id.to_string(), data).await?;
        let data = json!({ "hot_wallet_id": id, "project_id": project, "family": family, "address": address });
        Ok(print(json, &data, &format!("Hot wallet made. Send {} to {address}.", fee_coins(&family))))
    }

    // ---- webhooks ----------------------------------------------------------------

    async fn list_webhooks(&self, project: i64, limit: i64, json: bool) -> Result<String> {
        let project = self.project(project).await?.project_id;
        let lines: Vec<Value> = self
            .app
            .store
            .list_deliveries(project, Page::new(limit, 0))
            .await?
            .iter()
            .map(|d| {
                let waits = matches!(d.status.as_str(), "pending" | "failed");
                json!({
                    "created_at": d.created_at,
                    "event": d.event_type,
                    "status": d.status,
                    "attempts": d.attempt_count,
                    "http_status": d.last_status_code,
                    "error": d.last_error,
                    "next_try_at": waits.then_some(d.next_retry_at),
                    "url": d.url,
                })
            })
            .collect();
        if json {
            return Ok(Value::from(lines).to_string());
        }
        let row = |d: &Value| {
            let answer = match (&d["error"], &d["http_status"]) {
                (Value::String(e), _) => format!("\t{e}"),
                (_, Value::Number(code)) => format!("\tHTTP {code}"),
                _ => String::new(),
            };
            format!("{}\t{}\t{}\t{}{answer}", text(&d["created_at"]), text(&d["status"]), text(&d["event"]), text(&d["url"]))
        };
        Ok(lines.iter().map(row).collect::<Vec<_>>().join("\n"))
    }

    // ---- check -------------------------------------------------------------------

    async fn check(&self, a: CheckArgs) -> Result<String> {
        let app = &self.app;
        let mut server = Vec::new();
        if app.site.url().is_none() {
            let need = "The server has no public address. An admin sets it in the dashboard, under Server.";
            server.push(Todo { need: need.into(), command: None });
        }
        if app.store.user_count().await? == 0 {
            server.push(Todo::new("There is no root account. Give this link to the owner of the server.", "turmite setup-link"));
        }
        let projects = match a.project {
            Some(id) => vec![self.project(id).await?],
            None => app.store.list_projects().await?,
        };
        if projects.is_empty() {
            server.push(Todo::new("There is no project.", "turmite project create \"My shop\""));
        }

        let mut data = Vec::new();
        let mut out = vec![format!(
            "Turmite {}, {}, {}",
            env!("CARGO_PKG_VERSION"),
            app.config.mode.as_str(),
            app.site.url().as_deref().unwrap_or("no public address")
        )];
        out.extend(server.iter().map(Todo::text));
        for p in &projects {
            let (coins, todo) = self.check_project(p).await?;
            let accepts = if coins.is_empty() { "nothing yet".to_string() } else { coins.join(", ") };
            out.push(format!("\nProject {}, {}\nAccepts: {accepts}", p.project_id, p.name));
            out.extend(todo.iter().map(Todo::text));
            let todo: Vec<Value> = todo.iter().map(Todo::json).collect();
            data.push(json!({ "project_id": p.project_id, "name": p.name, "accepts": coins, "todo": todo }));
        }
        let data = json!({
            "version": env!("CARGO_PKG_VERSION"),
            "mode": app.config.mode.as_str(),
            "site_url": app.site.url(),
            "todo": server.iter().map(Todo::json).collect::<Vec<_>>(),
            "projects": data,
        });
        Ok(print(a.json, &data, &out.join("\n")))
    }

    /// The tickers that a project accepts now, and what it still needs.
    async fn check_project(&self, p: &ProjectRow) -> Result<(Vec<String>, Vec<Todo>)> {
        let app = &self.app;
        let id = p.project_id;
        let offered = payments::offered_asset_network_ids(app, Some(id)).await?;
        let assets = app.store.list_asset_networks().await?;
        let coins: Vec<_> = assets.iter().filter(|a| offered.contains(&a.asset_network_id)).collect();
        let view_keys = app.store.wallets_with_view_key(id).await?;
        let saved = app.store.project_wallets(id).await?;
        let nodes = app.store.list_nodes(None).await?;
        let drivers = app.drivers();

        let networks = self.networks().await?;
        let has_node = |n: &Network| nodes.iter().any(|x| x.network_id == n.network_id && x.is_enabled);
        let evm: Vec<&Network> = networks.iter().filter(|n| n.family == "evm").collect();

        let mut todo = Vec::new();
        for n in &networks {
            let ready = saved.iter().any(|w| w.network_id == n.network_id && w.is_enabled && has_wallet(n, w, &view_keys));
            if !ready || drivers.get(&n.chain).is_some() {
                continue;
            }
            if has_node(n) {
                todo.push(Todo::new(format!("No node of {} answers.", n.name), "turmite node list"));
            } else if n.family != "evm" {
                todo.push(Todo::new(format!("{} has a wallet and no node.", n.name), format!("turmite node add {} <URL>", n.chain)));
            } else if evm.first().is_some_and(|first| first.network_id == n.network_id) && !evm.iter().any(|n| has_node(n)) {
                // One wallet covers all of them, and a shop does not need every one.
                let names = evm.iter().map(|n| n.chain.as_str()).collect::<Vec<_>>().join(", ");
                let need = format!("The EVM wallet has no node. Add one for each network that the shop takes: {names}.");
                todo.push(Todo::new(need, "turmite node add <network> <URL>"));
            }
        }
        if coins.is_empty() && todo.is_empty() {
            let command = format!("turmite wallet set {id} <network> --address <address>");
            todo.push(Todo::new("The project has no wallet. A network needs a wallet and a node.", command));
        }
        let simulated = demo::is_demo(&app.store).await?;
        for family in PAYOUT_FAMILIES {
            // The deposits of TON and of the native coins of Tron and Solana pay their own fee.
            let needs = coins.iter().any(|c| c.network.family == family && (family == "evm" || (family != "ton" && !c.is_native())));
            if needs && !simulated && hot::address_for_project(app, id, family).await?.is_none() {
                let what = if family == "evm" { "EVM deposits".to_string() } else { format!("Tokens on {}", network_name(family)) };
                let need = format!("{what} stay at their addresses until the project has a hot wallet for the fees.");
                todo.push(Todo::new(need, format!("turmite hot-wallet create {id} {family}")));
            }
        }
        if !app.store.list_api_keys(id).await?.iter().any(|k| k.revoked_at.is_none()) {
            todo.push(Todo::new("The shop has no API key.", format!("turmite project api-key {id}")));
        }
        Ok((coins.iter().map(|c| c.ticker.clone()).collect(), todo))
    }

    // ---- helpers -----------------------------------------------------------------

    /// The networks that are on.
    async fn networks(&self) -> Result<Vec<Network>> {
        Ok(self.app.store.list_networks().await?.into_iter().filter(|n| n.is_enabled).collect())
    }

    async fn network(&self, name: &str) -> Result<Network> {
        let networks = self.networks().await?;
        let names: Vec<_> = networks.iter().map(|n| n.chain.as_str()).collect();
        let unknown = Error::BadRequest(format!("no network `{name}`; the networks are {}", names.join(", ")));
        let name = name.trim();
        networks.iter().find(|n| n.chain.eq_ignore_ascii_case(name) || n.code.eq_ignore_ascii_case(name)).cloned().ok_or(unknown)
    }

    async fn project(&self, id: i64) -> Result<ProjectRow> {
        self.app.store.project(id).await.map_err(|e| match e {
            Error::NotFound => Error::BadRequest(format!("no project has the ID {id}; see `turmite project list`")),
            e => e,
        })
    }

    async fn audit(&self, project: Option<i64>, action: &str, entity: &str, entity_id: &str, mut data: Value) -> Result<()> {
        data["via"] = json!("cli");
        self.app.store.insert_audit(None, project, "system", action, entity, Some(entity_id), &data, None).await
    }
}

/// True when the wallet of a project has what its network needs.
fn has_wallet(n: &Network, w: &ProjectWallet, view_keys: &[i64]) -> bool {
    match n.family.as_str() {
        "bitcoin" => w.xpub.is_some(),
        "monero" => view_keys.contains(&n.network_id),
        _ => w.address.is_some(),
    }
}

fn network_name(family: &str) -> &str {
    match family {
        "tron" => "Tron",
        "solana" => "Solana",
        "ton" => "TON",
        other => other,
    }
}

/// The coin that pays the fees of a family.
fn fee_coins(family: &str) -> &'static str {
    match family {
        "evm" => "ETH, POL or BNB, on each network that you use,",
        "tron" => "TRX",
        "solana" => "SOL",
        _ => "TON",
    }
}

fn shorten(s: &str) -> String {
    if s.len() <= 24 || !s.is_ascii() { s.to_string() } else { format!("{}…{}", &s[..12], &s[s.len() - 8..]) }
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or("-")
}

fn print(json: bool, value: &Value, text: &str) -> String {
    if json { value.to_string() } else { text.to_string() }
}

/// The value of an argument. `-` reads it from stdin, so a key does not stay in the shell history.
fn argument(value: String, stdin: &mut (dyn Read + Send)) -> Result<String> {
    if value != "-" {
        return Ok(value);
    }
    let mut line = String::new();
    stdin.take(8192).read_to_string(&mut line).map_err(|e| Error::BadRequest(format!("read stdin: {e}")))?;
    match line.trim() {
        "" => Err(Error::BadRequest("stdin is empty".into())),
        v => Ok(v.to_string()),
    }
}
