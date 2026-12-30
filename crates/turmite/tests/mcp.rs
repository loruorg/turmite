//! The MCP endpoint: both protocol eras, the tools against the merchant API, and what it refuses.

mod common;

use common::TestApp;
use serde_json::{Value, json};

const STATELESS: &str = "2026-07-28";

async fn send(t: &TestApp, headers: &[(&str, &str)], body: &Value) -> (u16, Value) {
    let mut request = t.client.post(t.url("/v1/mcp")).header("accept", "application/json, text/event-stream").json(body);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let response = request.send().await.unwrap();
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// Call a tool as a client of the older versions does. Returns whether it failed, and its answer.
async fn tool(t: &TestApp, key: &str, name: &str, arguments: Value) -> (bool, Value) {
    let body = json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": { "name": name, "arguments": arguments } });
    let (status, answer) = send(t, &[("x-api-key", key)], &body).await;
    assert_eq!((status, &answer["id"]), (200, &json!(7)), "{answer}");
    let result = &answer["result"];
    let text = result["content"][0]["text"].as_str().expect("text content");
    (result["isError"].as_bool().unwrap(), serde_json::from_str(text).unwrap())
}

#[tokio::test]
async fn a_client_with_a_handshake_connects() {
    let t = common::start(Default::default()).await;
    let hello = |version: &str| json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": version, "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } } });

    let (status, r) = send(&t, &[], &hello("2025-06-18")).await;
    assert_eq!((status, r["result"]["protocolVersion"].as_str()), (200, Some("2025-06-18")));
    assert_eq!(r["result"]["serverInfo"]["name"], "turmite");
    let (_, r) = send(&t, &[], &hello("1999-01-01")).await;
    assert_eq!(r["result"]["protocolVersion"], "2025-11-25", "an unknown version gets the newest one with a handshake");

    let (status, _) = send(&t, &[], &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).await;
    assert_eq!(status, 202);
    let (status, r) =
        send(&t, &[("mcp-protocol-version", "2025-06-18")], &json!({ "jsonrpc": "2.0", "id": "a", "method": "tools/list" })).await;
    assert_eq!((status, &r["id"]), (200, &json!("a")));
    let names: Vec<_> = r["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert!(names.contains(&"create_invoice") && !names.iter().any(|n| n.contains("payout")), "{names:?}");

    // There is no stream to open.
    assert_eq!(t.client.get(t.url("/v1/mcp")).send().await.unwrap().status(), 405);
}

#[tokio::test]
async fn a_stateless_client_needs_no_handshake() {
    let t = common::start(Default::default()).await;
    let (_, key) = t.project().await;
    let body = |method: &str, version: &str, name: Option<&str>| {
        let mut params =
            json!({ "_meta": { "io.modelcontextprotocol/protocolVersion": version, "io.modelcontextprotocol/clientCapabilities": {} } });
        if let Some(name) = name {
            params["name"] = json!(name);
            params["arguments"] = json!({});
        }
        json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })
    };

    let headers = [("mcp-protocol-version", STATELESS), ("mcp-method", "server/discover")];
    let (status, r) = send(&t, &headers, &body("server/discover", STATELESS, None)).await;
    assert_eq!(status, 200, "{r}");
    assert_eq!(r["result"]["supportedVersions"], json!([STATELESS]));
    assert_eq!(r["result"]["resultType"], "complete");
    assert!(r["result"]["ttlMs"].is_i64());

    let headers = [("mcp-protocol-version", STATELESS), ("mcp-method", "tools/call"), ("mcp-name", "list_coins"), ("x-api-key", &key)];
    let (status, r) = send(&t, &headers, &body("tools/call", STATELESS, Some("list_coins"))).await;
    assert_eq!((status, r["result"]["isError"].as_bool()), (200, Some(false)), "{r}");
    assert!(r["result"]["structuredContent"]["currencies"].as_array().unwrap().contains(&json!("btc")));

    // The headers and the body must say the same.
    let (status, r) = send(&t, &headers, &body("tools/call", STATELESS, Some("create_invoice"))).await;
    assert_eq!((status, r["error"]["code"].as_i64()), (400, Some(-32020)));
    let (status, r) = send(&t, &headers[..1], &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" })).await;
    assert_eq!((status, r["error"]["code"].as_i64()), (400, Some(-32020)));

    let headers = [("mcp-protocol-version", "2030-01-01"), ("mcp-method", "tools/list")];
    let (status, r) = send(&t, &headers, &body("tools/list", "2030-01-01", None)).await;
    assert_eq!((status, r["error"]["code"].as_i64()), (400, Some(-32022)));
    assert_eq!(r["error"]["data"]["supported"][0], STATELESS);

    let headers = [("mcp-protocol-version", STATELESS), ("mcp-method", "prompts/list")];
    let (status, r) = send(&t, &headers, &body("prompts/list", STATELESS, None)).await;
    assert_eq!((status, r["error"]["code"].as_i64()), (404, Some(-32601)));
}

#[tokio::test]
async fn the_tools_are_the_merchant_api() {
    let t = common::start(Default::default()).await;
    let (_, key) = t.project().await;

    let (failed, invoice) =
        tool(&t, &key, "create_invoice", json!({ "price_amount": 25, "price_currency": "usd", "order_id": "A-1" })).await;
    assert!(!failed, "{invoice}");
    assert!(invoice["invoice_url"].as_str().unwrap().contains("/i/"));

    let order =
        json!({ "price_amount": 100, "price_currency": "usd", "pay_currency": "btc", "order_id": "A&1 #2", "idempotency_key": "A-2" });
    let (_, payment) = tool(&t, &key, "create_payment", order.clone()).await;
    let id = common::pid(&payment);
    let (_, again) = tool(&t, &key, "create_payment", order).await;
    assert_eq!(common::pid(&again), id, "the same idempotency key gives the same payment");

    t.deposit(id, "0.001", 10).await;
    let (_, paid) = tool(&t, &key, "get_payment", json!({ "payment_id": id })).await;
    assert_eq!(paid["payment_status"], "finished");
    assert_eq!(paid, t.get(&format!("/v1/payment/{id}"), &key).await.1, "a tool answers as the API does");
    let (_, list) = tool(&t, &key, "list_payments", json!({ "order_id": "A&1 #2", "limit": 5 })).await;
    assert_eq!((list["total"].as_i64(), list["limit"].as_i64()), (Some(1), Some(5)));

    let (_, price) = tool(&t, &key, "estimate_price", json!({ "amount": 100, "currency_from": "usd", "currency_to": "btc" })).await;
    assert_eq!(price["estimated_amount"], "0.001");
    let (failed, _) = tool(&t, &key, "get_min_amount", json!({ "currency_from": "btc" })).await;
    assert!(!failed);
    let (_, balance) = tool(&t, &key, "get_balance", json!({})).await;
    assert_eq!(balance["btc"]["amount"], json!(0.001));

    // The errors of the API come back as the result of the tool, so the agent can read them.
    let (failed, e) = tool(&t, &key, "create_payment", json!({ "price_amount": 1, "price_currency": "usd", "pay_currency": "doge" })).await;
    assert!(failed && e["code"] == "INVALID_REQUEST_PARAMS", "{e}");
    let (failed, e) = tool(&t, &key, "get_payment", json!({})).await;
    assert!(failed && e["message"].as_str().unwrap().contains("required arguments"), "{e}");
}

#[tokio::test]
async fn it_needs_the_key_of_a_project() {
    let t = common::start(Default::default()).await;
    let (_, key) = t.project().await;
    let (_, other) = t.project().await;
    let (_, payment) = tool(&t, &key, "create_payment", json!({ "price_amount": 5, "price_currency": "usd", "pay_currency": "btc" })).await;
    let id = common::pid(&payment);

    let (failed, e) = tool(&t, &other, "get_payment", json!({ "payment_id": id })).await;
    assert!(failed && e["statusCode"] == 404, "a project does not see the payments of another one: {e}");
    let (failed, e) = tool(&t, "tm_wrong", "get_balance", json!({})).await;
    assert!(failed && e["statusCode"] == 401, "{e}");

    let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "list_coins" } });
    let (_, r) = send(&t, &[], &call).await;
    assert_eq!(r["result"]["isError"], true, "a tool without a key never answers for the whole server");
    let (_, r) = send(&t, &[("authorization", &format!("Bearer {key}"))], &call).await;
    assert_eq!(r["result"]["isError"], false);

    // A wrong key fails when the client connects.
    let list = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
    let (status, r) = send(&t, &[("x-api-key", "tm_wrong")], &list).await;
    assert_eq!(status, 401, "{r}");
    assert!(r["error"]["message"].as_str().unwrap().starts_with("Invalid API key."), "{r}");
    assert_eq!(send(&t, &[("x-api-key", &key)], &list).await.0, 200);

    // A path in an argument stays an argument.
    let (failed, _) = tool(&t, &key, "get_payment", json!({ "payment_id": format!("{id}/../../currencies") })).await;
    assert!(failed);

    let (status, _) = send(&t, &[("origin", "https://evil.example"), ("x-api-key", &key)], &call).await;
    assert_eq!(status, 403);
    let response = t.client.post(t.url("/v1/mcp")).header("content-type", "application/json").body("{").send().await.unwrap();
    assert_eq!(response.status(), 400);
    let (status, r) = send(&t, &[], &json!([call])).await;
    assert_eq!((status, r["error"]["code"].as_i64()), (400, Some(-32600)));
}
