---
title: Hot wallets
seoTitle: Hot wallets for crypto payouts and gas fees
description: Make or import a hot wallet, assign it to a project and keep the right balance for fees and payouts.
sidebarTitle: Hot wallets
---

A hot wallet is a key that Turmite holds. It pays the network fees of sweeps, and it sends [payouts](/docs/payouts/). Bitcoin and Monero need none.

| Family | You need a hot wallet for |
|---|---|
| EVM (Ethereum, Base, Polygon, BNB Smart Chain) | Every sweep, and payouts |
| Tron | USDT sweeps, and payouts |
| Solana | Token sweeps, and payouts |
| TON | Payouts only |

Without it, the funds of these sweeps stay at the deposit addresses until you add one.

## Set up a hot wallet

You need the `root` or `admin` role. Each step needs a fresh two-factor code.

1. Open **Server → Hot wallets**.
2. Under **Make a hot wallet**, select the family, enter a label and click **Make wallet**. One EVM key works on the four EVM networks.
3. Under **Assign to a project**, select the project, the family and the hot wallet. Click **Save**. One hot wallet can serve many projects.
4. Send the native coin to the address that the page shows: ETH, POL, BNB, TRX, SOL or TON. For payouts in a token, send the token too.

The page shows the balance on each network that has a node.

### Import a key

Under **Import a key**, enter a key that you have.

| Family | Format |
|---|---|
| EVM, Tron | 64 hex characters |
| Solana | The base58 keypair, or the byte array of a keypair file |
| TON | The 24 words, or the 32-byte seed in hex. The wallet version is v4r2 |

Use a key that no other program signs with. Turmite must be the only sender from the address. If not, a payout can end in [needs review](/docs/payouts/#needs-review).

## Keep a small balance

A person who controls the server can spend a hot wallet. Keep about one week of fees and payouts in it, and refill it from your cold wallet.

Check the balance on **Server → Hot wallets**. When it is too low, sweeps and payouts wait, and nothing is lost.

## How the key is protected

- The `api` process encrypts a new key with [age](https://age-encryption.org) to the public key of the worker. It cannot decrypt it.
- Only the `worker` process can decrypt the key. It needs the identity file and the passphrase.
- Nobody can see or export a key after you store it.

If you lose the identity file or the passphrase, the keys are lost. See [Backups and restore](/docs/backups/).

## Replace a hot wallet

1. Make the new hot wallet.
2. Send the balance of the old one to the new address with a [payout](/docs/payouts/#send-a-payout). Wait until it is sent.
3. Assign the new hot wallet to the projects.

Turmite has no button to delete a hot wallet. An old one without a balance does no harm.

## Next

- [Sweeps](/docs/sweeps/): when the hot wallet pays.
- [Payouts](/docs/payouts/): limits and approvals.
