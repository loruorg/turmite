---
title: Webhooks
seoTitle: 'Crypto payment webhooks: events and retries'
description: Receive a signed HTTP request when a payment or a payout changes, and handle it safely.
sidebarTitle: Webhooks
---

Turmite sends an HTTP `POST` to your server when a payment or a payout changes. Your server checks the signature, updates the order and answers `200`.

## Set it up

1. Select the kind of webhook:

   | Kind | Where you set it | Body |
   |---|---|---|
   | Per-payment IPN | `ipn_callback_url` in `POST /v1/payment` or `POST /v1/invoice` | The [payment object](/docs/payment-object/) |
   | Per-payout IPN | `ipn_callback_url` in `POST /v1/payout` | The [payout object](/docs/payouts-api/#the-payout-object) |
   | Project endpoint | **Webhooks → Endpoint URL → Add endpoint** in the dashboard | An [envelope](#the-envelope) with the object in `data` |

   Use the per-payment IPN for one shop. Use a project endpoint to get the events of all payments and payouts of the project at one URL.

2. Copy the secret. See [The secrets](#the-secrets).
3. Write the handler. See [Verify webhooks](/docs/verify-webhooks/) for code in five languages.
4. Test it. For an endpoint, click **Send test** on the **Webhooks** page. For an IPN, pay a test payment on a testnet install or in [demo mode](/docs/quick-start/).
5. Look under **Deliveries** on the **Webhooks** page. The status must be **Delivered**.

On a mainnet install, the URL must be a public `https` URL that answers without a redirect. A testnet install also accepts `http` and private addresses.

## Events

| Event | Sent when |
|---|---|
| `payment.<status>` | A payment gets a new [status](/docs/statuses/). The first event is `payment.waiting`, when the payment is created |
| `payout.<status>` | A payout gets a new [status](/docs/statuses/#payout-statuses) |
| `test` | You click **Send test** |

Some events come more than one time for the same status:

- The per-payment IPN gets `payment.confirming` again at each new number of confirmations.
- After `finished`, a later deposit sends `payment.finished` again with the new `actually_paid`. When it has its confirmations, the event comes again with the new `outcome_amount`.
- A payment can return to an earlier status, for example when a deposit leaves the chain.

## The envelope

A project endpoint gets this body. The example shows three fields of `data`. A real event has the full object.

```json
{
  "event": "payment.finished",
  "delivery_id": "dK4rT8wQ2mN6xP1vB9cL5zH7",
  "created_at": 1792759268,
  "data": {
    "payment_id": 5524759814,
    "payment_status": "finished",
    "order_id": "ORDER-1001"
  }
}
```

`delivery_id` is the value of the `x-turmite-delivery` header. `created_at` is Unix time in seconds. A `test` event has `{"message": "Test event from Turmite."}` in `data`.

## Headers

| Header | Value |
|---|---|
| `content-type` | `application/json` |
| Signature header, default `x-turmite-sig` | Hex HMAC-SHA512 of the key-sorted JSON body. Key: the secret of the webhook. See [The secrets](#the-secrets) |
| `x-turmite-timestamp` | Unix time in seconds when Turmite signed this attempt |
| `x-turmite-signature` | `v1=` and the hex HMAC-SHA256 of `<timestamp>.<raw body>`. Key: the same secret |
| `x-turmite-event` | Event name, for example `payment.finished` |
| `x-turmite-delivery` | Delivery ID. Retries of one delivery use the same ID |
| `user-agent` | `turmite-webhook/1` |

To keep the header name of an existing integration, a project admin sets **IPN signature header** in **Settings → General**. The value does not change. The name has up to 64 letters, digits and hyphens. Turmite refuses other names that start with `x-turmite-`, and names that HTTP uses itself, for example `host` or `content-type`.

## The secrets

| Webhook | Secret | Where to get it |
|---|---|---|
| `ipn_callback_url` of a payment, an invoice or a payout | The IPN secret of the project | **Settings → General → IPN secret → Show secret**, with a fresh two-factor code |
| Project endpoint | The signing secret of that endpoint | Shown one time, when you add the endpoint |

Each secret has 48 hex characters. Keep it on your server. To change one, see [Rotate secrets](/docs/rotate-secrets/).

## Handle events safely

- Ship the order only on `finished`.
- Make the handler idempotent. The same delivery can come more than one time. Store `x-turmite-delivery` and ignore repeats.
- Do not depend on the order of deliveries. Use `payment_status` and `updated_at` from the body, and ignore a status that is older than the one you have.
- Check that `order_id`, `price_amount` and `price_currency` match your order.
- Take the event from the signed body. The headers `x-turmite-event` and `x-turmite-delivery` are not signed.
- Answer first, then do slow work such as emails.
- For a large order, read the payment again with `GET /v1/payment/{payment_id}` before you ship.

## Delivery and retries

A `2xx` answer means delivered. Any other answer, a redirect or no answer in 30 seconds is a failure.

| Kind | Attempts |
|---|---|
| Progress events | 3: now, then after 10 s and 60 s |
| Final events | 11: now, then after 10 s, 1 m, 5 m, 30 m, 1 h, 2 h, 4 h, 8 h, 24 h and 48 h |

| Final events | Progress events |
|---|---|
| `payment.finished`, `payment.refunded`, `payment.expired`, `payment.failed` | `payment.waiting`, `payment.confirming`, `payment.confirmed`, `payment.partially_paid` |
| `payout.sent`, `payout.failed`, `payout.rejected`, `payout.cancelled` | The other `payout.*` events, `payout.needs-review` included |
| | `test` |

After the last attempt, the status of the delivery is **Dead**. To send it again, open **Webhooks**, find it under **Deliveries** and click **Retry**. The page shows the last 50 deliveries.

## Next

- [Verify webhooks](/docs/verify-webhooks/)
- [Payment statuses](/docs/statuses/)
- [Webhook problems](/docs/troubleshooting/#webhooks)
