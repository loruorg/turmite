---
title: Medusa plugin
seoTitle: Medusa v2 crypto payment provider, self-hosted
description: Install the Turmite payment provider for Medusa v2, connect it to your Turmite server and send customers to the crypto checkout.
sidebarTitle: Medusa
---

The Medusa plugin is a payment module provider. It adds Turmite as a payment provider that you can turn on for each region. The customer pays on the Turmite checkout, and a signed webhook places the order and captures the payment. The source is at [turmitehq/turmite-medusa](https://github.com/turmitehq/turmite-medusa).

## Requirements

- Medusa 2.24 or later.
- A Turmite server that your Medusa server can reach over `https`.
- An API key and the IPN secret of a Turmite project.
- On mainnet, a public `https` address for the Medusa server.
- A storefront where you can add a button and a return page.

## Install

1. In the folder of your Medusa server, run `npm install medusa-payment-turmite`.
2. Add the provider to `medusa-config.ts`:

   ```ts
   module.exports = defineConfig({
     // ...
     modules: [
       {
         resolve: "@medusajs/medusa/payment",
         options: {
           providers: [
             {
               resolve: "medusa-payment-turmite/providers/turmite",
               id: "turmite",
               options: {
                 url: process.env.TURMITE_URL,
                 apiKey: process.env.TURMITE_API_KEY,
                 ipnSecret: process.env.TURMITE_IPN_SECRET,
                 webhookUrl: "https://api.example.com/hooks/payment/turmite_turmite",
                 successUrl: "https://shop.example.com/api/crypto-return",
                 cancelUrl: "https://shop.example.com/checkout",
               },
             },
           ],
         },
       },
     ],
   })
   ```

## Connect the plugin

1. In Turmite, create an API key for the project. See [Merchant API](/docs/merchant-api/#authentication).
2. Copy the project IPN secret. See [The secrets](/docs/webhooks/#the-secrets).
3. Put the URL, the key and the secret in the environment of the Medusa server, and start it.
4. In the Medusa Admin, open **Settings** → **Regions**, edit a region and add **Turmite** to the payment providers.
5. Add the pay button and the return page to your storefront. The [README](https://github.com/turmitehq/turmite-medusa#storefront) has both for the Next.js starter of Medusa.

Medusa does not start when a required option is missing. The error names the option.

| Option | Value |
|---|---|
| `url` | Your Turmite site URL, for example `https://pay.example.com`. It can have a path |
| `apiKey` | The project API key (`tm_…`) |
| `ipnSecret` | The project IPN secret |
| `webhookUrl` | The address of your Medusa server and `/hooks/payment/turmite_turmite`. The last part is the `id` of the provider |
| `successUrl` | The storefront page after the payment |
| `cancelUrl` | The storefront page after the payment expired |
| `description` | Optional. The text that the customer sees on the Turmite page. The default is "Your order" |

The storefront can send its own `success_url` and `cancel_url` in the `data` of the payment session, for example with the cart ID. The plugin uses them only when they are on the same site as the options.

## How an order is paid

1. The customer clicks the pay button. The storefront creates a payment session.
2. The plugin creates an invoice with `POST /v1/invoice`. It sends the ID of the payment session as `order_id`, the amount and the currency of the cart as the price, and the three URLs.
3. The storefront opens `invoice_url` from the data of the session.
4. The customer pays on the Turmite checkout.
5. Turmite sends a signed webhook to Medusa at each status change.
6. The plugin checks `x-turmite-timestamp` and `x-turmite-signature`. Then it reads the payment from Turmite and compares the price and the currency with the session.
7. Medusa places the order when Turmite sees a deposit, and captures the payment when it is `finished`.
8. The "Return to {store}" button opens the return page. It completes the cart, or shows the checkout again when there is no payment yet.

- A repeated webhook does not capture a payment a second time.
- After a deposit, Medusa cannot replace the payment session, so the customer cannot pay again with a different method.
- When a webhook waited in the queue of Medusa for more than 300 seconds, the plugin does not use its body. It reads the payment from Turmite again.

## Order status mapping

| Turmite status | Medusa |
|---|---|
| `waiting` | No order. The cart stays open |
| `confirming`, `confirmed` | The order is placed. Its payment is Awaiting |
| `partially_paid` | The same. The customer can send the rest |
| `finished` | The payment is Captured |
| `expired` | No change. A late deposit still captures the payment. Cancel an order that stays Awaiting by hand |
| `refunded` | No change, until you refund the payment in Medusa |

## Refunds

Turmite does not send money back by itself.

1. Send the money from your wallet or with a [payout](/docs/payouts/).
2. In Turmite, open the payment and click **Mark as refunded**. See [Change a payment by hand](/docs/statuses/#change-a-payment-by-hand).
3. Refund the payment in the Medusa Admin.

Medusa refuses a full refund before step 2. For a part of the amount, send the money and record the refund in Medusa.

To cancel a paid order, do steps 1 and 2 first. Medusa then records the refund when it cancels the order. If you cancel first, the payment stays Captured, and Medusa cannot record the refund later.

## Test the plugin

1. Start Turmite in [demo mode](/docs/quick-start/), and set `url` to its address.
2. Buy a product in your storefront and select a coin on the invoice page.
3. Simulate the payment in the Turmite dashboard.
4. In the Medusa Admin, open the order. After a few seconds, its payment is Captured.

## Troubleshooting

| Problem | Check |
|---|---|
| Turmite is not in the checkout | The region has no Turmite provider. Open **Settings** → **Regions** in the Medusa Admin |
| "The crypto payment could not start" | The URL or the API key is wrong, or Medusa cannot reach the server. The log of Medusa has the status and the code |
| The customer paid and there is no order | Open **Webhooks** in Turmite and look at the response code under **Deliveries**. Then look for `Turmite` in the log of Medusa |
| The webhook gets `400` | The last part of `webhookUrl` does not match the `id` of the provider |
| The webhook gets `200` and the log says that it was refused | `ipnSecret` is not the IPN secret of the project. Medusa answers `200` before it checks a webhook |
| Webhooks are lost when Medusa restarts | Use the Redis Event Module of Medusa. The default event module keeps events in memory only |
| The checkout page has no coins | The project has no wallet with a connected node. See [A coin is not on the checkout](/docs/troubleshooting/#a-coin-is-not-on-the-checkout) |

## Next

- [Checkout theme](/docs/checkout-theme/): add your logo and colors.
- [Go-live checklist](/docs/go-live/)
