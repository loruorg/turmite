//! The Solana watcher against a scripted node: transaction formats that a node shows only on request.
#![cfg(feature = "sol")]

use axum::{Json, routing::post};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use turmite::chains::{AssetContext, PaymentDriver, driver::WalletContext, sol::SolDriver};

const DEPOSIT: &str = "9WzDXwBbmkg8ZTbNMqUxvQRAyrZzDsGYdLVL9zYtAWWM";

/// `paid` = a payment of 1 SOL in format 1. `future` = a transaction in format 9.
async fn answer(Json(req): Json<Value>, listed: Value) -> Json<Value> {
    let p = &req["params"];
    let asked = p[1]["maxSupportedTransactionVersion"].as_u64().unwrap_or(0);
    let result = match req["method"].as_str().unwrap() {
        "getGenesisHash" => json!("5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d"),
        "getSlot" => json!(100),
        "getSignaturesForAddress" => listed,
        "getTransaction" if p[0] == "paid" && asked >= 1 => json!({
            "version": 1,
            "transaction": { "signatures": ["paid"], "message": { "accountKeys": ["payer", DEPOSIT, "11111111111111111111111111111111"],
                "header": { "numRequiredSignatures": 1 }, "transactionConfig": { "computeUnitLimit": 5000 }, "instructions": [] } },
            "meta": { "err": null, "preBalances": [5_000_000_000u64, 0, 1], "postBalances": [3_999_995_000u64, 1_000_000_000, 1] },
        }),
        _ => {
            let message = "Transaction version is not supported by the requesting client.";
            return Json(json!({ "jsonrpc": "2.0", "id": 1, "error": { "code": -32015, "message": message } }));
        }
    };
    Json(json!({ "jsonrpc": "2.0", "id": 1, "result": result }))
}

async fn driver(signatures: &[&str]) -> SolDriver {
    let listed: Value =
        signatures.iter().map(|s| json!({ "signature": s, "slot": 50, "err": null, "confirmationStatus": "finalized" })).collect();
    let app = axum::Router::new().route("/", post(move |body| answer(body, listed.clone())));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    SolDriver::connect(&url, None, false, 32).await.unwrap()
}

#[tokio::test]
async fn payments_in_every_transaction_format_count() {
    let (w, sol) = (WalletContext::default(), AssetContext::native(9));
    let seen = driver(&["paid"]).await.observe(&w, DEPOSIT, None, &sol).await.unwrap();
    assert_eq!((seen.len(), seen[0].amount, seen[0].confirmations), (1, Decimal::ONE, 32));
    // A transaction that the node cannot show does not hide the payment.
    let seen = driver(&["future", "paid"]).await.observe(&w, DEPOSIT, None, &sol).await.unwrap();
    assert_eq!((seen.len(), seen[0].txid.as_str()), (1, "paid"));
    // Alone, it is an error and not "nobody paid": the payment must not expire on it.
    assert!(driver(&["future"]).await.observe(&w, DEPOSIT, None, &sol).await.is_err());
}
