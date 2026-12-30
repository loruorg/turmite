---
title: Payment and payout statuses
seoTitle: 'Crypto payment statuses: partial, late, expired'
description: What each payment and payout status means, when to ship the order, and what happens to partial, late and overpaid payments.
sidebarTitle: Statuses
---

Ship the order when `payment_status` is `finished`, and only then. Turmite sends a [webhook](/docs/webhooks/) at each change.

## Payment statuses

| Status | Meaning | Final | What your shop does |
|---|---|---|---|
| `waiting` | The payment exists. No deposit is seen yet | No | Show the payment page |
| `confirming` | A deposit is seen on the chain. It does not have the required confirmations yet | No | Show "processing". Do not ship |
| `confirmed` | The confirmed deposits cover the amount | No | Wait for `finished`. It usually follows in the same worker pass |
| `partially_paid` | All deposits are confirmed, but they are less than the amount | No | Wait. The customer can send the rest |
| `finished` | The payment is complete | Yes | Ship the order |
| `refunded` | A project admin marked the payment as refunded | Yes | Cancel the order |
| `expired` | The payment window closed without enough funds | Yes, but see [Late payments](#late-payments) | Cancel the order or create a new payment |
| `failed` | Turmite does not set this status. It is in the API for compatibility | Yes | Do not ship |
| `sending` | Turmite does not set this status. It is in the API for compatibility | No | Wait for `finished` |

A payment counts as paid when the confirmed deposits are at least 99 % of `pay_amount`. This covers the rounding of wallets. Compare `actually_paid` with `pay_amount` if you need the exact amount.

A payment is `finished` before the [sweep](/docs/sweeps/) to your wallet. The sweep does not change the status.

## When the customer sends too little

The status is `partially_paid`. The checkout shows the rest, and the customer can send it to the same address. When the total is enough, the payment becomes `finished`.

One day after the payment window, a payment that is still short becomes `expired`. The money that arrived is yours to handle: send it back with a [payout](/docs/payouts/), or accept the order with [Mark as paid](#change-a-payment-by-hand).

## When the customer sends too much

The payment becomes `finished`. `actually_paid` is more than `pay_amount`, and the dashboard shows **Overpaid** under **Settlement**. Send the difference back with a payout if you want to.

## Late payments

The payment window is 60 minutes by default. `expiration_estimate_date` is its end. A payment without a deposit then becomes `expired`.

Turmite watches the address for one more day. A deposit in that time still counts: the payment goes from `expired` to `confirming` and then to `finished`, and the dashboard shows **Paid late**. Your handler must accept this change. Check the price before you ship, because the rate can be different.

Turmite does not see a deposit after that day. Look for it on a block explorer and decide by hand.

## Order of the statuses

```text
waiting -> confirming -> confirmed -> finished
waiting        -> confirmed        the first deposit already has its confirmations
waiting        -> expired          no deposit before the payment window closes
confirming     -> partially_paid   less than the amount, all of it confirmed
partially_paid -> confirming       the customer sends the rest
partially_paid -> expired          still short one day after the window closes
expired        -> confirming       a deposit arrives within one day after the window
any status except finished and refunded -> finished   Mark as paid
finished, partially_paid, failed, expired with a deposit -> refunded   Mark as refunded
```

When the payment of an invoice has funds, the invoice leads to that payment. The customer cannot start a second one.

## Change a payment by hand

Open the payment in the dashboard. A project admin finds these under **Manual actions**. Each needs a fresh two-factor code and sends a webhook.

| Action | Shown for | New status | Use it when |
|---|---|---|---|
| **Mark as paid** | Every status except `finished` and `refunded` | `finished` | The customer paid in another way, or you checked the funds yourself |
| **Mark as refunded** | `finished`, `partially_paid`, `failed`, and `expired` when a deposit arrived | `refunded` | You sent the funds back with a payout or from your wallet |

**Mark as refunded** only records the refund. Turmite does not send funds back by itself.

## Payout statuses

| Status | Meaning | Final |
|---|---|---|
| `pending-otp-verification` | An API batch waits for `POST /v1/payout/{batch_id}/verify`, or an admin approval waits for the emailed code | No |
| `pending-approval` | A project limit holds the payout until a project admin approves it | No |
| `pending` | Cleared to send. It waits for the worker | No |
| `signing` | The worker signs the transaction and stores it before broadcast | No |
| `initiated` | A node accepted the transaction. It waits for confirmations | No |
| `sent` | The transaction has the required confirmations | Yes |
| `failed` | The transaction did not happen | Yes |
| `rejected` | A project admin rejected the payout | Yes |
| `cancelled` | A project admin cancelled the payout before signing | Yes |
| `needs-review` | Turmite cannot tell whether the transaction landed. A project admin must check and resolve it | No |

Do not create a payout again while it is `needs-review`. The recipient could get the money two times. See [Needs review](/docs/payouts/#needs-review).

## Next

- [Webhooks](/docs/webhooks/#handle-events-safely)
- [The payment object](/docs/payment-object/)
