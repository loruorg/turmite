//! Exchange rates. CoinGecko first, Coinbase as fallback and as a check, a 60-second cache.
//! One request to each source gives every asset in a currency, so the free limits hold for any
//! number of customers. Stablecoins count as 1 USD. When every source fails, or when the two
//! sources do not agree, quoting fails: a wrong price would charge the customer the wrong amount.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use async_trait::async_trait;
use rust_decimal::{Decimal, RoundingStrategy};

use crate::{
    chains::catalog::ASSETS,
    error::{Error, Result},
};

#[async_trait]
pub trait RateProvider: Send + Sync {
    /// Price of one unit of the asset (`coingecko_id`) in `vs_currency` (lower case).
    async fn price(&self, coingecko_id: &str, vs_currency: &str) -> Result<Decimal>;
}

/// Decimals of an amount that a customer must copy. The last one is worth at most 0.0001 of the price currency:
/// 0.0120701 ETH in place of 0.012070016325264131 ETH.
fn useful_decimals(price: Decimal, decimals: u32) -> u32 {
    let (mut step, mut n) = (price, 0);
    while n < decimals.min(8) && step > Decimal::new(1, 4) {
        step /= Decimal::TEN;
        n += 1;
    }
    n
}

/// Amount of the asset that is worth `amount` of `from_currency`, rounded up. The asset has `decimals`.
pub async fn estimate(
    provider: &dyn RateProvider,
    amount: Decimal,
    from_currency: &str,
    coingecko_id: &str,
    decimals: u32,
) -> Result<(Decimal, Decimal)> {
    let price = provider.price(coingecko_id, &from_currency.to_ascii_lowercase()).await?;
    if price <= Decimal::ZERO {
        return Err(Error::Rate(format!("no price for {coingecko_id}")));
    }
    let out = (amount / price).round_dp_with_strategy(useful_decimals(price, decimals), RoundingStrategy::AwayFromZero);
    Ok((out, price))
}

pub fn default_rate_provider() -> Arc<dyn RateProvider> {
    Arc::new(LiveRates::new())
}

fn is_stable(id: &str) -> bool {
    ASSETS.iter().any(|a| a.coingecko_id == id && a.is_stable)
}

/// How long prices are good for, and how long a failure is remembered.
const FRESH: Duration = Duration::from_secs(60);
const RETRY: Duration = Duration::from_secs(15);
/// An older CoinGecko price counts as missing.
const MAX_AGE_SECONDS: i64 = 15 * 60;
/// Largest difference between the two sources, as a part of the CoinGecko price.
const MAX_DIFFERENCE: Decimal = Decimal::from_parts(10, 0, 0, false, 2);
/// Currencies kept in the cache.
const MAX_CURRENCIES: usize = 200;

/// Price or error text of each asset (`coingecko_id`) in one currency.
type Prices = HashMap<&'static str, std::result::Result<Decimal, String>>;

pub struct LiveRates {
    client: reqwest::Client,
    coingecko: String,
    coinbase: String,
    cache: Mutex<HashMap<String, (Instant, Arc<Prices>)>>,
    /// One download at a time: the other callers wait for its result.
    download: tokio::sync::Mutex<()>,
}

impl LiveRates {
    pub fn new() -> Self {
        Self::with_bases("https://api.coingecko.com", "https://api.coinbase.com")
    }

    /// Other hosts, for tests.
    pub fn with_bases(coingecko: &str, coinbase: &str) -> Self {
        Self {
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(8))
                .user_agent(concat!("turmite/", env!("CARGO_PKG_VERSION")))
                .build()
                .expect("http client"),
            coingecko: coingecko.to_string(),
            coinbase: coinbase.to_string(),
            cache: Mutex::new(HashMap::new()),
            download: Default::default(),
        }
    }

    async fn get(&self, source: &str, url: String) -> std::result::Result<serde_json::Value, String> {
        let answer = self.client.get(url).send().await.and_then(|r| r.error_for_status());
        let text = |e: reqwest::Error| format!("{source}: {}", e.without_url());
        answer.map_err(text)?.json().await.map_err(text)
    }

    /// Every asset in `vs`, from both sources.
    async fn fetch(&self, vs: &str) -> Prices {
        let ids: Vec<&str> = ASSETS.iter().map(|a| a.coingecko_id).collect();
        let gecko = format!(
            "{}/api/v3/simple/price?ids={}&vs_currencies={vs}&precision=full&include_last_updated_at=true",
            self.coingecko,
            ids.join(",")
        );
        let base = format!("{}/v2/exchange-rates?currency={}", self.coinbase, vs.to_ascii_uppercase());
        let (gecko, base) = tokio::join!(self.get("coingecko", gecko), self.get("coinbase", base));
        let now = chrono::Utc::now().timestamp();
        ASSETS
            .iter()
            .map(|a| {
                let first = gecko.as_ref().map_err(Clone::clone).and_then(|b| coingecko_price(b, a.coingecko_id, vs, now));
                let second = base.as_ref().map_err(Clone::clone).and_then(|b| coinbase_price(b, a.symbol));
                (a.coingecko_id, agree(first, second))
            })
            .collect()
    }

    fn cached(&self, vs: &str) -> Option<Arc<Prices>> {
        let cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        let (at, prices) = cache.get(vs)?;
        let good_for = if prices.values().any(|p| p.is_ok()) { FRESH } else { RETRY };
        (at.elapsed() < good_for).then(|| prices.clone())
    }

    async fn prices(&self, vs: &str) -> Arc<Prices> {
        if let Some(p) = self.cached(vs) {
            return p;
        }
        let _one = self.download.lock().await;
        if let Some(p) = self.cached(vs) {
            return p;
        }
        let prices = Arc::new(self.fetch(vs).await);
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        if cache.len() >= MAX_CURRENCIES {
            cache.clear();
        }
        cache.insert(vs.to_string(), (Instant::now(), prices.clone()));
        prices
    }
}

impl Default for LiveRates {
    fn default() -> Self {
        Self::new()
    }
}

fn coingecko_price(body: &serde_json::Value, id: &str, vs: &str, now: i64) -> std::result::Result<Decimal, String> {
    let asset = body.get(id).ok_or_else(|| format!("coingecko: no {id}"))?;
    let price = asset.get(vs).and_then(parse_decimal).filter(|p| *p > Decimal::ZERO);
    let price = price.ok_or_else(|| format!("coingecko: no price for {id}/{vs}"))?;
    let updated = asset.get("last_updated_at").and_then(serde_json::Value::as_i64).unwrap_or(0);
    if now - updated > MAX_AGE_SECONDS {
        return Err(format!("coingecko: the price of {id} is old"));
    }
    Ok(price)
}

/// Coinbase gives units of the asset for one unit of the currency.
fn coinbase_price(body: &serde_json::Value, symbol: &str) -> std::result::Result<Decimal, String> {
    let units = body.pointer("/data/rates").and_then(|r| r.get(symbol)).and_then(parse_decimal).filter(|u| *u > Decimal::ZERO);
    units.and_then(|u| Decimal::ONE.checked_div(u)).ok_or_else(|| format!("coinbase: no price for {symbol}"))
}

/// The CoinGecko price, when Coinbase does not contradict it. One source is enough when the other has none.
fn agree(
    first: std::result::Result<Decimal, String>,
    second: std::result::Result<Decimal, String>,
) -> std::result::Result<Decimal, String> {
    match (first, second) {
        (Ok(a), Ok(b)) if (a - b).abs() > a * MAX_DIFFERENCE => Err(format!("coingecko says {a}, coinbase says {}", b.round_dp(8))),
        (Ok(a), _) => Ok(a),
        (Err(_), Ok(b)) => Ok(b),
        (Err(a), Err(b)) => Err(format!("{a}; {b}")),
    }
}

fn parse_decimal(v: &serde_json::Value) -> Option<Decimal> {
    match v {
        serde_json::Value::String(s) => s.parse().ok(),
        serde_json::Value::Number(n) => n.to_string().parse().ok().or_else(|| n.as_f64().and_then(|f| Decimal::try_from(f).ok())),
        _ => None,
    }
}

#[async_trait]
impl RateProvider for LiveRates {
    async fn price(&self, id: &str, vs: &str) -> Result<Decimal> {
        let vs = vs.to_ascii_lowercase();
        if is_stable(id) && vs == "usd" {
            return Ok(Decimal::ONE);
        }
        if vs.is_empty() || !vs.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err(Error::BadRequest("The price currency is not a currency code, such as `usd`.".into()));
        }
        match self.prices(&vs).await.get(id) {
            Some(Ok(p)) => Ok(*p),
            Some(Err(e)) => Err(Error::Rate(e.clone())),
            None => Err(Error::Rate(format!("no price source for {id}"))),
        }
    }
}

/// Fixed prices for tests and `--demo`.
#[derive(Clone, Default)]
pub struct FixedRateProvider {
    pub rates: HashMap<(String, String), Decimal>,
}

impl FixedRateProvider {
    pub fn with(mut self, coingecko_id: &str, vs: &str, price: Decimal) -> Self {
        self.rates.insert((coingecko_id.into(), vs.into()), price);
        self
    }

    /// Round prices for every catalog asset in USD and EUR.
    pub fn demo() -> Self {
        let usd: &[(&str, i64)] = &[
            ("bitcoin", 100_000),
            ("monero", 300),
            ("ethereum", 4_000),
            ("polygon-ecosystem-token", 1),
            ("binancecoin", 1_000),
            ("tron", 1),
            ("solana", 200),
            ("the-open-network", 3),
            ("usd-coin", 1),
            ("tether", 1),
        ];
        let mut p = Self::default();
        for (id, price) in usd {
            p = p.with(id, "usd", Decimal::from(*price)).with(id, "eur", Decimal::from(*price) * Decimal::new(92, 2));
        }
        p
    }
}

#[async_trait]
impl RateProvider for FixedRateProvider {
    async fn price(&self, id: &str, vs: &str) -> Result<Decimal> {
        if is_stable(id) && vs == "usd" && !self.rates.contains_key(&(id.to_string(), vs.to_string())) {
            return Ok(Decimal::ONE);
        }
        self.rates.get(&(id.to_string(), vs.to_string())).copied().ok_or_else(|| Error::Rate(format!("no fixed rate for {id}/{vs}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_amount_has_only_the_decimals_that_matter() {
        let d = |price: &str, decimals| useful_decimals(price.parse().unwrap(), decimals);
        assert_eq!(d("1574.15", 18), 8, "ETH");
        assert_eq!(d("0.0558", 18), 3, "POL");
        assert_eq!(d("0.28626", 6), 4, "TRX");
        assert_eq!(d("65000", 8), 8, "BTC keeps each satoshi");
        assert_eq!((d("1", 6), d("0.92", 18)), (4, 4), "USDT in USD and in EUR");
        assert_eq!(d("0.00001", 9), 0);
        assert_eq!(d("150", 2), 2, "never more than the asset has");
    }

    #[tokio::test]
    async fn estimate_rounds_up() {
        let p = FixedRateProvider::default().with("bitcoin", "usd", Decimal::from(30_000));
        let (amount, price) = estimate(&p, Decimal::from(10), "USD", "bitcoin", 8).await.unwrap();
        assert_eq!(price, Decimal::from(30_000));
        assert_eq!(amount, "0.00033334".parse::<Decimal>().unwrap());
    }

    fn d(s: &str) -> Decimal {
        s.parse().unwrap()
    }

    #[tokio::test]
    async fn a_price_currency_that_is_no_code_is_the_callers_mistake() {
        let live = LiveRates::with_bases("http://127.0.0.1:1", "http://127.0.0.1:1");
        for vs in ["", "usd'", "usd&precision=2", "http://127.0.0.1/"] {
            let e = live.price("bitcoin", vs).await.unwrap_err();
            assert!(matches!(e, Error::BadRequest(_)), "{vs}: {e}");
        }
    }

    #[test]
    fn bad_prices_are_refused() {
        let now = 1_800_000_000;
        let body = |price: serde_json::Value, age: i64| serde_json::json!({ "bitcoin": { "usd": price, "last_updated_at": now - age } });
        assert_eq!(coingecko_price(&body(serde_json::json!(65000.5), 60), "bitcoin", "usd", now), Ok(d("65000.5")));
        for bad in [serde_json::json!(0), serde_json::json!(-1), serde_json::json!(null)] {
            assert!(coingecko_price(&body(bad, 60), "bitcoin", "usd", now).is_err());
        }
        assert!(coingecko_price(&body(serde_json::json!(65000), 3600), "bitcoin", "usd", now).unwrap_err().contains("old"));
        assert!(coingecko_price(&serde_json::json!({}), "bitcoin", "usd", now).is_err());
        let rates = serde_json::json!({ "data": { "rates": { "BTC": "0.00002", "ETH": "0" } } });
        assert_eq!(coinbase_price(&rates, "BTC"), Ok(d("50000")));
        assert!(coinbase_price(&rates, "ETH").is_err());
        assert!(coinbase_price(&rates, "XMR").is_err());
    }

    #[test]
    fn sources_must_agree() {
        let none = || Err("no price".to_string());
        assert_eq!(agree(Ok(d("100")), Ok(d("109"))), Ok(d("100")));
        assert!(agree(Ok(d("1")), Ok(d("100"))).is_err(), "a price that is wrong by far");
        assert!(agree(Ok(d("100")), Ok(d("89"))).is_err());
        assert_eq!(agree(Ok(d("100")), none()), Ok(d("100")));
        assert_eq!(agree(none(), Ok(d("89"))), Ok(d("89")));
        assert!(agree(none(), none()).is_err());
    }

    /// Many customers, many coins: one request to each source per currency and minute.
    #[tokio::test]
    async fn one_request_for_all_assets() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let calls = Arc::new(AtomicUsize::new(0));
        let (a, b) = (calls.clone(), calls.clone());
        let app = axum::Router::new()
            .route(
                "/api/v3/simple/price",
                axum::routing::get(move || async move {
                    a.fetch_add(1, Ordering::SeqCst);
                    let now = chrono::Utc::now().timestamp();
                    axum::Json(serde_json::json!({
                        "bitcoin": { "eur": 60000, "last_updated_at": now },
                        "monero": { "eur": 150, "last_updated_at": now },
                        "tether": { "eur": 0.9, "last_updated_at": now },
                    }))
                }),
            )
            .route(
                "/v2/exchange-rates",
                axum::routing::get(move || async move {
                    b.fetch_add(1, Ordering::SeqCst);
                    axum::Json(serde_json::json!({ "data": { "rates": { "BTC": "0.0000166", "USDT": "0.01" } } }))
                }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let live = LiveRates::with_bases(&base, &base);
        let (btc, xmr, usdt, eth) = tokio::join!(
            live.price("bitcoin", "EUR"),
            live.price("monero", "eur"),
            live.price("tether", "eur"),
            live.price("ethereum", "eur")
        );
        assert_eq!(btc.unwrap(), d("60000"));
        assert_eq!(xmr.unwrap(), d("150"), "only one source has it");
        assert!(usdt.is_err(), "0.9 against 100");
        assert!(eth.is_err(), "no source has it");
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn stablecoin_is_one_usd() {
        let p = FixedRateProvider::default();
        assert_eq!(p.price("tether", "usd").await.unwrap(), Decimal::ONE);
        assert!(p.price("bitcoin", "usd").await.is_err());
    }
}
