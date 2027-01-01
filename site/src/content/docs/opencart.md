---
title: OpenCart extension
seoTitle: OpenCart crypto payment extension, self-hosted
description: Install the Turmite payment extension for OpenCart 4 or OpenCart 3 and connect it to your Turmite server.
sidebarTitle: OpenCart
---

The OpenCart extension adds Turmite as a payment method in your shop. The customer pays on the Turmite checkout. A signed IPN updates the order. The source is in [turmitehq/turmite-opencart](https://github.com/turmitehq/turmite-opencart).

## Requirements

| OpenCart | PHP | Package |
|---|---|---|
| 4.0.2.0 or later | 8.0 or later | `turmite.ocmod.zip` |
| 3.0.3.x to 3.0.5.x | 7.4 or later | `turmite-oc3.ocmod.zip` |

- MySQL or MariaDB, and the curl extension of PHP.
- A Turmite server that your shop can reach over `https`.
- An API key and the IPN secret of a Turmite project.

The extension is tested with OpenCart 4.1.0.4, 4.0.2.3, 3.0.5.1 and 3.0.3.9.

## Install

1. Download the package for your version from the [OpenCart Marketplace](https://www.opencart.com/index.php?route=marketplace/extension/info&extension_id=53096) or from the latest release on [GitHub](https://github.com/turmitehq/turmite-opencart/releases). Do not rename the file. OpenCart 4 takes the name of the extension from it.
2. In the admin, open **Extensions** → **Installer** and upload the file.
3. In OpenCart 4, find **Turmite crypto payments** in the list on the same page and click **Install**.
4. Open **Extensions** → **Extensions** and select **Payments**.
5. Find **Turmite crypto payments** and click **Install**, then **Edit**.

To build the packages from source, run `./build.sh` in the repository. The script writes them to `dist/`.

## Connect the extension

1. In Turmite, create an API key for the project. See [Merchant API](/docs/merchant-api/#authentication).
2. Copy the project IPN secret. See [The secrets](/docs/webhooks/#the-secrets).
3. In OpenCart, open **Extensions** → **Extensions** → **Payments** → **Turmite crypto payments** → **Edit**.
4. Fill in the settings, turn on **Status** and save.

Customers see the payment method only when **Status** is on and **Turmite URL**, **API key** and **IPN secret** are set.

| Setting | Value |
|---|---|
| Turmite URL | Your Turmite site URL, for example `https://pay.example.com`. It can have a path. It must start with `https://` or `http://` |
| API key | The project API key (`tm_…`). The page never shows a saved key. Leave the field empty to keep it |
| IPN secret | The project IPN secret. The page never shows it |
| Title | Name of the payment method at checkout, for each language. The default is "Crypto" |
| Description | Text above the payment button, for each language |
| Order status on payment | The order status when the payment is `finished`. The list has the processing and complete statuses of the shop. The default is Processing |
| Waiting for the payment | The status of a new order. The default is the default order status of the shop, usually Pending |
| On hold | The status for a payment that is too small or does not agree with the order. The default is the same as for a new order. Select a different one to see these orders in the list |
| Expired | The default is Canceled |
| Refunded | The default is Refunded |
| Geo Zone, Status, Sort Order | The usual settings of an OpenCart payment method |

## How an order is paid

1. The customer selects the payment method and clicks **Pay with crypto**.
2. The extension creates an invoice with `POST /v1/invoice`. It sends the OpenCart order ID as `order_id`, `Order #<order ID>` as `order_description`, the order total and the order currency as the price, the IPN URL, `success_url` (a page of the extension) and `cancel_url` (a page that ends the order and opens the checkout again).
3. The order gets the status in **Waiting for the payment**, and the extension sends the customer to `invoice_url`. When the invoice request fails, the order is not placed, and the customer stays at the checkout.
4. The customer pays on the Turmite checkout.
5. Turmite sends a signed IPN to the shop at each status change.
6. The extension checks `x-turmite-timestamp` and `x-turmite-signature`. It refuses a timestamp more than 300 seconds from its clock. Then it updates the order.
7. The return button opens a page of the shop that empties the cart. While the payment is not confirmed, the page says so and has a link to the invoice. The first entry in the order history has the same link.

The IPN URL depends on the version. The settings page shows it.

| OpenCart | IPN URL |
|---|---|
| 4 | `https://shop.example.com/index.php?route=extension/turmite/payment/turmite.ipn` |
| 3 | `https://shop.example.com/index.php?route=extension/payment/turmite/ipn` |

- The extension ignores a repeated IPN for the same payment, status and amount.
- When the price, the currency or the invoice of an IPN does not agree with the order, the extension puts an unpaid order on hold and writes the reason in the order history.
- An IPN for an order that does not exist or has no Turmite invoice gets `404`, so Turmite retries it.
- An IPN for an older payment of the same order changes the order only when it is `finished`, or when that payment paid the order and is now `refunded`.
- The payment method does not show for a cart with a subscription or a recurring product.

The order page in the admin has the tab **Turmite crypto payments** with the invoice, each payment update, the amount received and the transaction hash.

## Order status mapping

| Turmite status | OpenCart order |
|---|---|
| `waiting`, `confirming`, `confirmed` | No change |
| `partially_paid` | The status in **On hold**. A paid order does not change |
| `finished` | The status in **Order status on payment**. The history entry has the payment ID and the amount, and the customer gets it by email. An order that is already paid does not change. The Turmite tab warns of a double payment when another payment finished |
| `expired` | The status in **Expired**, if the order still waits for the payment |
| No payment. The customer goes back to the shop from the Turmite checkout | The status in **Expired**, if the order still waits for the payment. The customer keeps the cart |
| `refunded` | The status in **Refunded**, if this payment paid the order or the order is on hold. The customer gets an email |
| `failed` | The same as `expired`. Turmite does not set this status now |

A payment can finish after the order expired. See [Late payments](/docs/statuses/#late-payments). The order then gets the status in **Order status on payment**.

OpenCart takes the products from the stock when an order gets a processing or complete status, and returns them when it loses it. A new OpenCart shop has Pending in its processing statuses, so an order that waits for its payment already holds the stock. To change this, open **System** → **Settings** → **Option** → **Checkout**.

When a customer closes the Turmite checkout before they select a coin, there is no payment and no IPN. The order stays in **Waiting for the payment** until you cancel it.

## Update the extension

**OpenCart 4.** Uninstall the payment method in **Extensions** → **Extensions**, then uninstall and delete the extension in **Extensions** → **Installer**. Install the new package and enter the settings again. OpenCart deletes the settings of an uninstalled payment method. The invoices and payment updates of your orders stay in the database.

**OpenCart 3.** Delete the old package in **Extensions** → **Installer**, then upload the new one. The settings stay.

## Test the extension

1. Connect the shop to a Turmite install with `TURMITE_MODE=testnet`.
2. Place an order and pay with testnet coins.
3. Check that the order gets the status of **Order status on payment**, by default Processing.
4. In Turmite, open **Webhooks** and check the response code under **Deliveries**.

On mainnet, the IPN URL must be a public `https` URL. Turmite does not follow redirects, so the URL must answer directly.

## Troubleshooting

| Problem | Check |
|---|---|
| The payment method is not at checkout | **Status** is on, the URL, the key and the secret are set, and the address of the customer is in **Geo Zone** |
| The checkout says that the crypto payment could not start | The Turmite URL or the API key is wrong, the server does not know the currency, or the shop cannot reach the server. Read the reason in **System** → **Maintenance** → **Error Logs** |
| The order keeps its first status | Open **Webhooks** in Turmite. Look at the response code of the IPN under **Deliveries** |
| The IPN gets `401` | The IPN secret in the extension does not match Turmite, or the clock of the shop is wrong |
| The IPN gets `404` | The order does not exist in this shop, or it has no Turmite invoice |
| The IPN gets `301` or `302` | The server redirects the IPN URL. Use the final URL as the shop URL, for example with the right `www` prefix |
| The IPN gets `503` | OpenCart 4 is in maintenance mode. Turmite sends final events again for about two days. OpenCart 3 accepts the IPN in maintenance mode |
| The IPN gets `500` | Read the reason in **System** → **Maintenance** → **Error Logs**. Turmite sends the IPN again |
| The checkout page has no coins | The project has no wallet with a connected node. See [A coin is not on the checkout](/docs/troubleshooting/#a-coin-is-not-on-the-checkout) |

## Next

- [Checkout theme](/docs/checkout-theme/): add your logo and colors.
- [Go-live checklist](/docs/go-live/)
