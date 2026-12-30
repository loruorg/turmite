---
title: Merchant API
seoTitle: 'Crypto payment API: keys, requests, endpoints'
description: Connect a shop to the merchant API with the base URL, the API key, the request format and the list of endpoints.
sidebarTitle: Merchant API
---

Your shop's server calls the merchant API to create payments and invoices, to read their status and to send payouts. The API keeps the paths, fields, statuses and IPN signature of the common hosted-gateway API.

This page has the rules that apply to every request. For the calls, see [Create payments and invoices](/docs/create-payments/) and [Payouts with the API](/docs/payouts-api/). The [API reference](/docs/api-reference/) has every field and schema.

## Base URL

The base URL is the public address of your server, from `TURMITE_SITE_URL` or **Server → Public address**. Every path starts with `/v1/`.

| Site URL | Example request |
|---|---|
| `https://pay.example.com` | `https://pay.example.com/v1/payment` |
| `https://example.com/pay` | `https://example.com/pay/v1/payment` |

The [checkout domain](/docs/projects/#give-a-project-a-checkout-domain) of a project serves the API too.

## Authentication

Send the API key of the project in the `x-api-key` header. A key starts with `tm_`. It belongs to one project and sees only the data of that project.

1. In the dashboard, select the project and open **API keys**.
2. Under **Create a key**, enter a label and a fresh two-factor code. Click **Create key**.
3. Copy the key. The dashboard shows it one time.
4. Test the key:

   ```bash
   curl -H "x-api-key: $TM_API_KEY" https://pay.example.com/v1/merchant/coins
   ```

The response lists the tickers of the project. A wrong key gets `401`.

You need the `project_admin` role to create a key. A `developer` can revoke one. Keep the key on your server. Do not put it in browser code or in a mobile app.

The payout endpoints that move funds also need a token from `POST /v1/auth`. See [Payouts with the API](/docs/payouts-api/).

## Requests and responses

- Send JSON with `Content-Type: application/json`. Turmite ignores fields that it does not know.
- Tickers are in lowercase, for example `btc` or `usdttrc20`. See [Tickers and networks](/docs/networks/).
- A request amount is a JSON number or a decimal string: `25` or `"25.00"`.
- A payment amount in a response is a JSON number. A whole amount is an integer (`25`). An amount below 0.00001 can have an exponent (`1e-6`).
- Invoice amounts, payout amounts and `estimated_amount` are decimal strings.
- A `POST` that creates an object answers `201`, also when a retry returns the object that exists.
- Timestamps are ISO 8601 in UTC, with milliseconds.
- One client IP address can send 600 requests per minute. Above that, the API answers `429`.

An error has this form. See [Errors](/docs/errors/).

```json
{"status": false, "statusCode": 400, "code": "INVALID_REQUEST_PARAMS", "message": "Currency `btc` is not enabled for this project. Add a Bitcoin wallet in the dashboard."}
```

## Endpoints

| Method | Path | Auth | Use |
|---|---|---|---|
| GET | `/v1/status` | none | Check that the API is up |
| GET | `/v1/currencies` | key optional | Tickers that the project accepts |
| GET | `/v1/full-currencies` | key optional | Details of each ticker |
| GET | `/v1/merchant/coins` | key | Tickers that the project accepts |
| GET | `/v1/min-amount` | none | Smallest payment for a ticker |
| GET | `/v1/estimate` | none | Convert a price to a ticker |
| POST | `/v1/payment` | key | [Create a payment](/docs/create-payments/#create-a-payment) |
| GET | `/v1/payment/{payment_id}` | key | Read one payment |
| GET | `/v1/payment` | key | [List payments](/docs/create-payments/#read-payments) |
| POST | `/v1/invoice` | key | [Create an invoice](/docs/create-payments/#create-an-invoice) |
| POST | `/v1/invoice-payment` | key | Create the payment of an invoice |
| GET | `/v1/balance` | key | Credited and pending amounts per ticker |
| POST | `/v1/auth` | none | Get a token for payouts |
| POST | `/v1/payout` | key and token | [Create a payout batch](/docs/payouts-api/) |
| POST | `/v1/payout/{batch_id}/verify` | key and token | Confirm a batch with a two-factor code |
| GET | `/v1/payout/{batch_id}` | key | Read one batch |
| GET | `/v1/payout` | key and token | List payouts |
| POST | `/v1/payout/validate-address` | key | Check a destination address |
| GET | `/v1/payout/fee` | key | Estimate the network fee |

Where the key is optional, Turmite answers for the project of the key. Without a key, it answers for the whole install.

## Currencies

A project accepts a ticker when all of these are true:

- The ticker and its network are on.
- The project has a wallet on that network.
- A node of the network is connected.

`GET /v1/currencies` and `GET /v1/merchant/coins` list these tickers. `GET /v1/full-currencies` lists every ticker that is on for the install. There, `enable` is true when the project accepts it, and `ticker` is the value for `pay_currency`.

## Rates

`price_currency` is a currency code that the rate source knows, for example `usd`, `eur` or `btc`.

- Turmite takes the price from CoinGecko and compares it with Coinbase.
- When CoinGecko fails or its price is older than 15 minutes, Turmite uses the Coinbase price.
- When the two prices differ by more than 10 %, Turmite gives no rate.
- Coinbase has no price for XMR and TRX. These depend on CoinGecko only.
- Turmite keeps a rate for 60 seconds. USDT and USDC count as 1 USD.

Without a rate, the request gets `503`. Try again after a minute.

When `price_currency` is the ticker or the symbol of `pay_currency`, for example `usdt` for `usdttrc20`, Turmite does not convert the price.

`GET /v1/estimate` converts a price at the current rate. It rounds up to the decimals of the ticker:

```bash
curl "https://pay.example.com/v1/estimate?amount=25&currency_from=usd&currency_to=btc"
```

```json
{"currency_from": "usd", "amount_from": 25, "currency_to": "btc", "estimated_amount": "0.00041235"}
```

`GET /v1/min-amount` gives the smallest payment for a ticker. `POST /v1/payment` refuses a smaller amount with `400`.

```bash
curl "https://pay.example.com/v1/min-amount?currency_from=btc&fiat_equivalent=usd"
```

## MCP

`POST /v1/mcp` is an MCP server with tools for these calls, for coding agents and assistants. It takes the same API key and has no payout tool. `tools/list` returns the tools, so the OpenAPI file does not have them. See [MCP server](/docs/agents/#mcp-server).

## The payment object

See [The payment object](/docs/payment-object/) for each field and its type.

## Next

- [Create payments and invoices](/docs/create-payments/)
- [Webhooks](/docs/webhooks/): learn about each status change.
