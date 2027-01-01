---
title: WHMCS payment gateway
seoTitle: WHMCS crypto payment gateway, self-hosted
description: Install the Turmite gateway module for WHMCS and connect it to your Turmite server.
sidebarTitle: WHMCS
---

The WHMCS module adds Turmite as a payment gateway. The client pays on the Turmite checkout. A signed IPN pays the invoice. The source is in [turmitehq/turmite-whmcs](https://github.com/turmitehq/turmite-whmcs).

## Requirements

- WHMCS 8.13 or 9.1.
- PHP 8.1 or later.
- A Turmite server that WHMCS can reach over `https`.
- An API key and the IPN secret of a Turmite project.

The module is tested with WHMCS 8.13.9 and 9.1.3.

## Install

1. Download `turmite.zip` from the latest release on [GitHub](https://github.com/turmitehq/turmite-whmcs/releases).
2. Unpack the zip into the root folder of WHMCS.
3. In the admin area, open **Configuration** → **Apps & Integrations** and search for "Turmite".
4. Click the card, then click **Activate**.

The file `modules/gateways/turmite.php` must exist after step 2. To build the zip from source, run `./build.sh` in the repository. The script writes `dist/turmite.zip`.

## Connect the module

1. In Turmite, create an API key for the project. See [Merchant API](/docs/merchant-api/#authentication).
2. Copy the project IPN secret. See [The secrets](/docs/webhooks/#the-secrets).
3. In WHMCS, open **Configuration** → **System Settings** → **Payment Gateways**.
4. Fill in the settings of the gateway and click **Save Changes**.

WHMCS does not save a wrong URL or an empty key. Clients see the pay button only when **Turmite URL**, **API key** and **IPN secret** are set.

| Setting | Value |
|---|---|
| Show on Order Form | On. Clients can then select the gateway |
| Display Name | Name of the gateway for clients. The default is "Crypto" |
| Turmite URL | Your Turmite site URL, for example `https://pay.example.com`. It can have a path. It must start with `https://` or `http://` |
| API key | The project API key (`tm_…`). The page never shows a saved key |
| IPN secret | The project IPN secret. The page never shows it |
| Convert To For Processing | The currency of the Turmite invoice, if it must differ from the currency of the client. WHMCS converts with its own rate |

## How an invoice is paid

1. The client selects the gateway in the order form, or clicks the pay button on an unpaid invoice.
2. The module creates a Turmite invoice with `POST /v1/invoice`. It sends the ID of the WHMCS invoice as `order_id`, `Invoice #<number>` as `order_description`, the balance of the invoice and its currency as the price, the IPN URL, `success_url` and `cancel_url` (both are the WHMCS invoice).
3. The module sends the client to `invoice_url`. When the request fails, the client sees the message of WHMCS for a failed payment on the invoice.
4. The client pays on the Turmite checkout.
5. Turmite sends a signed IPN to WHMCS at each status change.
6. The module checks `x-turmite-timestamp` and `x-turmite-signature`. It refuses a timestamp more than 300 seconds from its clock.
7. For a finished payment, the module adds a transaction to the invoice. WHMCS then marks the invoice as paid and sets up the service, as you selected for the product.
8. The return button opens the WHMCS invoice. While the invoice is unpaid, the page says that a confirmation email follows when the payment is complete.

The IPN URL is `https://billing.example.com/modules/gateways/callback/turmite.php`. The module makes it from the **WHMCS System URL** in **General Settings**.

- The module ignores a repeated IPN for the same payment, status and amount.
- When the price, the currency or the Turmite invoice of an IPN does not agree with the WHMCS invoice, the invoice does not change. The gateway log gets an entry "Rejected" with the reason.
- An IPN for an invoice that does not exist gets `404`, so Turmite retries it.
- When a client clicks the pay button again while the Turmite invoice is open, the module opens the same Turmite invoice.
- When the balance of the WHMCS invoice changes, the next click makes a new Turmite invoice for the new balance.

**Billing** → **Gateway Log** has each update with the amount received and the transaction hash. The activity log has the payments that you must look at.

The module keeps its data in two tables of the WHMCS database: `mod_turmite_invoices` and `mod_turmite_payments`.

## Renewals

Crypto has no automatic charge. WHMCS makes an invoice for each period and the client pays each one. Clients can also pay an "Add Funds" invoice with crypto and use the credit balance for renewals.

## Status mapping

| Turmite status | WHMCS |
|---|---|
| `waiting`, `confirming`, `confirmed` | No change |
| `partially_paid` | The invoice stays unpaid. The client can click the pay button again and send the rest |
| `finished` | The invoice is paid. The transaction ID is the Turmite payment ID |
| `expired` | The invoice stays unpaid, and the client can pay again |
| `refunded` | The invoice is refunded and gets a refund transaction |
| `failed` | The same as `expired`. Turmite does not set this status now |

A payment can finish after it expired. See [Late payments](/docs/statuses/#late-payments). The module accepts it.

In these cases the money goes to the credit balance of the client, and the activity log gets an entry:

- The invoice was already paid. This can be a double payment.
- The invoice was canceled or refunded.

When you refund such a payment in Turmite, correct the credit balance of the client by hand.

## Test the module

1. Connect WHMCS to a Turmite install with `TURMITE_MODE=testnet`.
2. Order a product and pay with testnet coins.
3. Check that the invoice is paid.
4. In Turmite, open **Webhooks** and check the response code under **Deliveries**.

On mainnet, the IPN URL must be a public `https` URL. Turmite does not follow redirects, so the URL must answer directly.

## Troubleshooting

| Problem | Check |
|---|---|
| Turmite is not in Apps & Integrations | The file is `modules/gateways/turmite.php` below the root folder of WHMCS, and the web server can read it |
| The invoice has no pay button | The Turmite URL, the API key or the IPN secret is empty, or the invoice is not unpaid |
| The client sees "your payment attempt was not successful" | Open **Billing** → **Gateway Log** and read the entry "No Turmite invoice". The Turmite URL or the API key is wrong, the server does not know the currency, or WHMCS cannot reach the server |
| The invoice stays unpaid | In Turmite, open **Webhooks** and look at the response code of the IPN under **Deliveries** |
| The IPN gets `401` | The IPN secret in WHMCS does not match Turmite, or the clock of the WHMCS server is wrong |
| The IPN gets `404` | The invoice does not exist, or the WHMCS System URL points to another folder |
| The IPN gets `301` or `302` | The server redirects the IPN URL. Correct the WHMCS System URL in **General Settings** |
| The IPN gets `500` | Read the entry "Error" in the gateway log. Turmite sends the IPN again |
| The IPN gets `503` | The gateway is not active in WHMCS |
| The checkout page has no coins | The project has no wallet with a connected node. See [A coin is not on the checkout](/docs/troubleshooting/#a-coin-is-not-on-the-checkout) |

## Next

- [Checkout theme](/docs/checkout-theme/): add your logo and colors.
- [Go-live checklist](/docs/go-live/)
