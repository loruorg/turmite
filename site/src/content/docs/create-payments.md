---
title: Create payments and invoices
seoTitle: Create crypto invoices and payments by API
description: Create an invoice for the hosted checkout or a payment for your own page, then read its status and your totals.
sidebarTitle: Payments and invoices
---

Turmite has two ways to take a payment.

| You want | Call | The customer sees |
|---|---|---|
| Turmite shows the checkout, and the customer selects the coin | [`POST /v1/invoice`](#create-an-invoice) | The invoice page, then the payment page |
| Your shop selects the coin and shows the address | [`POST /v1/payment`](#create-a-payment) | Your page, or the hosted payment page |

Use an invoice if you are not sure. The examples need an [API key](/docs/merchant-api/#authentication) in `TM_API_KEY`.

## Create an invoice

```bash
curl -X POST https://pay.example.com/v1/invoice \
  -H "x-api-key: $TM_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "price_amount": 25,
    "price_currency": "usd",
    "order_id": "ORDER-1001",
    "order_description": "Order 1001",
    "ipn_callback_url": "https://shop.example.com/turmite/ipn",
    "success_url": "https://shop.example.com/orders/1001",
    "cancel_url": "https://shop.example.com/cart"
  }'
```

The response is `201`:

```json
{
  "id": "4522625843",
  "token_id": "k3J9xQ2vT8mZ5wR1nB7cY4pL",
  "order_id": "ORDER-1001",
  "order_description": "Order 1001",
  "price_amount": "25",
  "price_currency": "usd",
  "pay_currency": null,
  "ipn_callback_url": "https://shop.example.com/turmite/ipn",
  "invoice_url": "https://pay.example.com/i/k3J9xQ2vT8mZ5wR1nB7cY4pL",
  "success_url": "https://shop.example.com/orders/1001",
  "cancel_url": "https://shop.example.com/cart",
  "created_at": "2026-10-23T12:00:00.000Z",
  "updated_at": "2026-10-23T12:00:00.000Z",
  "expiration_estimate_date": "2026-10-24T12:00:00.000Z"
}
```

Send the customer to `invoice_url` and save `id` with the order. The customer selects a coin, and Turmite creates the payment.

| Field | Required | Description |
|---|---|---|
| `price_amount` | yes | Price in `price_currency`. More than 0 |
| `price_currency` | yes | Currency of the price, for example `usd` |
| `pay_currency` | no | A ticker. Set it to skip the coin selection |
| `order_id` | no | Your order number, up to 255 characters |
| `order_description` | no | Text that the checkout shows, up to 1000 characters |
| `ipn_callback_url` | no | URL that receives the webhooks of the payment |
| `success_url` | no | Target of the return button after payment |
| `cancel_url` | no | Target of the return button after the payment expires |

The payment copies the order fields and the URLs of the invoice.

An invoice stays open for 24 hours. Change this in **Settings → General → Invoice window (minutes)**, from 5 to 43200. `expiration_estimate_date` is the end.

### URL rules

- The three URLs must use `https` and have no user name or password. A testnet install also accepts `http`.
- With **Allowed return hosts** in **Settings → Checkout**, `success_url` and `cancel_url` must use one of these hosts.

### Select the coin in your shop

`POST /v1/invoice-payment` creates the payment of an invoice in a ticker that you give:

```bash
curl -X POST https://pay.example.com/v1/invoice-payment \
  -H "x-api-key: $TM_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"iid": "4522625843", "pay_currency": "usdttrc20"}'
```

`iid` is the `id` of the invoice. An invoice takes money one time:

- When its payment is finished or has funds, the response is that payment, also if you ask for another ticker.
- When it has an open payment in the same ticker, the response is that payment.
- When the invoice is expired and has no funds, the response is `400`.

Compare `pay_currency` in the response with the ticker that you sent before you show the address.

## Create a payment

```bash
curl -X POST https://pay.example.com/v1/payment \
  -H "x-api-key: $TM_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "price_amount": 25,
    "price_currency": "usd",
    "pay_currency": "btc",
    "order_id": "ORDER-1001",
    "order_description": "Order 1001",
    "ipn_callback_url": "https://shop.example.com/turmite/ipn",
    "idempotency_key": "ORDER-1001"
  }'
```

The response is `201` with a [payment object](/docs/payment-object/) in the status `waiting`. Show `pay_address` and `pay_amount` on your page, or send the customer to `payment_url`. Save `payment_id` with the order.

`POST /v1/payment` takes the fields of an invoice, with `pay_currency` required, and these:

| Field | Required | Description |
|---|---|---|
| `pay_currency` | yes | Ticker that the customer pays with. The project must accept it |
| `pay_amount` | no | A fixed amount in `pay_currency`. Without it, Turmite converts the price at the current rate |
| `purchase_id` | no | Your purchase reference, up to 255 characters. Without it, Turmite makes a 10-digit number |
| `idempotency_key` | no | Up to 255 characters. You can send it in the `Idempotency-Key` header instead |

Send an `idempotency_key` with each request, one key per order. After a timeout, send the same request again: Turmite returns the first payment, even when other fields are different.

The customer has 60 minutes to pay. Change this in **Settings → General → Payment window (minutes)**, from 5 to 10080.

A `503` with `Retry-After: 30` means that no node is connected or that no deposit address is free. Send the request again after 30 seconds.

## Read payments

`GET /v1/payment/{payment_id}` returns one payment. A payment of another project gets `404`.

```bash
curl -H "x-api-key: $TM_API_KEY" https://pay.example.com/v1/payment/5524759814
```

`GET /v1/payment` returns one page of payments in `data`, with `limit`, `page`, `pagesCount` and `total`.

| Parameter | Description |
|---|---|
| `limit` | Payments per page, 1 to 500. Default 10 |
| `page` | Page number. The first page is 0 |
| `sortBy` | Default `created_at`. The [API reference](/docs/api-reference/#listpayments) lists the fields |
| `orderBy` | `asc` or `desc`. Default `desc` |
| `dateFrom`, `dateTo` | Range of `created_at`. A date (`2026-10-01`) or a date-time (`2026-10-31T23:59:59Z`). A date in `dateTo` includes the full day |
| `payment_status`, `order_id`, `invoiceId` | Only payments with this value |

```bash
curl -H "x-api-key: $TM_API_KEY" "https://pay.example.com/v1/payment?limit=50&payment_status=finished"
```

Use [webhooks](/docs/webhooks/) to learn about changes. Use these calls to check a payment again or to reconcile.

## Read your totals

`GET /v1/balance` returns two amounts for each ticker that has payments:

```json
{"btc": {"amount": 0.0153, "pendingAmount": 0.0012}, "usdttrc20": {"amount": 1250.5, "pendingAmount": 0}}
```

| Field | Value |
|---|---|
| `amount` | Sum of the credited amounts, without refunded payments |
| `pendingAmount` | Amount still due on open payments |

This is a total of payments. It is not the balance of a wallet, and payouts do not decrease it.

## Next

- [Webhooks](/docs/webhooks/): mark the order as paid.
- [Payment statuses](/docs/statuses/): what to do for each status.
- [Checkout](/docs/checkout/): what the customer sees.
- [Accept USDC payments on Base](https://blog.turmite.com/accept-usdc-payments-base): one address per invoice, step by step.
