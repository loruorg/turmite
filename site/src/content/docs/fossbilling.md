---
title: FOSSBilling payment gateway
seoTitle: FOSSBilling crypto payment gateway, self-hosted
description: Install the Turmite payment adapter for FOSSBilling and connect it to your Turmite server.
sidebarTitle: FOSSBilling
---

The FOSSBilling adapter adds Turmite as a payment gateway. The client pays on the Turmite checkout. A signed IPN pays the invoice. The source is in [turmitehq/turmite-fossbilling](https://github.com/turmitehq/turmite-fossbilling).

## Requirements

- FOSSBilling 0.8.9 or later.
- PHP 8.3 or later.
- A Turmite server that FOSSBilling can reach over `https`.
- An API key and the IPN secret of a Turmite project.

The adapter is tested with FOSSBilling 0.8.9.

## Install

1. Download `turmite.zip` from the latest release on [GitHub](https://github.com/turmitehq/turmite-fossbilling/releases).
2. On your FOSSBilling server, make the folder `library/Payment/Adapter/Turmite` and unpack the zip into it.
3. In the admin area, open **System** → **Payment Gateways** and click **New Payment Gateway**.
4. Find **Turmite** in the list and click the install button.

The file `library/Payment/Adapter/Turmite/Turmite.php` must exist after step 2. To build the zip from source, run `./build.sh` in the repository. The script writes `dist/turmite.zip`.

## Connect the adapter

1. In Turmite, create an API key for the project. See [Merchant API](/docs/merchant-api/#authentication).
2. Copy the project IPN secret. See [The secrets](/docs/webhooks/#the-secrets).
3. In FOSSBilling, open **System** → **Payment Gateways** → **Turmite**.
4. Fill in the settings, turn on **Enabled** and click **Update Gateway**.

FOSSBilling enables the gateway only when **Turmite URL**, **API key** and **IPN secret** are set.

| Setting | Value |
|---|---|
| Payment Gateway Title | Name of the gateway for clients, for example "Crypto" |
| Accepted Currencies | The currencies of the invoices that clients can pay with it |
| Turmite URL | Your Turmite site URL, for example `https://pay.example.com`. It can have a path. It must start with `https://` or `http://` |
| API key | The project API key (`tm_…`). The page never shows a saved key. Leave the field empty to keep it |
| IPN secret | The project IPN secret. The page never shows it |
| Enable Test Mode | No effect. Use a Turmite server in testnet mode for tests |

## How an invoice is paid

1. The client selects the gateway in the order form or on an unpaid invoice.
2. The adapter creates a Turmite invoice with `POST /v1/invoice`. It sends the ID of the FOSSBilling invoice as `order_id`, `Invoice #<number>` as `order_description`, the total with tax and the invoice currency as the price, the IPN URL, `success_url` (the thank-you page) and `cancel_url` (the invoice).
3. The adapter sends the client to `invoice_url`. When the request fails, the client sees a message and can go back to the invoice.
4. The client pays on the Turmite checkout.
5. Turmite sends a signed IPN to FOSSBilling at each status change.
6. The adapter checks `x-turmite-timestamp` and `x-turmite-signature`. It refuses a timestamp more than 300 seconds from the time when the IPN arrived.
7. For a finished payment, the adapter adds the money to the balance of the client, and FOSSBilling pays the invoice from it.
8. The return button opens the thank-you page. It says that it can take some time until the invoice is paid.

The IPN URL is `https://billing.example.com/ipn.php?gateway_id=<ID>&invoice_id=<ID>`. The gateway page shows it as **IPN Callback URL**.

- The adapter ignores a repeated IPN for the same payment, status and amount.
- When the price, the currency or the Turmite invoice of an IPN does not agree with the invoice, the transaction gets the error 409 with the reason and the invoice gets a note. No money is added.
- An IPN for an invoice that does not exist gets `404`, so Turmite retries it.
- When a client opens the payment page again while the Turmite invoice is open, the adapter opens the same Turmite invoice.
- On PHP-FPM, FOSSBilling answers each IPN with `200` before it processes it. When the processing fails, the adapter tries again three times in the next minute.

**Invoices** → **Transactions** in the admin area has each finished, partial, expired and refunded payment with the amount received and the transaction hash.

## Renewals

Crypto has no automatic charge. FOSSBilling makes an invoice for each period and the client pays each one. The adapter does not support subscriptions.

## Status mapping

| Turmite status | FOSSBilling |
|---|---|
| `waiting`, `confirming`, `confirmed` | No change and no transaction |
| `partially_paid` | The invoice stays unpaid and gets a note. The client can open the payment page again and send the rest |
| `finished` | The transaction is processed with the Turmite payment ID. The invoice is paid and FOSSBilling activates the order |
| `expired` | The invoice stays unpaid, and the client can pay again |
| `refunded` | FOSSBilling refunds the invoice as you selected in the invoice settings: a credit note, a negative invoice or nothing. The invoice gets a note |
| `failed` | The same as `expired`. Turmite does not set this status now |

A payment can finish after it expired. See [Late payments](/docs/statuses/#late-payments). The adapter accepts it.

In these cases the money stays on the balance of the client and the invoice gets a note:

- The invoice was already paid. This can be a double payment.
- The invoice was canceled.
- The total of the invoice became larger than the payment.

## Test the adapter

1. Connect FOSSBilling to a Turmite install with `TURMITE_MODE=testnet`.
2. Order a product and pay with testnet coins.
3. Check that the invoice is paid and the order is active.
4. In Turmite, open **Webhooks** and check the response code under **Deliveries**.

On mainnet, the IPN URL must be a public `https` URL. Turmite does not follow redirects, so the URL must answer directly.

## Troubleshooting

| Problem | Check |
|---|---|
| Turmite is not in the list of new gateways | The path is `library/Payment/Adapter/Turmite/Turmite.php`, with the same upper case letters, and the web server can read it |
| FOSSBilling does not enable the gateway | The message names the setting that is missing or wrong |
| The payment page says that the crypto payment could not start | The Turmite URL or the API key is wrong, the server does not know the currency, or FOSSBilling cannot reach the server. Read the reason in the newest file in `data/log/billing` |
| The invoice stays unpaid | Open **Invoices** → **Transactions** and read the error of the newest transaction. In Turmite, open **Webhooks** and look at the IPN under **Deliveries** |
| The IPN gets `401` | The IPN secret in the gateway does not match Turmite, or the clock of the FOSSBilling server is wrong |
| The IPN gets `404` | The invoice does not exist |
| The IPN gets `301` or `302` | The server redirects the IPN URL. Correct the URL of FOSSBilling in `config.php` |
| The IPN gets `500`, or the transaction shows the error 500 | Read the reason in `data/log/billing`. Turmite sends the IPN again, but not when FOSSBilling runs on PHP-FPM. You can also click the process button of the transaction |
| The checkout page has no coins | The project has no wallet with a connected node. See [A coin is not on the checkout](/docs/troubleshooting/#a-coin-is-not-on-the-checkout) |

## Next

- [Checkout theme](/docs/checkout-theme/): add your logo and colors.
- [Go-live checklist](/docs/go-live/)
