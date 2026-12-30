---
title: The payment object
seoTitle: 'The crypto payment object: every field'
description: Each field of a payment in API responses and webhooks, with its type, its meaning and an example.
sidebarTitle: Payment object
---

The API and the webhooks send the same payment object. This is the response of `POST /v1/payment`:

```json
{
  "payment_id": "5524759814",
  "invoice_id": null,
  "payment_status": "waiting",
  "pay_address": "bc1qxy2kgdygjrsqtzq2n0yrf2493p83kkfjhx0wlh",
  "payin_extra_id": null,
  "price_amount": 25,
  "price_currency": "usd",
  "pay_amount": 0.00041235,
  "actually_paid": 0,
  "pay_currency": "btc",
  "order_id": "ORDER-1001",
  "order_description": "Order 1001",
  "purchase_id": "4709931082",
  "outcome_amount": null,
  "outcome_currency": "btc",
  "network": "btc",
  "network_precision": 8,
  "smart_contract": null,
  "payin_hash": null,
  "payout_hash": null,
  "payment_url": "https://pay.example.com/pay/Q7mX2pK9vT4nB8cR1sW6yZ3h",
  "created_at": "2026-10-23T12:00:00.000Z",
  "updated_at": "2026-10-23T12:00:00.000Z",
  "expiration_estimate_date": "2026-10-23T13:00:00.000Z",
  "parent_payment_id": null,
  "type": "crypto2crypto",
  "time_limit": null,
  "burning_percent": null,
  "payment_extra_ids": null,
  "amount_received": 0.00041235,
  "actually_paid_at_fiat": 0,
  "fee": {"currency": "btc", "depositFee": 0, "withdrawalFee": 0, "serviceFee": 0}
}
```

## Fields

| Field | Description |
|---|---|
| `payment_id` | ID of the payment |
| `invoice_id` | ID of the invoice as a number, or `null` |
| `payment_status` | Status. See [Payment statuses](/docs/statuses/) |
| `pay_address` | Deposit address for this payment |
| `payin_extra_id` | Always `null`. No network needs a deposit memo |
| `price_amount` | Price in `price_currency` |
| `price_currency` | Currency of the price |
| `pay_amount` | Amount the customer must send, in `pay_currency` |
| `actually_paid` | Amount of all deposits seen so far, confirmed or not |
| `pay_currency` | Ticker the customer pays with |
| `order_id` | Your order number |
| `order_description` | Your description |
| `purchase_id` | Your purchase reference, or a 10-digit number that Turmite makes |
| `outcome_amount` | Confirmed amount credited to the project, or `null` before the first credit. Sweep fees are not subtracted |
| `outcome_currency` | Same as `pay_currency` |
| `network` | Network code: `btc`, `xmr`, `eth`, `base`, `polygon`, `bsc`, `tron`, `sol` or `ton` |
| `network_precision` | Decimals of `pay_currency` |
| `smart_contract` | Token contract, or `null` for a native coin |
| `payin_hash` | Hash of the latest deposit transaction, or `null` |
| `payout_hash` | Hash of the latest sweep from the deposit address to your wallet, or `null`. Always `null` on Bitcoin and Monero |
| `payment_url` | Hosted payment page, `<site URL or checkout domain>/pay/<token>` |
| `created_at` | Time of creation |
| `updated_at` | Time of the last change |
| `expiration_estimate_date` | End of the payment window |
| `amount_received` | Amount the project gets in `outcome_currency`: `outcome_amount` after the first credit, `pay_amount` before it |
| `actually_paid_at_fiat` | `actually_paid` in `price_currency` at the rate of the payment. For a fixed `pay_amount`, the rate is `price_amount` / `pay_amount` |
| `fee` | `{currency, depositFee, withdrawalFee, serviceFee}`. Turmite takes no fee: `depositFee` and `serviceFee` are `0`. `withdrawalFee` is the network fee of the sweeps to your wallet |
| `type` | Always `crypto2crypto` |
| `parent_payment_id`, `time_limit`, `burning_percent`, `payment_extra_ids` | Always `null` |

The field names are those of the common hosted-gateway API. `network_precision`, `smart_contract`, `payin_hash`, `payout_hash` and `payment_url` are extra fields.

## Types of the two IDs

Clients of the common hosted-gateway API expect a different type in each place. Store both IDs as text.

| Response | `payment_id` | `purchase_id` |
|---|---|---|
| `POST /v1/payment`, `POST /v1/invoice-payment` | String | String |
| `GET /v1/payment/{payment_id}`, `GET /v1/payment` | Number | Number when it is a plain integer up to 2^53 - 1, else string |
| Webhooks | Number | String |

## Amounts

- Compare `actually_paid` with `pay_amount` to see how much arrived. A payment counts as paid from 99 % of `pay_amount`.
- `outcome_amount` changes when a deposit has its confirmations. Use it for your books.
- `fee.withdrawalFee` grows when Turmite sweeps the deposit. It is not part of `outcome_amount`.

Webhook bodies write small numbers in another way than API responses. See [Verify webhooks](/docs/verify-webhooks/#verify-the-compatible-signature).

## Next

- [Payment statuses](/docs/statuses/): each value of `payment_status`.
- [API reference](/docs/api-reference/): the schemas.
