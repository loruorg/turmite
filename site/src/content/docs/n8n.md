---
title: n8n nodes
seoTitle: n8n nodes for crypto payments and webhooks
description: Install the Turmite nodes for n8n, create crypto invoices in a workflow and start a workflow when a payment is finished.
sidebarTitle: n8n
---

The n8n package has two nodes. **Turmite** creates invoices and payments and reads them. **Turmite Trigger** starts a workflow when a payment or a payout changes. The source is at [turmitehq/turmite-n8n](https://github.com/turmitehq/turmite-n8n).

## Requirements

- n8n 1.123 or later, or n8n 2.
- A Turmite server that n8n can reach.
- An API key of a Turmite project.
- For the trigger: an n8n address that your Turmite server can reach. On mainnet it must be a public `https` address.

The nodes are tested with n8n 1.123, 2.49 and 2.50.

## Install

1. In n8n, open **Settings** → **Community nodes** → **Install**.
2. Enter `n8n-nodes-turmite`.
3. Select the box about the risk of community nodes and click **Install**.

The nodes have no dependencies. They send requests to your Turmite server only.

## Connect the Turmite node

1. In Turmite, create an API key for the project. See [Merchant API](/docs/merchant-api/#authentication).
2. In n8n, add the **Turmite** node to a workflow and create a **Turmite API** credential.
3. Fill in the credential and save. n8n tests the URL and the key.

| Field | Value |
|---|---|
| Turmite URL | Your Turmite site URL, for example `https://pay.example.com`. It can have a path |
| API Key | The project API key (`tm_…`) |

| Resource | Operation | Request |
|---|---|---|
| Invoice | Create | `POST /v1/invoice` |
| Payment | Create | `POST /v1/payment` |
| Payment | Get | `GET /v1/payment/{payment_id}` |
| Payment | Get Many | `GET /v1/payment`, with filters for the status, the order ID, the invoice ID and the time of creation |
| Currency | Get Many | `GET /v1/full-currencies`, only the coins that the project takes now |
| Currency | Estimate Price | `GET /v1/estimate` |
| Payout | Get Batch | `GET /v1/payout/{batch_id}`, one item for each payout |

- With **Simplify** on, the output has the 10 most useful fields or fewer. Turn it off to get the full [payment object](/docs/payment-object/).
- `payment_id`, `invoice_id` and `purchase_id` are text in each output.
- The node cannot create payouts. They need the login and the two-factor code of an admin. See [Payouts with the API](/docs/payouts-api/).
- An AI Agent node can use the Turmite node as a tool.

## Connect the Turmite Trigger node

1. Add the **Turmite Trigger** node to a workflow and select the events.
2. Under **Webhook URLs**, copy the **Production URL** of the node.
3. Give the URL to Turmite in one of these ways:

   | Way | Events | Secret |
   |---|---|---|
   | In Turmite, open **Webhooks** → **Endpoint URL** → **Add endpoint** and paste the URL | All payments and payouts of the project | The signing secret that Turmite shows one time |
   | Set **IPN Callback URL** in the Turmite node when you create an invoice or a payment | The payments of that invoice, or that payment | The IPN secret of the project |

4. In n8n, create a **Turmite Webhook API** credential with the secret. See [The secrets](/docs/webhooks/#the-secrets).
5. Click **Publish**. In n8n 1, turn on **Active**.

One credential has one secret. To use both ways, add two trigger nodes.

## How an order is paid

1. Your workflow creates an invoice with the price, the **Order ID** and the **IPN Callback URL**.
2. You send `invoice_url` to the customer, for example by email.
3. The customer selects a coin and pays on the Turmite checkout.
4. Turmite sends a signed webhook to the trigger at each status change.
5. The trigger checks `x-turmite-timestamp` and `x-turmite-signature`. It refuses a timestamp more than 300 seconds from its clock.
6. On **Payment Finished**, your workflow ships the order.

Before you ship, compare `price_amount` and `price_currency` with your order.

The trigger starts the workflow one time for each status change of a payment:

- It ignores a repeated delivery, and a second `finished` after a later deposit.
- It ignores an old status that arrives after a newer one.
- It remembers the last 500 payments and payouts.

## Status mapping

| Turmite status | Event | What your workflow does |
|---|---|---|
| `waiting` | Payment Waiting | Nothing, or a note that the customer opened the checkout |
| `confirming`, `confirmed` | Payment Confirming, Payment Confirmed | Wait. Do not ship |
| `partially_paid` | Payment Partially Paid | Tell the customer to send the rest |
| `finished` | Payment Finished | Ship the order |
| `expired` | Payment Expired | Cancel the order. A late deposit can still send Payment Finished |
| `refunded` | Payment Refunded | Cancel the order |

Each [payout status](/docs/statuses/#payout-statuses) also has an event. **Test Event** is the **Send test** button in Turmite.

## Test the nodes

1. Start Turmite in [demo mode](/docs/quick-start/).
2. In n8n, select the event **Payment Waiting** in the trigger and copy its **Test URL**.
3. In a second workflow, create an invoice with the Turmite node. Put the test URL in **IPN Callback URL**.
4. In the trigger, click **Execute step**. In n8n 1, the button is **Listen for test event**.
5. Open `invoice_url` and select a coin. The trigger shows the payment.
6. For the full flow, publish the workflow, use the production URL, and simulate the payment in the Turmite dashboard.

## Troubleshooting

| Problem | Check |
|---|---|
| The credential test says that there is no Turmite server at this URL | The URL is a different website, or the path is missing |
| The node says that the Turmite URL redirects | Enter the final address, with `https://` |
| The workflow does not start | Open **Webhooks** in Turmite and look at the response code under **Deliveries** |
| The delivery gets `401` | The credential has the secret of a different webhook, or the clock of the n8n server is wrong |
| The delivery gets `404` | The workflow is not published, or you gave Turmite the test URL |
| The delivery gets `200` and no workflow starts | The event is not selected in the trigger, or the payment already had this status |
| **Pay Currency** has no coins | The project has no wallet with a connected node. See [A coin is not on the checkout](/docs/troubleshooting/#a-coin-is-not-on-the-checkout) |

## Next

- [Webhooks](/docs/webhooks/): the events, the headers and the retries.
- [Create payments and invoices](/docs/create-payments/): each field of the requests.
- [Go-live checklist](/docs/go-live/)
