---
title: Moodle payment gateway
seoTitle: Moodle crypto payment gateway, self-hosted
description: Install the Turmite payment gateway for Moodle 4.5 to 5.3 and connect it to your Turmite server.
sidebarTitle: Moodle
---

The Moodle plugin `paygw_turmite` adds Turmite to the payment accounts of Moodle. The user pays on the Turmite checkout. A signed IPN gives the user access. The source is in [turmitehq/turmite-moodle](https://github.com/turmitehq/turmite-moodle).

The plugin works with **Enrolment on payment** and with each other plugin that sells through a Moodle payment account.

## Requirements

- Moodle 4.5, 5.1, 5.2 or 5.3, on MySQL, MariaDB or PostgreSQL.
- A Turmite server that your Moodle site can reach over `https`.
- An API key and the IPN secret of a Turmite project.

The plugin is tested with Moodle 4.5 and 5.2 on MariaDB, and with 5.1 and 5.3 on PostgreSQL.

## Install

1. Download `turmite.zip` from the latest release on [GitHub](https://github.com/turmitehq/turmite-moodle/releases).
2. In Moodle, open **Site administration** → **Plugins** → **Install plugins**.
3. Select the zip file, then follow the steps on the page.

If your site does not allow uploads, extract the zip to `payment/gateway/` in the Moodle folder. From Moodle 5.1 the folder is `public/payment/gateway/`. Then open **Site administration** → **Notifications**.

To build the zip from source, run `./build.sh` in the repository. The script writes `dist/turmite.zip`.

## Connect the gateway

1. In Turmite, create an API key for the project. See [Merchant API](/docs/merchant-api/#authentication).
2. Copy the project IPN secret. See [The secrets](/docs/webhooks/#the-secrets).
3. In Moodle, open **Site administration** → **Payments** → **Payment accounts**. Create an account, or use one that you have.
4. Click **Turmite crypto payments** next to the account, fill in the settings and save.
5. Select the payment account in the plugin that sells. For a course, open **Participants** → **Enrolment methods**, add **Enrolment on payment**, and select the account, the fee and the currency.

You can enable the gateway only when **Turmite URL**, **API key** and **IPN secret** are set.

| Setting | Value |
|---|---|
| Turmite URL | Your Turmite site URL, for example `https://pay.example.com`. It can have a path. It must start with `https://` or `http://` |
| API key | The project API key (`tm_…`). The form masks it |
| IPN secret | The project IPN secret. The form masks it |
| IPN URL | Moodle shows the URL that gets the payment updates of this account. You do not have to copy it: Moodle sends it with each invoice |

Each payment account has its own settings, so two accounts can use two Turmite projects.

Moodle blocks requests to private addresses and to ports other than 80 and 443. If your Turmite server has such an address, change the two lists in **Site administration** → **General** → **Security** → **HTTP security**.

To add a surcharge in percent, open **Site administration** → **Plugins** → **Payment gateways** → **Turmite crypto payments**. To change the name "Crypto" or the text below it, use **Site administration** → **General** → **Language** → **Language customisation**, component `paygw_turmite`, strings `gatewayname` and `gatewaydescription`.

## Currencies

The gateway supports the 149 Moodle currencies for which the [rate sources](/docs/merchant-api/) of Turmite have a Bitcoin price. Monero and Tron (TRX) have a price in fewer currencies: in the common ones, for example USD, EUR, GBP, JPY, INR, BRL and AUD, but not in KES or COP. If you take only Monero, select a common currency for your prices.

## How an order is paid

1. The user clicks **Select payment type**, selects **Crypto** and clicks **Proceed**.
2. The plugin creates an order and an invoice with `POST /v1/invoice`. It sends the order ID as `order_id`, the description of the item (for example "Enrolment in course Introduction to botany") as `order_description`, the price with the surcharge, the currency, the IPN URL, `success_url` and `cancel_url`. The price comes from the plugin that sells, never from the browser.
3. The browser goes to `invoice_url`. When the invoice request fails, the user sees one sentence and stays on the page.
4. The user pays on the Turmite checkout.
5. Turmite sends a signed IPN to Moodle at each status change.
6. The plugin checks `x-turmite-timestamp` and `x-turmite-signature`. It refuses a timestamp more than 300 seconds from its clock. Then it updates the order.
7. When the payment is `finished`, the plugin saves it in Moodle and asks the plugin that sells to deliver. For a course, Moodle enrols the user.
8. The return button opens a page in Moodle. After the payment it goes to the course. While the payment is not confirmed, the page says so, has a link to the invoice, and checks the order every 10 seconds.

The IPN URL is `https://moodle.example.com/payment/gateway/turmite/ipn.php?account=2`. The number is the payment account.

- A user who starts the same payment again gets the open invoice again.
- The plugin ignores a repeated IPN for the same payment, status and amount. Moodle delivers an order one time only, also when two IPNs arrive at the same moment.
- When the price, the currency or the invoice of an IPN does not agree with the order, the order goes on hold and gives no access.
- An IPN for an order that does not exist gets `404`, so Turmite retries it.
- An IPN for an older payment of the same order changes the order only when it is `finished`, or when that payment paid the order and is now `refunded`.
- When the item cannot be delivered, for example because the enrolment method was deleted, the payment stays in Moodle, the order is **Paid, not delivered**, and the IPN gets `500`. Turmite sends it again, and Moodle tries the delivery again.
- The IPN also works while Moodle is in maintenance mode.

**Site administration** → **Reports** → **Turmite payments** lists the orders. Open the menu of an order and select **Payment updates** to see each update with the amount received and the transaction hash.

## Order status mapping

| Turmite status | Order in Moodle |
|---|---|
| No payment, `waiting`, `confirming`, `confirmed` | Waiting for payment |
| `partially_paid` | On hold. The user can send the rest. A paid order does not change |
| `finished` | Paid. The user gets access. An order that is already paid only gets a note |
| `expired` | Expired, if the order is still waiting for the payment. An order on hold stays on hold |
| `refunded` | Refunded. The user keeps the access. Moodle gateways cannot take it back: unenrol the user yourself |
| `failed` | Failed, if the order is still waiting for the payment. Turmite does not set this status now |

A payment can finish after the order expired. See [Late payments](/docs/statuses/#late-payments). The order then becomes paid and the user gets access.

## Privacy

Moodle sends the order ID, the price and the description of the item to your Turmite server. It sends no name and no email address. The plugin saves who paid for which item and the payment updates. This data is part of the privacy exports and deletions of Moodle.

## Test the gateway

1. Connect Moodle to a Turmite install with `TURMITE_MODE=testnet`.
2. Open a course with a fee as a test user and pay with testnet coins.
3. Check that the user is in the course and that **Turmite payments** shows the order as **Paid**.
4. In Turmite, open **Webhooks** and check the response code under **Deliveries**.

On mainnet, the IPN URL must be a public `https` URL. Turmite does not follow redirects, so the URL must answer directly.

## Troubleshooting

| Problem | Check |
|---|---|
| "Crypto" is not in the list of payment types | The gateway is enabled in **Plugins** → **Payment gateways** → **Manage payment gateways** and in the payment account. The gateway supports the currency of the price |
| "The crypto payment could not start" | Open **Site administration** → **Reports** → **Logs** and look for **Turmite invoice not created**. It has the reason. "The URL is blocked" means that the HTTP security settings of Moodle do not allow the address or the port |
| The order stays in Waiting for payment | Open **Webhooks** in Turmite. Look at the response code of the IPN under **Deliveries** |
| The IPN gets `401` | The IPN secret in the payment account does not match Turmite, the payment account was deleted, or the clock of the Moodle server is wrong |
| The IPN gets `404` | The order does not exist on this site |
| The IPN gets `301` or `302` | The web server redirects the URL. `$CFG->wwwroot` in `config.php` must be the final address of the site |
| The IPN gets `500` | Open **Turmite payments**. If the order is **Paid, not delivered**, the log entry **Turmite order paid, but not delivered** has the reason |
| The checkout page has no coins | The project has no wallet with a connected node. See [A coin is not on the checkout](/docs/troubleshooting/#a-coin-is-not-on-the-checkout) |

## Next

- [Checkout theme](/docs/checkout-theme/): add your logo and colors.
- [Go-live checklist](/docs/go-live/)
