---
title: Paymenter extension
seoTitle: Paymenter crypto payment gateway, self-hosted
description: Install the Turmite gateway extension for Paymenter and connect it to your Turmite server.
sidebarTitle: Paymenter
---

The Paymenter extension adds Turmite as a gateway for your invoices. The customer pays on the Turmite checkout. A signed IPN adds the payment to the invoice. The source is in [turmitehq/turmite-paymenter](https://github.com/turmitehq/turmite-paymenter).

## Requirements

- Paymenter 1.6 or later.
- A Turmite server that Paymenter can reach over `https`.
- An API key and the IPN secret of a Turmite project.

The extension is tested with Paymenter 1.6.2.

## Install

1. Download `turmite.zip` from the latest release on [GitHub](https://github.com/turmitehq/turmite-paymenter/releases).
2. In the admin area, open **Extensions** → **Available Extensions** → **Ready to Install / Upload**.
3. Click **Upload Extension**, select the zip file and click **Submit**.

You can also copy the folder `Turmite` from the zip to `extensions/Gateways/` of your Paymenter. To build the zip from source, run `./build.sh` in the repository. The script writes `dist/turmite.zip`.

## Connect the extension

1. In Turmite, create an API key for the project. See [Merchant API](/docs/merchant-api/#authentication).
2. Copy the project IPN secret. See [The secrets](/docs/webhooks/#the-secrets).
3. In Paymenter, open **Gateways** and click **New gateway**.
4. Select **Turmite**, fill in the settings and click **Create**.

Customers see the payment method only when **Turmite URL**, **API key** and **IPN secret** are set.

| Setting | Value |
|---|---|
| Name | Name of the payment method on the invoice, for example "Crypto" |
| Turmite URL | Your Turmite site URL, for example `https://pay.example.com`. It can have a path. It must start with `https://` or `http://` |
| API key | The project API key (`tm_…`) |
| IPN secret | The project IPN secret |

Paymenter saves the URL, the key and the secret encrypted.

## How an invoice is paid

1. The customer opens the invoice, clicks **Pay Now** and selects the payment method. After an order, Paymenter opens this window by itself.
2. The extension creates a Turmite invoice with `POST /v1/invoice`. It sends the ID of the Paymenter invoice as `order_id`, `Invoice #<number>` as `order_description`, the open amount and the invoice currency as the price, the IPN URL, `success_url` and `cancel_url` (the page of the invoice).
3. The extension sends the customer to `invoice_url`. When the request fails, the customer sees an error message and can select a different payment method.
4. The customer pays on the Turmite checkout.
5. Turmite sends a signed IPN to Paymenter at each status change.
6. The extension checks `x-turmite-timestamp` and `x-turmite-signature`. It refuses a timestamp more than 300 seconds from its clock. Then it updates the transactions of the invoice.
7. The return button opens the page of the invoice. The page shows "Payment Processing" and changes to "Paid" when the payment is finished.

The IPN URL is `https://billing.example.com/extensions/turmite/ipn`. The gateway settings show it.

- The extension ignores a repeated IPN for the same payment, status and amount.
- When the price, the currency or the Turmite invoice of an IPN does not agree with the invoice, the extension adds no transaction and saves a note.
- An IPN for an invoice that does not exist gets `404`, so Turmite retries it.
- When a customer clicks **Pay Now** again while the Turmite invoice is open, the extension opens the same Turmite invoice.
- A part of the invoice can be paid with account credit. The Turmite invoice then has the open amount.

**Invoices** → **Turmite payments** in the admin area has each payment update with the amount received, the transaction hash and the notes. Staff see it with the permission to view invoice transactions.

## Renewals

Crypto has no automatic charge. Paymenter makes an invoice for each period and the customer pays each one. Turmite is not in the list of saved payment methods.

## Status mapping

| Turmite status | Paymenter |
|---|---|
| `waiting` | No change |
| `confirming`, `confirmed` | The invoice gets a transaction with the status Processing. Paymenter hides the **Pay Now** button for one day |
| `partially_paid` | The invoice stays pending and has no transaction. The customer can click **Pay Now** and send the rest |
| `finished` | The transaction gets the status Succeeded. Its ID is the Turmite payment ID. Paymenter marks the invoice as paid when nothing is open |
| `expired` | The invoice stays pending, and the customer can pay again. A transaction in progress gets the status Failed |
| `refunded` | Paymenter records the refund on the transaction and adds a credit note to the invoice |
| `failed` | The same as `expired`. Turmite does not set this status now |

A payment can finish after it expired. See [Late payments](/docs/statuses/#late-payments). The extension accepts it. When the invoice was canceled before that, the transaction is recorded and the invoice stays canceled. A second payment for a paid invoice is recorded too, with a note.

To refund a customer, send the money yourself and click **Mark as refunded** in Turmite. The refund button in Paymenter cannot send crypto.

## Test the extension

1. Connect Paymenter to a Turmite install with `TURMITE_MODE=testnet`.
2. Order a product and pay the invoice with testnet coins.
3. Check that the invoice is paid and the service is active.
4. In Turmite, open **Webhooks** and check the response code under **Deliveries**.

On mainnet, the IPN URL must be a public `https` URL. Turmite does not follow redirects, so the URL must answer directly.

## Troubleshooting

| Problem | Check |
|---|---|
| The payment method is not on the invoice | The URL, the key and the secret are set in the gateway |
| The invoice shows "The crypto payment could not start" | The Turmite URL or the API key is wrong, the server does not know the currency, or Paymenter cannot reach the server. Read the reason in the newest file in `storage/logs` |
| The invoice stays pending | Open **Webhooks** in Turmite. Look at the response code of the IPN under **Deliveries** |
| The IPN gets `401` | The IPN secret in the gateway does not match Turmite, or the clock of the Paymenter server is wrong |
| The IPN gets `404` | The invoice does not exist, or Paymenter has an old route cache. Run `php artisan optimize:clear` |
| The IPN gets `301` or `302` | The server redirects the IPN URL. Set the final URL in the Paymenter setting **App URL** |
| The IPN gets `500` | Read the reason in the newest file in `storage/logs`. Turmite sends the IPN again |
| The checkout page has no coins | The project has no wallet with a connected node. See [A coin is not on the checkout](/docs/troubleshooting/#a-coin-is-not-on-the-checkout) |

## Next

- [Checkout theme](/docs/checkout-theme/): add your logo and colors.
- [Go-live checklist](/docs/go-live/)
