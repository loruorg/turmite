---
title: Payouts with the API
seoTitle: 'Crypto payout API: batches and verification'
description: Create a batch of payouts from your code, verify it with a two-factor code and follow its status.
sidebarTitle: Payouts with the API
---

Your server can send payouts, for example refunds. An API payout needs three things: the API key, the login of a project admin, and a two-factor code of that admin. It can only go to an address in the [address book](/docs/payouts/#the-address-book).

## Before you start

- A [hot wallet](/docs/hot-wallets/) with funds is assigned to the project.
- The destination is in the address book.
- The limits are set. With the default limits, every payout waits for an [approval](/docs/payouts/#approve-a-payout) in the dashboard.
- On mainnet, the user has two-factor authentication.

[Demo mode](/docs/quick-start/) has no payouts. Test on a testnet install.

## Create a payout

1. Get a token. `POST /v1/auth` takes the user's email address and password. The token is valid for 5 minutes.

   ```bash
   TOKEN=$(curl -s -X POST https://pay.example.com/v1/auth \
     -H "Content-Type: application/json" \
     -d '{"email": "ops@example.com", "password": "..."}' | jq -r .token)
   ```

2. Create a batch. A batch holds 1 to 100 withdrawals.

   ```bash
   curl -X POST https://pay.example.com/v1/payout \
     -H "x-api-key: $TM_API_KEY" \
     -H "Authorization: Bearer $TOKEN" \
     -H "Content-Type: application/json" \
     -d '{
       "withdrawals": [
         {
           "address": "TBMspfKq6FS8hXjXbxmFrpiN8xXmreBSmP",
           "currency": "usdttrc20",
           "amount": "250.00",
           "ipn_callback_url": "https://shop.example.com/turmite/payout-ipn",
           "unique_external_id": "refund-1042"
         }
       ]
     }'
   ```

   ```json
   {
     "id": "5000000713",
     "withdrawals": [
       {
         "id": "5000248325",
         "batch_withdrawal_id": "5000000713",
         "address": "TBMspfKq6FS8hXjXbxmFrpiN8xXmreBSmP",
         "extra_id": null,
         "currency": "usdttrc20",
         "network": "tron",
         "amount": "250",
         "fee": null,
         "fee_currency": "trx",
         "status": "pending-otp-verification",
         "hash": null,
         "error": null,
         "ipn_callback_url": "https://shop.example.com/turmite/payout-ipn",
         "payout_description": null,
         "unique_external_id": "refund-1042",
         "created_at": "2026-10-23T13:00:00.000Z",
         "requested_at": null,
         "updated_at": "2026-10-23T13:00:00.000Z"
       }
     ]
   }
   ```

   The answer is `201`. New payouts have the status `pending-otp-verification` until you verify the batch.

3. Verify the batch with the current two-factor code of the token's user.

   ```bash
   curl -X POST https://pay.example.com/v1/payout/5000000713/verify \
     -H "x-api-key: $TM_API_KEY" \
     -H "Authorization: Bearer $TOKEN" \
     -H "Content-Type: application/json" \
     -d '{"verification_code": "123456"}'
   ```

After the verification, the limits decide. A payout within the limits goes to `pending`. A payout that a limit holds goes to `pending-approval` until an admin approves it in the dashboard. The response is the batch with the new statuses.

The payout is complete when its status is `sent`. Follow it with [webhooks](/docs/webhooks/) or with `GET /v1/payout/{batch_id}`.

A two-factor code works one time. After 5 wrong codes, the user gets `429` for up to 15 minutes. On a testnet install, a user without two-factor authentication can verify without a code.

`POST /v1/auth` accepts 10 attempts per minute for each IP address and for each email address.

## Fields of a withdrawal

| Field | Required | Description |
|---|---|---|
| `address` | yes | Destination. It must be in the address book |
| `currency` | yes | Ticker, for example `usdttrc20` |
| `amount` | yes | Amount in `currency`. It cannot have more decimals than the ticker |
| `extra_id` | no | Memo, up to 120 characters, on Tron and TON only. Turmite sends it as a comment on TON and as a memo on Tron. On other networks the request gets `400` |
| `ipn_callback_url` | no | URL that receives the webhooks of this payout |
| `payout_description` | no | Text for your records, up to 500 characters |
| `unique_external_id` | no | Your idempotency ID, up to 255 characters |

An `ipn_callback_url` next to `withdrawals` applies to each withdrawal that has none.

When you send no `extra_id`, Turmite uses the memo of the address-book entry. If the address has several entries and all of them have a memo, the request gets `400`.

## Retry safely

Give each withdrawal a `unique_external_id`. After a timeout, send the same request again.

- With the same ticker, address, memo and amount, the response is the payout that exists.
- With other fields, the response is `409`.
- The same ID two times in one request gets `400`.

Without a `unique_external_id`, a retry creates a second payout.

## Read payouts

`GET /v1/payout/{batch_id}` returns one batch. It needs the API key only.

`GET /v1/payout` returns one page in `payouts`, with `limit`, `page`, `pagesCount` and `total`. It needs the API key and the token of a project member.

| Parameter | Description |
|---|---|
| `batch_id` | Only payouts of this batch |
| `status` | Only payouts with this status |
| `date_from`, `date_to` | Range of `created_at`. A date or a date-time |
| `order` | `asc` or `desc`. The default is `desc` |
| `limit` | Payouts per page, from 1 to 500. The default is 10 |
| `page` | Page number. The first page is 0 |

## The payout object

| Field | Description |
|---|---|
| `id` | Payout ID, numeric text |
| `batch_withdrawal_id` | ID of the batch, numeric text |
| `address`, `extra_id` | Destination and its memo |
| `currency` | Ticker |
| `network` | Network code in lowercase, for example `tron` |
| `amount` | Amount, a decimal string |
| `fee` | Network fee in `fee_currency` as a decimal string, or `null` before Turmite knows it. The hot wallet pays it |
| `fee_currency` | Native coin of the network, for example `trx` |
| `status` | See [Payout statuses](/docs/statuses/#payout-statuses) |
| `hash` | Transaction hash, or `null` |
| `error` | Error text, or `null` |
| `ipn_callback_url` | URL that receives the payout webhooks |
| `payout_description` | Your text |
| `unique_external_id` | Your idempotency ID |
| `created_at` | Time of creation |
| `requested_at` | Time when a node first accepted the transaction, or `null` |
| `updated_at` | Time of the last change |

Each status change after the creation sends a `payout.<status>` webhook with this object.

## Check an address and the fee

`POST /v1/payout/validate-address` checks an address for a ticker. A valid address gets `200` with the body `"OK"`. Another address gets `400`.

```bash
curl -X POST https://pay.example.com/v1/payout/validate-address \
  -H "x-api-key: $TM_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"address": "TBMspfKq6FS8hXjXbxmFrpiN8xXmreBSmP", "currency": "usdttrc20"}'
```

`GET /v1/payout/fee` estimates the network fee. It needs a connected node.

```bash
curl -H "x-api-key: $TM_API_KEY" "https://pay.example.com/v1/payout/fee?currency=usdttrc20&amount=250"
```

```json
{"currency": "usdttrc20", "amount": "250", "fee": 1.1, "network_fee": 4.2, "fee_currency": "trx"}
```

`network_fee` is in the native coin. `fee` is the same cost in `currency`. The hot wallet pays the fee, and the recipient gets the full amount.

## Errors

| Response | Cause |
|---|---|
| `400` | The address is not in the address book, the project has no hot wallet, the amount is below the minimum, or the network has no payouts |
| `401` | The token is missing or older than 5 minutes |
| `403` | The user is not a project admin, or has no two-factor authentication on mainnet |
| `409` | The `unique_external_id` belongs to another payout |
| `503` | No USD rate to check the minimum, or no node for the fee |

## Next

- [Payout statuses](/docs/statuses/#payout-statuses)
- [Verify webhooks](/docs/verify-webhooks/)
