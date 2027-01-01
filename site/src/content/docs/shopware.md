---
title: Shopware plugin
seoTitle: Shopware 6 crypto payment plugin, self-hosted
description: Install the Turmite payment plugin for Shopware 6 and connect it to your Turmite server.
sidebarTitle: Shopware
---

The Shopware plugin adds Turmite as a payment method in your shop. The customer pays on the Turmite checkout. A signed IPN updates the payment status of the order. The source is in [turmitehq/turmite-shopware](https://github.com/turmitehq/turmite-shopware).

## Requirements

- Shopware 6.6.5 or later, or Shopware 6.7.
- PHP 8.2 or later.
- A Turmite server that your shop can reach over `https`.
- An API key and the IPN secret of a Turmite project.

The plugin is tested with Shopware 6.6.5.1, 6.6.10.34, 6.7.0.1 and 6.7.17.1. It works with the Storefront and with the Store API of a headless shop. Shopware cloud shops (SaaS) cannot install plugins.

## Install

1. Download `TurmitePayment.zip` from the latest release on [GitHub](https://github.com/turmitehq/turmite-shopware/releases).
2. In the administration, open **Extensions** → **My extensions** → **Upload extension** and select the zip file.
3. Click **Install**, then activate the extension.

With Composer, run this in the folder of your shop:

```bash
composer require turmite/shopware-payment
bin/console plugin:refresh
bin/console plugin:install --activate TurmitePayment
bin/console cache:clear
```

## Connect the plugin

1. In Turmite, create an API key for the project. See [Merchant API](/docs/merchant-api/#authentication).
2. Copy the project IPN secret. See [The secrets](/docs/webhooks/#the-secrets).
3. In the administration, open **Extensions** → **My extensions**, click **…** next to Turmite, and select **Configure**.
4. Fill in the settings and click **Test the connection**. Then save.
5. Open your sales channel and add **Crypto** under **Payment methods**.

Customers see the payment method only when all three settings are set. To use other values in one sales channel, select it at the top of the settings page.

| Setting | Value |
|---|---|
| Turmite URL | Your Turmite site URL, for example `https://pay.example.com`. It can have a path |
| API key | The project API key (`tm_…`) |
| IPN secret | The project IPN secret |

The test checks the URL and the API key. It does not check the IPN secret.

To change the name, the description, the logo or the availability rule of the payment method, open **Settings** → **Payment methods** → **Crypto**.

## How an order is paid

1. The customer selects Crypto at checkout and places the order.
2. The plugin creates an invoice with `POST /v1/invoice`. It sends the order number as `order_id`, `Order #<order number>` as `order_description`, the total and the currency of the order as the price, the IPN URL, and the return URL of Shopware as `success_url` and `cancel_url`.
3. Shopware sends the customer to `invoice_url`. When the invoice request fails, the customer can select another payment method for the order.
4. The customer pays on the Turmite checkout.
5. Turmite sends a signed IPN to the shop at each status change.
6. The plugin checks `x-turmite-timestamp` and `x-turmite-signature`. It refuses a timestamp more than 300 seconds from its clock. Then it updates the payment status.
7. The return button opens the finish page of the order. While the payment is not confirmed, the page says so and has a link to the invoice.

The IPN URL is `https://shop.example.com/store-api/turmite/ipn/<transaction ID>`. The plugin sends it with each invoice, so you do not enter it in Turmite.

- The plugin ignores a repeated IPN for the same payment and status.
- When the price, the currency or the invoice of an IPN does not agree with the order, the payment status becomes Unconfirmed. A note in the order tells why.
- An IPN for an order that does not exist gets `404`, so Turmite retries it.
- An IPN for an older payment of the same order changes the status only when it is `finished`.
- A customer can start the payment again. The plugin keeps each invoice of the order and accepts a payment of each one.

The order in the administration has the custom fields **Turmite** with the invoice ID, the payment ID, the status, the amount received, the last transaction and the note.

## Payment status mapping

| Turmite status | Shopware payment status |
|---|---|
| `waiting` | Open |
| `confirming`, `confirmed` | In progress |
| `partially_paid` | Paid (partially) |
| `finished` | Paid. If the order already has another paid payment, a note warns of a double payment |
| `expired` | Cancelled. A payment with the status Paid does not change |
| `refunded` | Refunded |
| `failed` | Failed. Turmite does not set this status now |

The plugin does not change the status of the order or of the delivery. To do that, or to send an email when the payment arrives, use **Settings** → **Flow Builder** with the trigger **Order** → **Payment** → **Status** → **Paid**.

A payment can finish after its status became Cancelled. See [Late payments](/docs/statuses/#late-payments). The status then becomes Paid.

## Headless shops

Use the Store API as for each payment method with a redirect. Place the order with `POST /store-api/checkout/order`, then call `POST /store-api/handle-payment`:

```json
{
  "orderId": "0190a0f2c4a57d3e8c1b2a3f4d5e6f70",
  "finishUrl": "https://shop.example.com/thanks",
  "errorUrl": "https://shop.example.com/payment-failed"
}
```

`redirectUrl` in the response is the invoice page. Send the customer there.

## Test the plugin

1. Connect the shop to a Turmite install with `TURMITE_MODE=testnet`.
2. Place an order and pay with testnet coins.
3. Check that the payment status is Paid.
4. In Turmite, open **Webhooks** and check the response code under **Deliveries**.

On mainnet, the IPN URL must be a public `https` URL. Turmite does not follow redirects, so the URL must answer directly.

## Troubleshooting

The plugin writes its log to `var/log/TurmitePayment-<date>.log`. The log contains no secrets.

| Problem | Check |
|---|---|
| The payment method is not at checkout | All three settings must be set, and the sales channel must have the payment method. Check its availability rule |
| The payment fails right after the order | The Turmite URL or the API key is wrong, or the shop cannot reach the server. Click **Test the connection** and read the log |
| The payment status stays Open | Open **Webhooks** in Turmite. Look at the response code of the IPN under **Deliveries** |
| The IPN gets `401` | The IPN secret does not match Turmite, or the clock of the shop is wrong |
| The IPN gets `404` | The order does not exist in this shop |
| The IPN gets `301` or `302` | The shop redirects the IPN URL. Use the final URL with `https://` as the domain of the sales channel |
| The customer comes back and sees that the payment expired | The return link of Shopware is valid for 30 minutes. The IPN still marks the order paid. Raise **Time in minutes for a customer to finalize a transaction** in **Settings** → **Cart settings** |
| The checkout page has no coins | The project has no wallet with a connected node. See [A coin is not on the checkout](/docs/troubleshooting/#a-coin-is-not-on-the-checkout) |

## Next

- [Checkout theme](/docs/checkout-theme/): add your logo and colors.
- [Go-live checklist](/docs/go-live/)
