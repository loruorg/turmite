---
title: Magento 2 module
seoTitle: Magento 2 crypto payment module, self-hosted
description: Install the Turmite payment module for Magento Open Source, Adobe Commerce or Mage-OS and connect it to your Turmite server.
sidebarTitle: Magento
---

The Magento module adds Turmite as a payment method in your store. The customer pays on the Turmite checkout. A signed IPN updates the order. The source is in [turmitehq/turmite-magento](https://github.com/turmitehq/turmite-magento).

## Requirements

- Magento Open Source or Adobe Commerce 2.4.7 or later, or Mage-OS 1.0.2 or later.
- The PHP version that your Magento version needs.
- A Turmite server that your store can reach over `https`.
- An API key and the IPN secret of a Turmite project.

The module is tested with Mage-OS 1.0.6, 2.3.0 and 4.2.0, which are Magento 2.4.7, 2.4.8 and 2.4.9. It works with the Luma checkout, the REST API and GraphQL. It is not available for orders with multiple shipping addresses or for orders that you create in the admin.

## Install

```bash
composer require turmite/magento2-payment
bin/magento module:enable Turmite_CryptoPayment
bin/magento setup:upgrade
```

In production mode, also run these commands:

```bash
bin/magento setup:di:compile
bin/magento setup:static-content:deploy
```

## Connect the module

1. In Turmite, create an API key for the project. See [Merchant API](/docs/merchant-api/#authentication).
2. Copy the project IPN secret. See [The secrets](/docs/webhooks/#the-secrets).
3. In the Magento admin, open **Stores** → **Configuration** → **Sales** → **Payment Methods** → **Turmite (Crypto)**.
4. Fill in the settings and save.

Customers see the payment method only when **Turmite URL**, **API Key** and **IPN Secret** are set. Each store view can have its own values. Magento stores the key and the secret encrypted.

| Setting | Value |
|---|---|
| Enabled | Yes |
| Turmite URL | Your Turmite site URL, for example `https://pay.example.com`. It can have a path. It must start with `https://` or `http://` |
| API Key | The project API key (`tm_…`) |
| IPN Secret | The project IPN secret |
| IPN URL | Read only. The URL where the store receives payment updates |
| Title | Name of the payment method at checkout. The default is "Crypto" |
| Description | Text under the payment method at checkout |
| Status of a Paid Order | The order status when the payment is `finished`. The default is Processing |
| Payment from Applicable Countries, Minimum and Maximum Order Total, Sort Order | The usual settings of a Magento payment method |

## How an order is paid

1. The customer selects Turmite at checkout and places the order.
2. The module creates an invoice with `POST /v1/invoice`. It sends the order number as `order_id`, `Order #<order number>` as `order_description`, the grand total and the order currency as the price, the IPN URL, `success_url` (the order success page) and `cancel_url` (a page that gives the customer the cart back).
3. Magento saves the order as Pending Payment, and the module sends the customer to `invoice_url`. When the invoice request fails, there is no order, and the customer keeps the cart.
4. The customer pays on the Turmite checkout.
5. Turmite sends a signed IPN to the store at each status change.
6. The module checks `x-turmite-timestamp` and `x-turmite-signature`. It refuses a timestamp more than 300 seconds from its clock. Then it updates the order.
7. The return button opens the success page. While the payment is not confirmed, the page says so and has a link to the invoice.

The customer gets the order email when the payment is `finished`.

The IPN URL is `https://shop.example.com/turmite/ipn/index/store_id/1/`. The number is the ID of the store view. The settings page shows the URL.

- The module ignores a repeated IPN for the same payment and status. A `finished` IPN with a new `actually_paid` only adds a comment.
- When the price, the currency or the invoice of an IPN does not agree with the order, the module puts an unpaid order on hold and adds a comment.
- An IPN for an order that does not exist gets `404`, so Turmite retries it.
- An IPN for an older payment of the same order changes the order only when it is `finished`.
- The order page in the admin shows the invoice ID, the payment ID, the status, the amount received, the network and the last transaction.

## Order status mapping

| Turmite status | Magento order |
|---|---|
| `waiting`, `confirming`, `confirmed` | No change. The module adds a comment |
| `partially_paid` | On Hold, with a comment of the amount received. A paid order only gets a comment |
| `finished` | The module creates the Magento invoice with `payment_id` as the transaction ID. The order gets the status in **Status of a Paid Order**, or Complete when it has no items to ship. An order that is already paid only gets a comment. The comment warns of a double payment when another payment finished |
| `expired` | Canceled, if the order is still Pending Payment |
| `refunded` | The module creates an offline credit memo, and the order is Closed. An order that was not fully paid is Canceled |
| `failed` | Canceled, if the order is still Pending Payment. Turmite does not set this status now |

### Late payments

A payment can finish after the order was canceled. See [Late payments](/docs/statuses/#late-payments). The module then opens the order again, reserves the items in the inventory and marks the order paid. If your store runs without the Magento Inventory modules, a comment asks you to check the stock.

Magento itself cancels an order that is Pending Payment for 480 minutes. To change this, open **Stores** → **Configuration** → **Sales** → **Sales** → **Orders Cron Settings**.

## Headless stores

**GraphQL.** Set the payment method `turmite` on the cart, then place the order and read `turmite_invoice_url`:

```graphql
mutation {
  placeOrder(input: { cart_id: "…" }) {
    orderV2 { number }
    turmite_invoice_url
  }
}
```

**REST.** Place the order with `POST /V1/guest-carts/{cartId}/turmite-order` for a guest, or `POST /V1/carts/mine/turmite-order` for a signed-in customer. The cart needs its addresses and shipping method first.

```json
{
  "order_id": 46,
  "order_number": "000000046",
  "invoice_url": "https://pay.example.com/i/k3J9xQ2vT8mZ5wR1nB7cY4pL"
}
```

Send the customer to the URL. The return button goes to the success page of the Magento store.

## Test the module

1. Connect the store to a Turmite install with `TURMITE_MODE=testnet`.
2. Place an order and pay with testnet coins.
3. Check that the order gets the status of **Status of a Paid Order**, by default Processing.
4. In Turmite, open **Webhooks** and check the response code under **Deliveries**.

On mainnet, the IPN URL must be a public `https` URL. Turmite does not follow redirects, so the URL must answer directly.

## Troubleshooting

The module writes its log to `var/log/turmite.log`. The log contains no secrets.

| Problem | Check |
|---|---|
| The payment method is not at checkout | **Turmite URL**, **API Key** and **IPN Secret** must be set for the store view. Clear the config cache |
| The checkout shows an error | The Turmite URL or the API key is wrong, or the store cannot reach the server. Read the log |
| The order stays Pending Payment | Open **Webhooks** in Turmite. Look at the response code of the IPN under **Deliveries** |
| The IPN gets `401` | The IPN secret does not match Turmite, or the clock of the store is wrong |
| The IPN gets `404` | The order does not exist in this store view |
| The IPN gets `301` or `302` | The store redirects the IPN URL. Check the secure base URL in **Stores** → **Configuration** → **General** → **Web** |
| The IPN gets `503` | The store is in maintenance mode. Turmite retries final events for more than three days |
| The checkout page has no coins | The project has no wallet with a connected node. See [A coin is not on the checkout](/docs/troubleshooting/#a-coin-is-not-on-the-checkout) |

## Next

- [Checkout theme](/docs/checkout-theme/): add your logo and colors.
- [Go-live checklist](/docs/go-live/)
