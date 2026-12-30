---
title: Payouts
seoTitle: Crypto payouts with limits and approvals
description: Send funds from a hot wallet in the dashboard, set the limits, and approve a payout that a limit holds.
sidebarTitle: Payouts
---

A payout sends funds from a [hot wallet](/docs/hot-wallets/) to an address. Use it for refunds, suppliers and withdrawals. This page is about the dashboard. To send payouts from your code, see [Payouts with the API](/docs/payouts-api/).

You can pay out the native coin and the tokens of Ethereum, Base, Polygon, BNB Smart Chain, Solana and Tron, and native TON. Bitcoin and Monero have no payouts, because Turmite has no key for them.

## Before you start

1. A server admin [makes a hot wallet](/docs/hot-wallets/) for the network and assigns it to the project.
2. Send the coins to pay out and the native coin for fees to that wallet.
3. Set the [limits](#set-the-limits).
4. On mainnet, set up [email](/docs/environment/#turmite_smtp_url). Turmite emails the approval codes.

Only a project admin can create payouts, approve them and change the limits.

## Send a payout

1. Open **Payouts → New payout**.
2. Select the **Currency**. Enter the **Address**, or select an entry under **From the address book**.
3. Enter the **Amount**. On Tron and TON, enter a **Memo** if the recipient needs one.
4. Enter a fresh two-factor code and click **Create payout**.

The payout goes out in a few seconds, or it waits for an approval when a limit holds it. The payout page shows the status and the transaction. It is complete when the status is **Sent**.

A payout from the dashboard can go to any valid address.

## Set the limits

Open **Payouts → Limits**. The amounts are in USD at the rate when the payout is created. Each limit is 0 at first.

| Limit | Effect | 0 means |
|---|---|---|
| **Minimum payout** | Turmite refuses a smaller payout | No minimum |
| **Approve automatically up to** | A larger payout waits for an approval | Every payout waits |
| **Hourly limit** | A payout that takes the last hour above this total waits for an approval | No limit |
| **Daily limit** | The same for the last 24 hours | No limit |

The totals count all payouts of the project that are cleared to send, on their way, sent or in review. The page shows them.

Without a USD rate, a payout waits for an approval. A project with a minimum refuses it instead.

Set all three upper limits low. They limit what a stolen account can send.

## Approve a payout

A payout that a limit holds has the status **Pending approval**.

1. Open **Payouts** and select the payout. Check the address and the amount.
2. Under **Approve**, enter a fresh two-factor code and click **Email me a code**.
3. Enter the 6-digit code from the email under **Code from the email** and click **Approve payout**.

The status changes to **Pending**, and the worker sends the payout.

The code works for 10 minutes, for 5 attempts, and only for the admin who got it. After that, click **Send a new code**. Another admin can start a new approval, which replaces the first code.

Turmite does not stop an admin from approving a payout that the same admin created. If two people must agree, make that a rule in your team.

On a testnet install without SMTP, the code is in the log of `api`.

## Stop a payout

- **Reject** ends a payout that waits for an approval or a verification.
- **Cancel payout** stops a payout before the worker signs it.

Both need a two-factor code and are final.

## The address book

The address book limits [API payouts](/docs/payouts-api/): they can only go to its entries. Open **Payouts → Address book** to add or remove an entry. Each change needs a two-factor code.

An entry has a label, a network, an address and, on Tron and TON, an optional memo. An EVM address in mixed case must have a correct checksum. When you remove an entry, API payouts to it stop.

## Needs review

**Needs review** means that Turmite cannot tell if the transaction happened. For example, another program used the hot wallet key. Do not create the payout again before you know. The recipient could get the money two times.

1. Open the hot wallet address in a block explorer.
2. Look for a transfer of the amount to the address of the payout.
3. In the payout, under **Resolve**, select **It was sent** or **It was not sent**.
4. Write what you checked, for example the transaction hash. Enter a two-factor code and click **Save decision**.

The status becomes **Sent** or **Failed**. The decision is final.

## Next

- [Payouts with the API](/docs/payouts-api/)
- [Hot wallets](/docs/hot-wallets/): how much to keep in them.
- [Payout problems](/docs/troubleshooting/#payouts)
