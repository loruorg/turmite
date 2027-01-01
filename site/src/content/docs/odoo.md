---
title: Odoo module
seoTitle: Odoo crypto payment provider, self-hosted
description: Install the Turmite payment provider for Odoo and take crypto for online orders, invoices and sales orders.
sidebarTitle: Odoo
---

The Odoo module adds Turmite as a payment provider. It works for eCommerce orders, for invoices and for sales orders in the customer portal. The customer pays on the Turmite checkout. A signed IPN updates the payment transaction in Odoo. The source is on [GitHub](https://github.com/turmitehq/turmite-odoo).

## Requirements

- Odoo 18, 19 or 20, Community or Enterprise.
- Odoo.sh or your own server. Odoo Online does not accept modules like this one.
- A Turmite server that Odoo can reach over `https`, and that can reach Odoo.
- An API key and the IPN secret of a Turmite project.

The module is tested with the official Odoo 18, 19 and 20 images. It needs no other Python package.

## Install

1. Download `payment_turmite` for your Odoo version from the [Odoo Apps Store](https://apps.odoo.com/apps/modules/20.0/payment_turmite) or from the [releases](https://github.com/turmitehq/turmite-odoo/releases), or clone the branch `18.0`, `19.0` or `20.0`.
2. Put the folder `payment_turmite` in your addons folder. On Odoo.sh, add the repository as a submodule.
3. In Odoo, turn on the developer mode, open **Apps** and click **Update Apps List**.
4. Find **Turmite Crypto Payments** and click **Activate**.

## Connect the module

1. In Turmite, create an API key for the project. See [Merchant API](/docs/merchant-api/#authentication).
2. Copy the project IPN secret. See [The secrets](/docs/webhooks/#the-secrets).
3. In Odoo, open the payment provider **Turmite**. The providers are in **Website** → **Configuration** → **Payments** (Odoo 20) or **Payment Providers** (Odoo 18 and 19). Without the Website app, open **Invoicing** → **Configuration** → **Online Payments** (Odoo 20) or **Payment Providers**.
4. Fill in the settings on the **Configuration** tab (Odoo 20) or the **Credentials** tab (Odoo 18 and 19).
5. In Odoo 20, turn on **Live**. In Odoo 18 and 19, set **State** to **Enabled**.
6. Make sure that the provider is **Published**, and save.

Customers see the payment method only when **Turmite URL**, **API Key** and **IPN Secret** are set.

| Setting | Value |
|---|---|
| Turmite URL | Your Turmite site URL, for example `https://pay.example.com`. It can have a path. It must start with `https://` or `http://` |
| API Key | The project API key (`tm_…`) |
| IPN Secret | The project IPN secret |

The name of the payment method at checkout is "Crypto". To change it, open the payment method from the provider. The text below it is **Help Message** on the **Messages** tab.

Each company in Odoo has its own provider with its own settings.

## How a payment works

1. The customer selects Turmite at checkout, on an invoice or on a sales order.
2. The module creates an invoice with `POST /v1/invoice`. It sends the reference of the payment transaction, for example `S00042-1`, as `order_id`, the amount and the currency of the transaction as the price, the IPN URL, and the payment status page of Odoo as `success_url` and `cancel_url`.
3. The module sends the customer to `invoice_url`.
4. The customer pays on the Turmite checkout.
5. Turmite sends a signed IPN to Odoo at each status change.
6. The module checks `x-turmite-timestamp` and `x-turmite-signature` and refuses a timestamp more than 300 seconds from its clock. Then it updates the transaction.
7. The "Return to {store}" button opens the payment status page. Odoo then shows the order, the invoice or a message that the payment is not confirmed yet.

The IPN URL is `https://shop.example.com/payment/turmite/webhook/<provider ID>`. You find it under **Deliveries** in Turmite.

- A repeated IPN changes nothing.
- When the price, the currency or the invoice of an IPN does not agree with the transaction, an unpaid transaction gets the state Error with a message. Odoo does not confirm the order.
- An IPN for a transaction that does not exist gets `404`, so Turmite retries it.
- An IPN for an older payment of the same transaction changes it only when it is `finished`.

## Transaction status mapping

| Turmite status | Payment transaction in Odoo |
|---|---|
| `waiting` | No change. The transaction stays Draft |
| `confirming`, `confirmed` | Pending |
| `partially_paid` | Pending. The message has the amount received |
| `finished` | Confirmed. Odoo confirms the sales order and books the payment on the invoice. A transaction that is already confirmed does not change |
| `expired` | Canceled, if the transaction is not confirmed. When the payment finishes later, the transaction becomes Confirmed |
| `refunded` | Odoo gets a refund transaction for the full amount. A transaction that was not confirmed becomes Canceled |
| `failed` | Canceled, if the transaction is not confirmed. Turmite does not set this status now |

The transaction shows the Turmite invoice, its status, the amount received and the `payment_id` as **Provider Reference**. Odoo writes each change in the notes of the sales order or invoice.

The module sends no funds. To refund a customer, send the funds with a [payout](/docs/payouts/) or from your wallet, then click [Mark as refunded](/docs/statuses/#change-a-payment-by-hand).

## Test the module

1. Connect Odoo to a Turmite install with `TURMITE_MODE=testnet`, or to one in [demo mode](/docs/quick-start/).
2. Place an order and pay with testnet coins.
3. Check that the transaction is Confirmed and that the order is a sales order.
4. In Turmite, open **Webhooks** and check the response code under **Deliveries**.

On mainnet, the IPN URL must be a public `https` URL. Turmite does not follow redirects, so the URL must answer directly. Odoo makes the URL from the address of the request, so set `proxy_mode` when Odoo runs behind a proxy.

## Troubleshooting

| Problem | Check |
|---|---|
| The transaction stays Draft | Open **Webhooks** in Turmite. Look at the response code of the IPN under **Deliveries** |
| The IPN gets `401` | The IPN secret in Odoo does not match Turmite, or the clock of the Odoo server is wrong |
| The IPN gets `404` | The transaction does not exist, or Odoo does not know the database from the host name. On a server with more than one database, set `dbfilter` |
| The IPN gets `301` or `302` | A proxy redirects the IPN URL. Set the system parameter `web.base.url` to the final URL |
| The payment does not start | Read the Odoo log. It has the status, the code and the message of Turmite. The URL or the API key is wrong, Odoo cannot reach the server, or Turmite has no rate for the currency |
| The payment method is not at checkout | The provider is not published, or a setting is missing. In developer mode, the checkout has an availability report |
| The checkout page has no coins | The project has no wallet with a connected node. See [A coin is not on the checkout](/docs/troubleshooting/#a-coin-is-not-on-the-checkout) |

## Next

- [Checkout theme](/docs/checkout-theme/): add your logo and colors.
- [Go-live checklist](/docs/go-live/)
