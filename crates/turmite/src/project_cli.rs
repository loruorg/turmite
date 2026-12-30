//! `turmite project`: set up shops from the shell of the server.
//!
//! Each command prints its result on stdout and nothing else, so a script can pipe a key into a secret store.

use std::io::Read;

use clap::{Args, Subcommand};
use serde_json::{Value, json};

use crate::{
    branding,
    config::Config,
    crypto::Sealer,
    db::{BrandingUpdate, PgStore},
    error::{Error, Result},
    projects::{self, PaymentSettings},
    site::Site,
    theme::Theme,
};

#[derive(Subcommand)]
pub enum ProjectCommand {
    /// List the projects: ID, name, tickers it accepts and checkout domain.
    List {
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
    /// Make a project and print its ID.
    Create {
        /// Name of the shop. The checkout shows it.
        name: String,
        /// Copy the wallets and the hot wallets of this project ID.
        #[arg(long, value_name = "ID")]
        wallets_from: Option<i64>,
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
    /// Change settings of a project. A setting that you leave out stays as it is.
    Set(SetArgs),
    /// Save the checkout theme. Reads the JSON from stdin.
    Theme { id: i64 },
    /// Save the logo. Reads a PNG, JPEG or WebP image from stdin.
    Logo { id: i64 },
    /// Make an API key and print it. Turmite does not show it again.
    ApiKey {
        id: i64,
        /// Name of the key in the dashboard.
        #[arg(long, default_value = "API key")]
        label: String,
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
    /// Print the IPN secret, which signs the webhooks of the project.
    IpnSecret {
        id: i64,
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
}

/// An empty value removes an optional setting.
#[derive(Args)]
pub struct SetArgs {
    id: i64,
    #[arg(long)]
    name: Option<String>,
    /// Host name for the checkout of this project only, for example pay.example.com.
    #[arg(long, value_name = "HOST")]
    checkout_domain: Option<String>,
    /// Text on the payment page, at most 280 characters.
    #[arg(long)]
    message: Option<String>,
    #[arg(long, value_name = "EMAIL")]
    support_email: Option<String>,
    #[arg(long, value_name = "URL")]
    support_url: Option<String>,
    /// Where the customer goes after the payment when the invoice has no success_url.
    #[arg(long, value_name = "URL")]
    return_url: Option<String>,
    /// Hosts that a return URL can use, separated by commas. Empty: every host.
    #[arg(long, value_name = "HOSTS")]
    return_hosts: Option<String>,
    /// Name of the header with the compatible IPN signature.
    #[arg(long, value_name = "NAME")]
    signature_header: Option<String>,
    /// Minutes to pay after the customer chose a coin.
    #[arg(long, value_name = "MINUTES")]
    payment_window: Option<i32>,
    /// Minutes that an invoice link stays open.
    #[arg(long, value_name = "MINUTES")]
    invoice_window: Option<i32>,
}

pub async fn run(command: ProjectCommand) -> Result<()> {
    let config = Config::from_env()?;
    let store = PgStore::connect(&config.database_url).await?;
    let out = Cli { sealer: Sealer::new(&config.secret), config, store }.run(command, &mut std::io::stdin()).await?;
    println!("{out}");
    Ok(())
}

pub struct Cli {
    pub config: Config,
    pub store: PgStore,
    pub sealer: Sealer,
}

impl Cli {
    /// Run one command and return what it prints.
    pub async fn run(&self, command: ProjectCommand, stdin: &mut (dyn Read + Send)) -> Result<String> {
        match command {
            ProjectCommand::List { json } => self.list(json).await,
            ProjectCommand::Create { name, wallets_from, json } => {
                let id = projects::create(&self.store, &self.sealer, &name, wallets_from).await.map_err(no_project)?;
                let name = name.trim();
                self.audit(id, "project.create", "project", id, json!({ "name": name, "wallets_from": wallets_from })).await?;
                Ok(print(json, &json!({ "project_id": id, "name": name }), &id.to_string()))
            }
            ProjectCommand::Set(args) => self.set(args).await,
            ProjectCommand::Theme { id } => {
                self.store.project(id).await.map_err(no_project)?;
                let bytes = read(stdin, 64 * 1024)?;
                let theme = Theme::from_json(&String::from_utf8_lossy(&bytes))?;
                self.store.save_theme(id, &theme).await?;
                self.audit(id, "project.theme", "project", id, json!({ "theme": theme })).await?;
                Ok("Theme saved.".into())
            }
            ProjectCommand::Logo { id } => {
                self.store.project(id).await.map_err(no_project)?;
                let (png, hash) = branding::process_logo(&read(stdin, branding::MAX_LOGO_BYTES)?)?;
                self.store.set_logo(id, Some((&png, &hash)), None).await?;
                self.audit(id, "project.logo", "project", id, json!({ "hash": hash })).await?;
                Ok("Logo saved.".into())
            }
            ProjectCommand::ApiKey { id, label, json } => {
                self.store.project(id).await.map_err(no_project)?;
                let label: String = label.trim().chars().take(80).collect();
                let label = if label.is_empty() { "API key".to_string() } else { label };
                let (key, key_id) = self.store.create_api_key(id, &label, None).await?;
                self.audit(id, "api_key.create", "api_key", key_id, json!({ "label": label })).await?;
                Ok(print(json, &json!({ "project_id": id, "label": label, "api_key": key }), &key))
            }
            ProjectCommand::IpnSecret { id, json } => {
                let project = self.store.project(id).await.map_err(no_project)?;
                let secret = self.sealer.open_str("ipn_secret", &project.ipn_secret)?;
                self.audit(id, "project.ipn_secret_view", "project", id, json!({})).await?;
                Ok(print(json, &json!({ "project_id": id, "ipn_secret": secret.as_str() }), &secret))
            }
        }
    }

    async fn list(&self, json: bool) -> Result<String> {
        let assets = self.store.list_asset_networks().await?;
        let mut lines = Vec::new();
        for p in self.store.list_projects().await? {
            let on = self.store.enabled_asset_network_ids(p.project_id).await?;
            let tickers: Vec<&str> = assets.iter().filter(|a| on.contains(&a.asset_network_id)).map(|a| a.ticker.as_str()).collect();
            let domain = self.store.checkout_domain(p.project_id).await?;
            lines.push(json!({ "project_id": p.project_id, "name": p.name, "tickers": tickers, "checkout_domain": domain }));
        }
        if json {
            return Ok(Value::from(lines).to_string());
        }
        let text = |v: &Value| v.as_str().unwrap_or("-").to_string();
        let row = |p: &Value| {
            let tickers: Vec<String> = p["tickers"].as_array().into_iter().flatten().map(&text).collect();
            let tickers = if tickers.is_empty() { "-".into() } else { tickers.join(",") };
            format!("{}\t{}\t{tickers}\t{}", p["project_id"], text(&p["name"]), text(&p["checkout_domain"]))
        };
        Ok(lines.iter().map(row).collect::<Vec<_>>().join("\n"))
    }

    async fn set(&self, a: SetArgs) -> Result<String> {
        let project = self.store.project(a.id).await.map_err(no_project)?;
        let look = self.store.branding(a.id).await?;

        // Check every value before the first change.
        let name = projects::check_name(a.name.as_deref().unwrap_or(&project.name))?;
        let payment = PaymentSettings {
            signature_header: a.signature_header.unwrap_or(project.signature_header),
            payment_expiry: a.payment_window.unwrap_or(project.payment_expiry_minutes),
            invoice_expiry: a.invoice_window.unwrap_or(project.invoice_expiry_minutes),
        }
        .checked()?;
        let text = |new: Option<String>, old: Option<String>| match new {
            Some(v) => Some(v.trim().to_string()).filter(|v| !v.is_empty()),
            None => old,
        };
        let checkout = BrandingUpdate {
            message: text(a.message, look.message),
            support_email: text(a.support_email, look.support_email),
            support_url: text(a.support_url, look.support_url),
            return_url: text(a.return_url, look.return_url),
            return_hosts: match &a.return_hosts {
                Some(hosts) => branding::parse_hosts(hosts)?,
                None => look.return_hosts,
            },
        };
        projects::check_checkout(self.config.mode, &checkout)?;
        let domain = match &a.checkout_domain {
            Some(host) => {
                let site_host = Site::load(&self.config, &self.store).await?.host();
                projects::parse_checkout_domain(host, site_host.as_deref())?
            }
            None => look.checkout_domain.clone(),
        };

        // The domain can belong to another project, so it is first.
        if domain != look.checkout_domain {
            self.store.set_checkout_domain(a.id, domain.as_deref()).await?;
        }
        self.store.rename_project(a.id, name).await?;
        self.store.set_project_payment_settings(a.id, &payment.signature_header, payment.payment_expiry, payment.invoice_expiry).await?;
        self.store.save_branding(a.id, &checkout).await?;
        let data = json!({
            "name": name,
            "checkout_domain": domain,
            "signature_header": payment.signature_header,
            "payment_expiry": payment.payment_expiry,
            "invoice_expiry": payment.invoice_expiry,
            "return_url": checkout.return_url,
            "return_hosts": checkout.return_hosts,
        });
        self.audit(a.id, "project.settings", "project", a.id, data).await?;
        Ok("Settings saved.".into())
    }

    async fn audit(&self, project_id: i64, action: &str, entity: &str, entity_id: i64, mut data: Value) -> Result<()> {
        data["via"] = json!("cli");
        self.store.insert_audit(None, Some(project_id), "system", action, entity, Some(&entity_id.to_string()), &data, None).await
    }
}

fn print(json: bool, value: &Value, text: &str) -> String {
    if json { value.to_string() } else { text.to_string() }
}

fn no_project(e: Error) -> Error {
    match e {
        Error::NotFound => Error::BadRequest("no project has this ID; see `turmite project list`".into()),
        e => e,
    }
}

/// Read at most `max` bytes from stdin.
fn read(stdin: &mut (dyn Read + Send), max: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    stdin.take(max as u64 + 1).read_to_end(&mut bytes).map_err(|e| Error::BadRequest(format!("read stdin: {e}")))?;
    if bytes.is_empty() {
        return Err(Error::BadRequest("stdin is empty; send the file with `< file`".into()));
    }
    if bytes.len() > max {
        return Err(Error::BadRequest(format!("the input is larger than {} KB", max / 1024)));
    }
    Ok(bytes)
}
