---
title: PrestaShop module
seoTitle: PrestaShop crypto payment module, self-hosted
description: Install the Turmite payment module for PrestaShop 8 or 9 and connect it to your Turmite server.
sidebarTitle: PrestaShop
---

The PrestaShop module adds Turmite as a payment method in your shop. The customer pays on the Turmite checkout. A signed IPN updates the order. The source is in [turmitehq/turmite-prestashop](https://github.com/turmitehq/turmite-prestashop).

## Requirements

- PrestaShop 8 or 9.
- PHP 8.1 or later with the curl extension.
- A Turmite server that your shop can reach over `https`.
- An API key and the IPN secret of a Turmite project.

The module is tested with PrestaShop 8.2.9 and 9.2.2, with the Classic and Hummingbird themes. It supports multistore and uses no overrides.

## Install

1. Download `turmite.zip` from the latest release on [GitHub](https://github.com/turmitehq/turmite-prestashop/releases).
2. In the back office, open **Modules** → **Module Manager** → **Upload a module**.
3. Select the zip file.
4. Click **Configure**.

To build the zip from source, run `./build.sh` in the repository. The script writes `dist/turmite.zip`.

## Connect the module

1. In Turmite, create an API key for the project. See [Merchant API](/docs/merchant-api/#authentication).
2. Copy the project IPN secret. See [The secrets](/docs/webhooks/#the-secrets).
3. In PrestaShop, open **Modules** → **Module Manager**, find **Turmite crypto payments** and click **Configure**.
4. Fill in the settings and save.

Customers see the payment method only when **Turmite URL**, **API key** and **IPN secret** are set.

| Setting | Value |
|---|---|
| Turmite URL | Your Turmite site URL, for example `https://pay.example.com`. It can have a path. It must start with `https://` or `http://` |
| API key | The project API key (`tm_…`). The page never shows a saved key. Leave the field empty to keep it |
| IPN secret | The project IPN secret. The page never shows it |
| Title | Name of the payment method at checkout, for each language. The default is "Crypto" |
| Description | Text under the payment method at checkout, for each language |
| Order status on payment | The order status when the payment is `finished`. The list has the statuses that mark an order as paid. The default is Payment accepted |

In a multistore, select a shop at the top of the page before you save. The shop then has its own settings. A shop without its own settings uses those of all shops.

To limit the payment method to currencies, countries or customer groups, open **Payment** → **Preferences**.

## How an order is paid

1. The customer selects the payment method and places the order. The order gets the status **Waiting for crypto payment**.
2. The module creates an invoice with `POST /v1/invoice`. It sends the PrestaShop order ID as `order_id`, `Order #<order reference>` as `order_description`, the order total and the order currency as the price, the IPN URL, `success_url` (the order confirmation page) and `cancel_url` (a page that cancels the order and gives the customer the cart back).
3. The module sends the customer to `invoice_url`. When the invoice request fails, the order gets the status **Payment error**, and the customer returns to the checkout with the same cart.
4. The customer pays on the Turmite checkout.
5. Turmite sends a signed IPN to the shop at each status change.
6. The module checks `x-turmite-timestamp` and `x-turmite-signature`. It refuses a timestamp more than 300 seconds from its clock. Then it updates the order.
7. The return button opens the order confirmation page. While the payment is not confirmed, the page says so and has a link to the invoice. The order page of the customer has the same link.

The IPN URL is `https://shop.example.com/module/turmite/ipn`. With more than one language, it has a language code, for example `/en/module/turmite/ipn`. The settings page shows it.

- The module ignores a repeated IPN for the same payment, status and amount.
- When the price, the currency or the invoice of an IPN does not agree with the order, the module puts an unpaid order on hold and saves a note.
- An IPN for an order that does not exist in this shop gets `404`, so Turmite retries it.
- An IPN for an older payment of the same order changes the order only when it is `finished`, or when that payment paid the order and is now `refunded`.
- When products of one cart ship apart, PrestaShop makes more than one order. They share one invoice, and the module updates all of them.
- The IPN also works while the shop is in maintenance mode.

The order page in the back office has the card **Turmite payments** with the invoice, each payment update, the amount received and the transaction hash.

## Order status mapping

| Turmite status | PrestaShop order |
|---|---|
| `waiting`, `confirming`, `confirmed` | No change |
| `partially_paid` | Crypto payment on hold. A paid order does not change |
| `finished` | The status in **Order status on payment**. The payment is saved with the Turmite payment ID as the transaction ID. An order that is already paid only gets a note. The note warns of a double payment when another payment finished |
| `expired` | Canceled, if the order is still Waiting for crypto payment. PrestaShop returns the products to the stock |
| No payment. The customer goes back to the shop from the Turmite checkout | Canceled, if the order is still Waiting for crypto payment |
| `refunded` | Refunded, if this payment paid the order or the order is on hold. The module makes no credit slip |
| `failed` | Payment error, if the order is still Waiting for crypto payment. Turmite does not set this status now |

A payment can finish after the order was canceled. See [Late payments](/docs/statuses/#late-payments). The order then becomes paid, and PrestaShop takes the products from the stock again.

When a customer closes the Turmite checkout before they select a coin, there is no payment and no IPN. The order stays in **Waiting for crypto payment** until you cancel it.

## Test the module

1. Connect the shop to a Turmite install with `TURMITE_MODE=testnet`.
2. Place an order and pay with testnet coins.
3. Check that the order gets the status of **Order status on payment**, by default Payment accepted.
4. In Turmite, open **Webhooks** and check the response code under **Deliveries**.

On mainnet, the IPN URL must be a public `https` URL. Turmite does not follow redirects, so the URL must answer directly.

## Troubleshooting

| Problem | Check |
|---|---|
| The payment method is not at checkout | The URL, the key and the secret are set for this shop. **Payment** → **Preferences** allows the currency, the country and the customer group |
| The checkout says that the crypto payment could not start | The Turmite URL or the API key is wrong, the server does not know the currency, or the shop cannot reach the server. Read the reason in **Advanced Parameters** → **Logs** |
| The order stays in Waiting for crypto payment | Open **Webhooks** in Turmite. Look at the response code of the IPN under **Deliveries** |
| The IPN gets `401` | The IPN secret in the module does not match Turmite, or the clock of the shop is wrong |
| The IPN gets `404` | The order does not exist in this shop, or the module is off |
| The IPN gets `301` or `302` | The server redirects the IPN URL. Use the final URL in **Shop Parameters** → **Traffic & SEO**, for example with the right `www` prefix |
| The IPN gets `500` | Read the reason in **Advanced Parameters** → **Logs**. Turmite sends the IPN again |
| The checkout page has no coins | The project has no wallet with a connected node. See [A coin is not on the checkout](/docs/troubleshooting/#a-coin-is-not-on-the-checkout) |

## Next

- [Checkout theme](/docs/checkout-theme/): add your logo and colors.
- [Go-live checklist](/docs/go-live/)
