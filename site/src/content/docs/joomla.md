---
title: Joomla plugins for HikaShop and VirtueMart
seoTitle: HikaShop and VirtueMart crypto payment plugins
description: Install the Turmite payment plugins for HikaShop or VirtueMart on Joomla and connect them to your Turmite server.
sidebarTitle: Joomla
---

The package `pkg_turmite` adds Turmite as a payment method in HikaShop and in VirtueMart. The customer pays on the Turmite checkout. A signed IPN updates the order. The source is in [turmitehq/turmite-joomla](https://github.com/turmitehq/turmite-joomla).

## Requirements

- HikaShop 6 on Joomla 5.4 or 6, or VirtueMart 4.8 on Joomla 5.4.
- PHP 8.1 or later.
- A Turmite server that your shop can reach over `https`.
- An API key and the IPN secret of a Turmite project.

The package is tested with HikaShop Starter 6.8.6 on Joomla 5.4.12 and 6.2.2, and with VirtueMart 4.8.12 on Joomla 5.4.12. VirtueMart 4.8 does not support Joomla 6.

## Install

1. Download `pkg_turmite.zip` from the latest release on [GitHub](https://github.com/turmitehq/turmite-joomla/releases).
2. In the Joomla administration, open **System** → **Install** → **Extensions**.
3. Upload the zip file.

The package installs a plugin for each shop and a small library that they share. It turns the plugins on. A plugin does nothing when its shop is not installed. Joomla shows new versions in **System** → **Update** → **Extensions**.

To build the zip from source, run `./build.sh` in the repository. The script writes `dist/pkg_turmite.zip`.

## Connect HikaShop

1. In Turmite, create an API key for the project. See [Merchant API](/docs/merchant-api/#authentication).
2. Copy the project IPN secret. See [The secrets](/docs/webhooks/#the-secrets).
3. In Joomla, open **Components** → **HikaShop** → **System** → **Payment methods** and click **New**.
4. Select **Turmite for HikaShop**.
5. Fill in the settings, set **Published** to **Yes** and save.

| Setting | Value |
|---|---|
| Name, Description | The texts at checkout. The defaults are "Crypto" and one sentence |
| Turmite URL | Your Turmite site URL, for example `https://pay.example.com`. It can have a path. It must start with `https://` or `http://` |
| API key | The project API key (`tm_…`). The page never shows a saved key. Leave the field empty to keep it |
| IPN secret | The project IPN secret. The page never shows it |
| Order status on payment | The default is Confirmed |
| Order status on hold | For a partial payment, or a payment that does not agree with the order. The default is pending |
| Order status when the payment expires | The default is cancelled |
| Order status after a refund | The default is refunded |

## Connect VirtueMart

1. Create the API key and copy the IPN secret, as for HikaShop.
2. In Joomla, open **Components** → **VirtueMart** → **Payment Methods** and click **New**.
3. Enter a name and a description. Customers see both at checkout.
4. In **Payment Method**, select **Turmite for VirtueMart**, set **Published** to **Yes** and click **Save**.
5. Open the **Configuration** tab, fill in the settings and save.

| Setting | Value |
|---|---|
| Turmite URL, API key, IPN secret | As for HikaShop. The page masks the key and the secret |
| Payment currency | The currency of the price on the Turmite invoice. The default is the currency of the shop. For another one, VirtueMart converts the total |
| Order status on payment | The default is Confirmed |
| Order status on hold | The default is Pending. The history of the order has the reason |
| Order status when the payment expires | The default is Cancelled |
| Order status after a refund | The default is Refunded |
| Fee | You can add a fixed fee or a percentage to the order |

Customers see the payment method only when **Turmite URL**, **API key** and **IPN secret** are set. This is so in both shops.

## How an order is paid

1. The customer selects the payment method and places the order. The order gets the status Created in HikaShop and Pending in VirtueMart.
2. The plugin creates an invoice with `POST /v1/invoice`. It sends the order ID as `order_id`, `Order #<order number>` as `order_description`, the order total and its currency as the price, the IPN URL, `success_url` and `cancel_url`.
3. The browser goes to `invoice_url`. When the invoice request fails, the customer returns to the checkout with the same cart and sees one sentence.
4. The customer pays on the Turmite checkout.
5. Turmite sends a signed IPN to the shop at each status change.
6. The plugin checks `x-turmite-timestamp` and `x-turmite-signature`. It refuses a timestamp more than 300 seconds from its clock. Then it updates the order.
7. The return button opens the thank-you page of the shop. While the payment is not confirmed, the page says so and has a link to the invoice.

The IPN URLs are below. The number is the ID of the payment method. You do not have to copy them: the plugin sends the URL with each invoice.

```text
https://shop.example.com/index.php?option=com_hikashop&ctrl=checkout&task=notify&notif_payment=turmite&tmpl=component&notif_id=1
https://shop.example.com/index.php?option=com_virtuemart&view=vmplg&pm=1&task=notify&tmpl=component
```

- The plugin ignores a repeated IPN for the same payment, status and amount.
- When the price, the currency or the invoice of an IPN does not agree with the order, the plugin puts an unpaid order on hold and saves a note.
- An IPN for an order that does not exist in this shop gets `404`, so Turmite retries it.
- An IPN for an older payment of the same order changes the order only when it is `finished`, or when that payment paid the order and is now `refunded`.
- When the customer places the same order again, the plugin uses the open invoice again.
- The IPN also works while Joomla is offline.

In the administration, the history of a HikaShop order has the payment updates with the amount received and the transaction hash. A VirtueMart order has a table with them in the box **Payment Method**.

## Order status mapping

The table has the default statuses.

| Turmite status | HikaShop | VirtueMart |
|---|---|---|
| `waiting`, `confirming`, `confirmed` | No change | No change |
| `partially_paid` | pending. A paid order does not change | Pending, with a note. A paid order does not change |
| `finished` | Confirmed, with the Turmite payment ID in the history. An order that is already paid only gets a note | Confirmed, with the Turmite payment ID in the history. An order that is already paid only gets a note |
| `expired` | cancelled, if the order still waits for the payment | Cancelled, if the order still waits for the payment |
| No payment. The customer goes back to the shop from the Turmite checkout | cancelled. The cart is still there | Pending. The cart is still there |
| `refunded` | refunded, if this payment paid the order or the order is on hold | Refunded, if this payment paid the order or the order is on hold |
| `failed` | cancelled. Turmite does not set this status now | Cancelled. Turmite does not set this status now |

A payment can finish after the order was canceled. See [Late payments](/docs/statuses/#late-payments). The order then becomes paid.

## Test the plugins

1. Connect the shop to a Turmite install with `TURMITE_MODE=testnet`.
2. Place an order and pay with testnet coins.
3. Check that the order becomes Confirmed.
4. In Turmite, open **Webhooks** and check the response code under **Deliveries**.

On mainnet, the IPN URL must be a public `https` URL. Turmite does not follow redirects, so the URL must answer directly.

## Troubleshooting

| Problem | Check |
|---|---|
| The payment method is not at checkout | It is published, and the URL, the key and the secret are set. The restrictions of the payment method (currency, zone, amount) allow the order. In VirtueMart, a shipping method matches the order |
| "The crypto payment could not start" | The Turmite URL or the API key is wrong, the server does not know the currency, or the shop cannot reach the server. The file `turmite.php` in the log folder of Joomla (`administrator/logs`) has the reason |
| The order does not change after a payment | Open **Webhooks** in Turmite. Look at the response code of the IPN under **Deliveries** |
| The IPN gets `401` | The IPN secret in the payment method does not match Turmite, the payment method was deleted, or the clock of the shop is wrong |
| The IPN gets `404` | The order does not exist in this shop, or it has another payment method |
| The IPN gets `301` or `302` | The server redirects the address of the shop, for example to `www`. Set **Force HTTPS** and the address so that the shop uses the final one |
| The IPN gets `500` | Read the reason in `administrator/logs/turmite.php`. Turmite sends the IPN again |
| The checkout page has no coins | The project has no wallet with a connected node. See [A coin is not on the checkout](/docs/troubleshooting/#a-coin-is-not-on-the-checkout) |

## Next

- [Checkout theme](/docs/checkout-theme/): add your logo and colors.
- [Go-live checklist](/docs/go-live/)
