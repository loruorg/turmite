//! `/v1/mcp`: the merchant API as MCP tools, for coding agents and assistants.
//!
//! Each tool is one request of the merchant API and goes through its routes, so a tool has the same checks,
//! answers and errors. There is no payout tool: no tool can send money.
//!
//! It speaks the stateless protocol (2026-07-28) and the older versions that start with `initialize`. Every
//! answer is one JSON object. There are no sessions and no streams.

use std::sync::LazyLock;

use axum::{
    Json, Router,
    body::{Body, Bytes, to_bytes},
    extract::State,
    http::{HeaderMap, Method, Request, StatusCode, header},
    response::{IntoResponse, Response},
    routing::post,
};
use serde_json::{Map, Value, json};
use tower::ServiceExt;

use super::{hosts, merchant};
use crate::{
    app::App,
    error::{self, Error, Result, WithoutHint},
};

const STATELESS: &str = "2026-07-28";
/// Versions with an `initialize` handshake, the newest first.
const HANDSHAKE: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const META_VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const META_SERVER: &str = "io.modelcontextprotocol/serverInfo";

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const INTERNAL_ERROR: i64 = -32603;
const HEADER_MISMATCH: i64 = -32020;
const UNSUPPORTED_VERSION: i64 = -32022;

/// Clients can keep the list of tools for an hour. It changes only with a new version of the server.
const CACHE_MS: i64 = 3_600_000;
const MAX_ANSWER: usize = 4 * 1024 * 1024;

const INSTRUCTIONS: &str = "The API key selects the project. Start with list_coins. create_invoice gives a checkout link that you send to \
    the customer. No tool can send money: a person makes payouts in the dashboard.";
const DOCS: &str = "Docs for coding agents: https://turmite.com/docs/agents.md";
/// The end of the description of `list_coins`.
const NO_COINS: &str = "Then run `turmite check` on the server.";

/// Who the server says it is: Turmite, or the shop on a checkout domain with its own brand.
struct Identity(Option<String>);

impl Identity {
    fn server_info(&self) -> Value {
        match &self.0 {
            // The protocol needs a version. The one of this program would name it.
            Some(shop) => json!({ "name": shop, "title": shop, "version": "1" }),
            None => {
                json!({ "name": "turmite", "title": "Turmite", "version": env!("CARGO_PKG_VERSION"), "websiteUrl": "https://turmite.com" })
            }
        }
    }

    fn instructions(&self) -> String {
        match &self.0 {
            Some(shop) => format!("Tools for the payments of {shop}. {INSTRUCTIONS}"),
            None => format!("Tools for the merchant API of this Turmite server. {INSTRUCTIONS} {DOCS}"),
        }
    }

    fn definition(&self, tool: &Tool) -> Value {
        let mut definition = tool.definition();
        if tool.name == "list_coins" && self.0.is_none() {
            definition["description"] = json!(format!("{} {NO_COINS}", tool.description));
        }
        definition
    }
}

pub fn routes() -> Router<App> {
    Router::new().route("/v1/mcp", post(handle))
}

struct Tool {
    name: &'static str,
    title: &'static str,
    description: &'static str,
    method: Method,
    /// A `{name}` part takes the argument with that name.
    path: &'static str,
    /// JSON Schema of the arguments.
    input: Value,
}

fn field(kind: &str, description: &str) -> Value {
    json!({ "type": kind, "description": description })
}

fn object(properties: Value, required: &[&str]) -> Value {
    json!({ "type": "object", "properties": properties, "required": required, "additionalProperties": false })
}

static TOOLS: LazyLock<Vec<Tool>> = LazyLock::new(|| {
    let ticker = "Lowercase ticker from list_coins, for example btc or usdttrc20";
    let order = json!({
        "price_amount": field("number", "Price in price_currency"),
        "price_currency": field("string", "Currency of the price, for example usd"),
        "pay_currency": field("string", ticker),
        "order_id": field("string", "Order number of the shop"),
        "order_description": field("string", "Text that the checkout shows"),
        "ipn_callback_url": field("string", "URL of the shop that gets a signed webhook at each status change"),
        "success_url": field("string", "Target of the return button after the payment"),
        "cancel_url": field("string", "Target of the return button after the payment expires"),
    });
    let mut payment = order.clone();
    payment["idempotency_key"] = field("string", "One value per order. The same value returns the first payment again");
    vec![
        Tool {
            name: "list_coins",
            title: "List coins",
            description: "Tickers that this project accepts now. An empty list means that no network has both a wallet and a connected \
                          node.",
            method: Method::GET,
            path: "/v1/currencies",
            input: object(json!({}), &[]),
        },
        Tool {
            name: "estimate_price",
            title: "Estimate a price",
            description: "Converts a price to a coin at the current rate.",
            method: Method::GET,
            path: "/v1/estimate",
            input: object(
                json!({
                    "amount": field("number", "Price"),
                    "currency_from": field("string", "Currency of the price, for example usd"),
                    "currency_to": field("string", ticker),
                }),
                &["amount", "currency_from", "currency_to"],
            ),
        },
        Tool {
            name: "get_min_amount",
            title: "Smallest payment",
            description: "The smallest payment that the server takes in a coin.",
            method: Method::GET,
            path: "/v1/min-amount",
            input: object(
                json!({
                    "currency_from": field("string", ticker),
                    "fiat_equivalent": field("string", "Also show the amount in this currency, for example usd"),
                }),
                &["currency_from"],
            ),
        },
        Tool {
            name: "create_invoice",
            title: "Create an invoice",
            description: "Creates an invoice and returns invoice_url, the checkout page where the customer selects a coin and pays. Use \
                          this when you are not sure between an invoice and a payment.",
            method: Method::POST,
            path: "/v1/invoice",
            input: object(order, &["price_amount", "price_currency"]),
        },
        Tool {
            name: "create_payment",
            title: "Create a payment",
            description: "Creates a payment in one coin and returns pay_address, pay_amount and payment_url.",
            method: Method::POST,
            path: "/v1/payment",
            input: object(payment, &["price_amount", "price_currency", "pay_currency"]),
        },
        Tool {
            name: "get_payment",
            title: "Read a payment",
            description: "One payment with its payment_status. The order is paid at the status finished.",
            method: Method::GET,
            path: "/v1/payment/{payment_id}",
            input: object(json!({ "payment_id": field("integer", "ID of the payment") }), &["payment_id"]),
        },
        Tool {
            name: "list_payments",
            title: "List payments",
            description: "Payments of the project, the newest first. Use invoiceId to find the payment of an invoice.",
            method: Method::GET,
            path: "/v1/payment",
            input: object(
                json!({
                    "limit": field("integer", "Payments per page, 1 to 500. Default 10"),
                    "page": field("integer", "Page number. The first page is 0"),
                    "payment_status": {
                        "type": "string",
                        "description": "Only payments with this status",
                        "enum": ["waiting", "confirming", "confirmed", "sending", "partially_paid", "finished", "failed", "refunded", "expired"],
                    },
                    "order_id": field("string", "Only payments of this order"),
                    "invoiceId": field("integer", "Only payments of this invoice"),
                    "dateFrom": field("string", "Earliest creation date, for example 2026-10-01"),
                    "dateTo": field("string", "Latest creation date"),
                }),
                &[],
            ),
        },
        Tool {
            name: "get_balance",
            title: "Totals per coin",
            description: "Credited and open amounts of the payments per coin. It is not the balance of a wallet.",
            method: Method::GET,
            path: "/v1/balance",
            input: object(json!({}), &[]),
        },
        Tool {
            name: "validate_address",
            title: "Check an address",
            description: "Checks that an address is valid for a coin.",
            method: Method::POST,
            path: "/v1/payout/validate-address",
            input: object(
                json!({ "currency": field("string", ticker), "address": field("string", "Address to check") }),
                &["currency", "address"],
            ),
        },
    ]
});

impl Tool {
    fn definition(&self) -> Value {
        let creates = matches!(self.name, "create_invoice" | "create_payment");
        json!({
            "name": self.name,
            "title": self.title,
            "description": self.description,
            "inputSchema": self.input,
            "annotations": { "readOnlyHint": !creates, "destructiveHint": false, "idempotentHint": !creates, "openWorldHint": true },
        })
    }

    /// The API request of a call.
    fn request(&self, arguments: &Map<String, Value>, api_key: Option<&str>) -> Result<Request<Body>> {
        let mut path = self.path.to_string();
        let mut rest = Map::new();
        for (name, value) in arguments.iter().filter(|(_, v)| !v.is_null()) {
            let part = format!("{{{name}}}");
            if path.contains(&part) {
                path = path.replace(&part, &url::form_urlencoded::byte_serialize(plain(value).as_bytes()).collect::<String>());
            } else {
                rest.insert(name.clone(), value.clone());
            }
        }
        if path.contains('{') {
            return Err(Error::BadRequest(format!("The tool {} needs all of its required arguments.", self.name)));
        }
        let mut request = Request::builder().method(&self.method);
        if let Some(key) = api_key {
            request = request.header("x-api-key", key);
        }
        let request = if self.method == Method::GET {
            let query = url::form_urlencoded::Serializer::new(String::new()).extend_pairs(rest.iter().map(|(k, v)| (k, plain(v)))).finish();
            request.uri(if query.is_empty() { path } else { format!("{path}?{query}") }).body(Body::empty())
        } else {
            request.uri(path).header(header::CONTENT_TYPE, "application/json").body(Body::from(Value::Object(rest).to_string()))
        };
        request.map_err(|_| Error::BadRequest("An argument has a character that the API does not accept.".into()))
    }
}

/// A JSON value as text, without the quotes of a string.
fn plain(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), str::to_string)
}

fn header_text<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name)?.to_str().ok().map(str::trim).filter(|v| !v.is_empty())
}

/// The API key: `x-api-key`, or `Authorization: Bearer` for clients that can only send a token.
fn api_key(headers: &HeaderMap) -> Option<&str> {
    header_text(headers, "x-api-key").or_else(|| {
        header_text(headers, "authorization")?.split_once(' ').filter(|(s, _)| s.eq_ignore_ascii_case("bearer")).map(|(_, t)| t)
    })
}

/// An error of the protocol, with the HTTP status of the answer.
struct RpcError {
    status: StatusCode,
    code: i64,
    message: String,
    data: Option<Value>,
}

fn rpc_error(status: StatusCode, code: i64, message: impl Into<String>) -> RpcError {
    RpcError { status, code, message: message.into(), data: None }
}

impl RpcError {
    fn answer(self, id: Value) -> Response {
        let mut error = json!({ "code": self.code, "message": self.message });
        if let Some(data) = self.data {
            error["data"] = data;
        }
        (self.status, Json(json!({ "jsonrpc": "2.0", "id": id, "error": error }))).into_response()
    }
}

/// True for a request of the stateless protocol. An error when its version or its headers are not right.
fn check_version(headers: &HeaderMap, method: &str, params: &Value) -> std::result::Result<bool, RpcError> {
    let supported = || std::iter::once(STATELESS).chain(HANDSHAKE).collect::<Vec<_>>();
    let unsupported = |version: &str| RpcError {
        data: Some(json!({ "supported": supported(), "requested": version })),
        ..rpc_error(StatusCode::BAD_REQUEST, UNSUPPORTED_VERSION, "Unsupported protocol version")
    };
    let in_header = header_text(headers, "mcp-protocol-version");
    let Some(version) = params["_meta"][META_VERSION].as_str() else {
        return match in_header {
            Some(STATELESS) => Err(rpc_error(
                StatusCode::BAD_REQUEST,
                HEADER_MISMATCH,
                format!("Version {STATELESS} needs the field `{META_VERSION}` in `params._meta`."),
            )),
            Some(v) if !HANDSHAKE.contains(&v) => Err(unsupported(v)),
            _ => Ok(false),
        };
    };
    let name = params["name"].as_str().filter(|_| method == "tools/call");
    for (header, sent, wanted) in [
        ("MCP-Protocol-Version", in_header, Some(version)),
        ("Mcp-Method", header_text(headers, "mcp-method"), Some(method)),
        ("Mcp-Name", header_text(headers, "mcp-name"), name),
    ] {
        if wanted.is_some() && sent != wanted {
            let message = format!("Header mismatch: {header} must have the same value as the request body.");
            return Err(rpc_error(StatusCode::BAD_REQUEST, HEADER_MISMATCH, message));
        }
    }
    if version == STATELESS { Ok(true) } else { Err(unsupported(version)) }
}

async fn handle(State(app): State<App>, headers: HeaderMap, body: Bytes) -> Response {
    // A web page must not reach this server through the browser of a person on its network.
    if headers.contains_key(header::ORIGIN) && !hosts::same_origin(&app, &headers) {
        return rpc_error(StatusCode::FORBIDDEN, INVALID_REQUEST, "Requests from another web page are refused.").answer(Value::Null);
    }
    let Ok(message) = serde_json::from_slice::<Value>(&body) else {
        return rpc_error(StatusCode::BAD_REQUEST, PARSE_ERROR, "The body is not JSON.").answer(Value::Null);
    };
    let Some(method) = message["method"].as_str() else {
        return rpc_error(StatusCode::BAD_REQUEST, INVALID_REQUEST, "Send one JSON-RPC request with a `method`.").answer(Value::Null);
    };
    let Some(id) = message.get("id").filter(|id| !id.is_null()).cloned() else {
        return StatusCode::ACCEPTED.into_response();
    };
    let shop = match hosts::own_brand(&app, &headers).await {
        Ok(brand) => Identity(brand.map(|b| b.name)),
        Err(e) => return rpc_error(e.status(), INTERNAL_ERROR, e.neutral_message()).answer(id),
    };
    let params = &message["params"];
    let stateless = match check_version(&headers, method, params) {
        Ok(stateless) => stateless,
        Err(e) => return e.answer(id),
    };
    // Without a key, a client can read the list of tools. A wrong key fails here and not at the first call.
    if method != "tools/call"
        && let Some(key) = api_key(&headers)
        && let Err(e) = app.store.verify_api_key(key).await
    {
        e.log();
        let message = if shop.0.is_some() { e.neutral_message() } else { e.public_message() };
        return rpc_error(e.status(), INVALID_REQUEST, message).answer(id);
    }
    match call(&app, &headers, &shop, method, params, stateless).await {
        Ok(mut result) => {
            if stateless {
                result["resultType"] = json!("complete");
                result["_meta"] = json!({ META_SERVER: shop.server_info() });
            }
            Json(json!({ "jsonrpc": "2.0", "id": id, "result": result })).into_response()
        }
        Err(e) => e.answer(id),
    }
}

async fn call(
    app: &App,
    headers: &HeaderMap,
    shop: &Identity,
    method: &str,
    params: &Value,
    stateless: bool,
) -> std::result::Result<Value, RpcError> {
    Ok(match method {
        "initialize" => {
            let asked = params["protocolVersion"].as_str().unwrap_or_default();
            let version = HANDSHAKE.into_iter().find(|v| *v == asked).unwrap_or(HANDSHAKE[0]);
            json!({
                "protocolVersion": version,
                "capabilities": { "tools": {} },
                "serverInfo": shop.server_info(),
                "instructions": shop.instructions(),
            })
        }
        "server/discover" => json!({
            "supportedVersions": [STATELESS],
            "capabilities": { "tools": {} },
            "instructions": shop.instructions(),
            "ttlMs": CACHE_MS,
            "cacheScope": "public",
        }),
        "ping" => json!({}),
        "tools/list" => {
            let mut result = json!({ "tools": TOOLS.iter().map(|t| shop.definition(t)).collect::<Vec<_>>() });
            if stateless {
                result["ttlMs"] = json!(CACHE_MS);
                result["cacheScope"] = json!("public");
            }
            result
        }
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            let Some(tool) = TOOLS.iter().find(|t| t.name == name) else {
                let names: Vec<_> = TOOLS.iter().map(|t| t.name).collect();
                let message = format!("There is no tool `{name}`. The tools are {}.", names.join(", "));
                return Err(rpc_error(StatusCode::OK, INVALID_PARAMS, message));
            };
            let none = Map::new();
            let (status, mut answer, without_hint) =
                run(app, tool, params["arguments"].as_object().unwrap_or(&none), api_key(headers)).await;
            if let Some(e) = without_hint.filter(|_| shop.0.is_some()) {
                answer = error::body(status, e.code, &e.message);
            }
            let mut result = json!({
                "content": [{ "type": "text", "text": answer.to_string() }],
                "isError": !status.is_success(),
            });
            if answer.is_object() {
                result["structuredContent"] = answer;
            }
            result
        }
        other => {
            // The older versions answer an unknown method with 200.
            let status = if stateless { StatusCode::NOT_FOUND } else { StatusCode::OK };
            return Err(rpc_error(status, METHOD_NOT_FOUND, format!("There is no method `{other}`. This server has tools only.")));
        }
    })
}

/// Send the request of a tool through the merchant API. Also returns an error without its hint, when it has one.
async fn run(app: &App, tool: &Tool, arguments: &Map<String, Value>, api_key: Option<&str>) -> (StatusCode, Value, Option<WithoutHint>) {
    let response = match tool.request(arguments, api_key) {
        // Some endpoints also answer without a key, for the whole server. A tool always works for one project.
        Ok(_) if api_key.is_none() => merchant::no_api_key().into_response(),
        Ok(request) => match merchant::routes().with_state(app.clone()).oneshot(request).await {
            Ok(response) => response,
            Err(never) => match never {},
        },
        Err(e) => e.into_response(),
    };
    let (parts, body) = response.into_parts();
    let body = to_bytes(body, MAX_ANSWER).await.unwrap_or_default();
    (parts.status, serde_json::from_slice(&body).unwrap_or(Value::Null), parts.extensions.get::<WithoutHint>().cloned())
}
