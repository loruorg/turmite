---
title: Bagisto package
seoTitle: Bagisto crypto payment method, self-hosted
description: Install the Turmite payment package for Bagisto with Composer and connect it to your Turmite server.
sidebarTitle: Bagisto
---

The Bagisto package adds Turmite as a payment method in your shop. The customer pays on the Turmite checkout. A signed IPN updates the order. The source is in [turmitehq/turmite-bagisto](https://github.com/turmitehq/turmite-bagisto).

## Requirements

- Bagisto 2.5.
- PHP 8.4 or later.
- A Turmite server that your shop can reach over `https`.
- An API key and the IPN secret of a Turmite project.

The package is tested with Bagisto 2.5.3.

## Install

Run these commands in the folder of your shop:

```bash
composer require turmite/bagisto-payment
php artisan migrate
php artisan optimize:clear
```

Composer also installs the [PHP SDK](/docs/php/). Laravel finds the package by itself.

## Connect the package

1. In Turmite, create an API key for the project. See [Merchant API](/docs/merchant-api/#authentication).
2. Copy the project IPN secret. See [The secrets](/docs/webhooks/#the-secrets).
3. In the admin area, open **Configure** → **Sales** → **Payment Methods** and find **Turmite**.
4. Turn on **Status**, fill in the settings and save.

Customers see the payment method only when **Turmite URL**, **API key** and **IPN secret** are set.

| Setting | Value |
|---|---|
| Title | Name of the payment method at checkout, for each channel and language. The default is "Crypto" |
| Description | Text under the payment method at checkout |
| Turmite URL | Your Turmite site URL, for example `https://pay.example.com`. It can have a path. It must start with `https://` or `http://` |
| API key | The project API key (`tm_…`) |
| IPN secret | The project IPN secret |
| Sort Order | Position in the list of payment methods |

Each channel can have its own server, key and secret. Select the channel at the top of the page before you save.

## How an order is paid

1. The customer selects the payment method and places the order. The order gets the status **Pending Payment**, and Bagisto reserves the products.
2. The package creates an invoice with `POST /v1/invoice`. It sends the ID of the order as `order_id`, `Order #<order number>` as `order_description`, the order total and the order currency as the price, the IPN URL, `success_url` (the success page of the shop) and `cancel_url` (a page that cancels the order and gives the customer the cart back).
3. The package sends the customer to `invoice_url`. When the invoice request fails, the order is canceled and the customer returns to the same cart with a message.
4. The customer pays on the Turmite checkout.
5. Turmite sends a signed IPN to the shop at each status change.
6. The package checks `x-turmite-timestamp` and `x-turmite-signature`. It refuses a timestamp more than 300 seconds from its clock. Then it updates the order.
7. The return button opens the success page. While the payment is not confirmed, the page says so and has a link to the invoice. The order page of the customer has the same link.

The IPN URL is `https://shop.example.com/turmite/ipn`.

- The package ignores a repeated IPN for the same payment, status and amount.
- When the price, the currency or the invoice of an IPN does not agree with the order, the order does not change and gets a comment.
- An IPN for an order that does not exist in this channel gets `404`, so Turmite retries it.
- An IPN for an older payment of the same order changes the order only when it is `finished`, or when that payment paid the order and is now `refunded`.

The order page in the admin area has the Turmite invoice, each payment update, the amount received and the transaction hash in the box **Payment and Shipping**.

## Order status mapping

| Turmite status | Bagisto order |
|---|---|
| `waiting`, `confirming`, `confirmed` | No change |
| `partially_paid` | The order stays Pending Payment and gets a comment |
| `finished` | The order gets a paid invoice and a transaction with the Turmite payment ID. Bagisto sets it to Processing, or to Completed when nothing must be shipped |
| `expired` | Canceled, if the order is still Pending Payment. The products go back to the stock |
| No payment. The customer goes back to the shop from the Turmite checkout | Canceled, if the order is still Pending Payment and no money is on the way |
| `refunded` | Refund of all items and the shipping, if this payment paid the order. Bagisto sets the order to Closed. An order that is only paid in part is canceled |
| `failed` | The same as `expired`. Turmite does not set this status now |

A payment can finish after the order was canceled. See [Late payments](/docs/statuses/#late-payments). The package then takes the products from the stock again and the order becomes paid. When the products are sold out, the order stays canceled and gets a comment.

A second payment for a paid order only adds a comment.

When a customer closes the Turmite checkout before they select a coin, there is no payment and no IPN. The order stays in Pending Payment until you cancel it.

## Test the package

1. Connect the shop to a Turmite install with `TURMITE_MODE=testnet`.
2. Place an order and pay with testnet coins.
3. Check that the order has a paid invoice.
4. In Turmite, open **Webhooks** and check the response code under **Deliveries**.

On mainnet, the IPN URL must be a public `https` URL. Turmite does not follow redirects, so the URL must answer directly.

## Troubleshooting

| Problem | Check |
|---|---|
| The payment method is not at checkout | The status is on, and the URL, the key and the secret are set for this channel. Run `php artisan optimize:clear` after the installation |
| The cart says that the crypto payment could not start | The Turmite URL or the API key is wrong, the server does not know the currency, or the shop cannot reach the server. The comment on the canceled order has the reason |
| The order stays in Pending Payment | Open **Webhooks** in Turmite. Look at the response code of the IPN under **Deliveries** |
| The IPN gets `401` | The IPN secret in the shop does not match Turmite, or the clock of the shop is wrong |
| The IPN gets `404` | The order does not exist in this channel, or the shop has an old route cache. Run `php artisan optimize:clear` |
| The IPN gets `301` or `302` | The server redirects the IPN URL. Correct `APP_URL` and the host name of the channel |
| The IPN gets `500` | Read the reason in `storage/logs/laravel.log`. Turmite sends the IPN again |
| The checkout page has no coins | The project has no wallet with a connected node. See [A coin is not on the checkout](/docs/troubleshooting/#a-coin-is-not-on-the-checkout) |

## Next

- [Checkout theme](/docs/checkout-theme/): add your logo and colors.
- [Go-live checklist](/docs/go-live/)
