---
title: Drupal Commerce module
seoTitle: Drupal Commerce crypto payments, self-hosted
description: Install the Turmite payment gateway module for Drupal Commerce and connect it to your Turmite server.
sidebarTitle: Drupal Commerce
---

The Commerce Turmite module adds Turmite as an off-site payment gateway in Drupal Commerce. The customer pays on the Turmite checkout. A signed IPN completes the payment and places the order. The source is on [GitHub](https://github.com/turmitehq/turmite-drupal).

## Requirements

- Drupal 10.5, 11.2 or 12.
- Drupal Commerce 3 with Drupal 10 or 11, or Commerce 4 with Drupal 11.5 or 12.
- A Turmite server that your site can reach over `https`, and that can reach your site.
- An API key and the IPN secret of a Turmite project.

The module is tested with Commerce 3.4 on Drupal 10.6 and 11.5, and with Commerce 4.0.0-alpha2 on Drupal 12.0.

## Install

1. In the folder of your site, run `composer require drupal/commerce_turmite`. Without Composer, download the module from [Drupal.org](https://www.drupal.org/project/commerce_turmite) and extract it in `modules/contrib`.
2. Open **Extend**, select **Commerce Turmite** and click **Install**. Or run `drush install commerce_turmite`.

## Connect the module

1. In Turmite, create an API key for the project. See [Merchant API](/docs/merchant-api/#authentication).
2. Copy the project IPN secret. See [The secrets](/docs/webhooks/#the-secrets).
3. In Drupal, open **Commerce** → **Configuration** → **Payment** → **Payment gateways** and click **Add payment gateway**.
4. Select the plugin **Turmite (crypto payments)**, fill in the settings and save.

Customers see the payment method only when **Turmite URL**, **API key** and **IPN secret** are set.

| Setting | Value |
|---|---|
| Display name | Name of the payment method at checkout. The default is "Crypto" |
| Description | Text under the payment method at checkout |
| Turmite URL | Your Turmite site URL, for example `https://pay.example.com`. It can have a path. It must start with `https://` or `http://` |
| API key | The project API key (`tm_…`) |
| IPN secret | The project IPN secret |

The settings page does not show a saved key or secret. Both are in the configuration of the site, so a configuration export has them. To keep them out of it, set them in `settings.php`. For a gateway with the machine name `turmite`:

```php
$config['commerce_payment.commerce_payment_gateway.turmite']['configuration']['api_key'] = 'tm_...';
$config['commerce_payment.commerce_payment_gateway.turmite']['configuration']['ipn_secret'] = '...';
```

## How an order is paid

1. The customer selects Turmite at checkout and continues to the payment step.
2. The module creates an invoice with `POST /v1/invoice`. It sends the Commerce order ID as `order_id`, `Order #<order ID>` as `order_description`, the balance and the currency of the order as the price, the IPN URL, and the return and cancel pages of the checkout as `success_url` and `cancel_url`.
3. The module saves the invoice on the order and sends the customer to `invoice_url`. A customer who starts the payment step again gets the same invoice, if the price is the same and the invoice is still open.
4. The customer pays on the Turmite checkout.
5. Turmite sends a signed IPN to the site at each status change.
6. The module checks `x-turmite-timestamp` and `x-turmite-signature` and refuses a timestamp more than 300 seconds from its clock. Then it saves the payment on the order.
7. When the payment is `finished`, Commerce places the order.
8. The "Return to {store}" button opens the end of the checkout. Before the IPN arrives, the customer sees a page that says that the payment is not confirmed yet. It loads again every 10 seconds.

The IPN URL is `https://shop.example.com/payment/notify/<machine name of the gateway>`.

- A repeated IPN changes nothing.
- An IPN for an order that does not exist gets `404`, so Turmite retries it.
- Each Turmite payment is a separate payment in Commerce, so an older payment cannot undo a paid order.

## Payment status mapping

| Turmite status | Payment in Commerce |
|---|---|
| `waiting` | No payment yet |
| `confirming`, `confirmed` | Waiting for confirmations |
| `partially_paid` | Partially paid |
| `finished` | Completed. Commerce places the order |
| `expired` | Expired, if the order has the payment. The order stays in checkout, and the customer can try again. When the payment finishes later, it becomes Completed |
| `refunded` | Refunded. The payment no longer counts for the order |
| `failed` | Expired. Turmite does not set this status now |

A payment gets the state **Needs review** and does not count for the order in these cases:

- The price, the currency or the invoice does not agree with the order, for example because the cart changed after the customer went to Turmite.
- The order is already paid.

Examine the payment in the Turmite dashboard. Then send the funds back, or add a manual payment to the order.

With the Commerce Log module, the activity of the order shows each payment update with the amount received.

The module sends no funds. To refund a customer, send the funds with a [payout](/docs/payouts/) or from your wallet, then click [Mark as refunded](/docs/statuses/#change-a-payment-by-hand).

## Test the module

1. Connect the site to a Turmite install with `TURMITE_MODE=testnet`, or to one in [demo mode](/docs/quick-start/).
2. Place an order and pay with testnet coins.
3. Check that the order is placed and that its payment is Completed.
4. In Turmite, open **Webhooks** and check the response code under **Deliveries**.

On mainnet, the IPN URL must be a public `https` URL. Turmite does not follow redirects, so the URL must answer directly.

## Troubleshooting

| Problem | Check |
|---|---|
| The order stays in checkout | Open **Webhooks** in Turmite. Look at the response code of the IPN under **Deliveries** |
| The IPN gets `401` | The IPN secret in Drupal does not match Turmite, or the clock of the server is wrong |
| The IPN gets `404` | The order does not exist on this site, or the machine name of the gateway changed |
| The IPN gets `301` or `302` | The site redirects the IPN URL. Use the final host name, for example with `https://` and the right `www` prefix |
| The payment does not start | Open **Reports** → **Recent log messages**. The Turmite URL or the API key is wrong, the site cannot reach the server, or Turmite has no rate for the currency |
| The checkout page has no coins | The project has no wallet with a connected node. See [A coin is not on the checkout](/docs/troubleshooting/#a-coin-is-not-on-the-checkout) |

## Next

- [Checkout theme](/docs/checkout-theme/): add your logo and colors.
- [Go-live checklist](/docs/go-live/)
