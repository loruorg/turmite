---
title: Wallets per chain
seoTitle: 'Connect your wallets: xpub, view key, cold wallet'
description: Set where each network sends your money, and check the first deposit address before you take payments.
sidebarTitle: Wallets
---

Each project has its own wallets. You give Turmite an address or a public key for each network, and the payments of the project go there.

| Network | You give Turmite | Where a payment goes |
|---|---|---|
| Bitcoin | The account public key (`xpub` or `zpub`) | To a receive address of your wallet |
| Monero | The primary address and the private view key | To a subaddress of your wallet |
| Ethereum, Base, Polygon, BNB Smart Chain | One cold wallet address | To a deposit contract that can only pay your cold wallet |
| Tron, Solana, TON | Your address | To a key of the server, then in a [sweep](/docs/sweeps/) to your address |

Use a hardware wallet or a multisig. Turmite never needs its private key.

## Before you start

- You need the `project_admin` role. Each save needs a fresh two-factor code.
- The network needs a [connected node](/docs/nodes/). The checkout offers a coin only when its network has a wallet and a connected node.
- The **Wallets** page shows only the networks that are on.

## Bitcoin

1. In your wallet, export the account public key of a native SegWit (BIP84) account. On mainnet it starts with `zpub` or `xpub`. On Signet it starts with `vpub` or `tpub`.
2. Open **Wallets**. In the Bitcoin card, paste the key in **Account key**. Enter a two-factor code and click **Save**.
3. Compare the three addresses that the card shows with the first three receive addresses of your wallet. They must be the same.

[How to generate Bitcoin addresses from an xpub](https://blog.turmite.com/generate-bitcoin-addresses-xpub) shows how to check them with Bitcoin Core.

If they are different, do not take payments with this key. An `xpub` can come from a legacy account, and your wallet does not look for payments at these addresses. If the card shows no addresses, connect a node and save again.

Turmite refuses private keys, `ypub` keys, multisig keys and keys of the wrong network.

### Set the gap limit

Each payment uses a new address, and expired payments leave unused ones. Many wallets stop to look after 20 unused addresses. In your wallet, set the gap limit above the number of open payments. Use the account for this shop only.

Projects with the same key share one address counter. Two installs do not, so give each install its own account.

## Monero

1. In your wallet, find the primary address and the private view key. Never enter the spend key.
2. Open **Wallets** and fill in the Monero card.

   | Field | Value |
   |---|---|
   | **Primary address** | 95 characters. It starts with `4` on mainnet and with `5` on Stagenet |
   | **Private view key** | 64 hex characters |
   | **Restore height** | Leave it empty to start at the current block, or at the height that another project saved for this address |

3. Enter a two-factor code and click **Save**. The card shows the address and that the view key is saved.

Turmite checks that the view key belongs to the address. It can then see payments, but it cannot spend. The key is stored encrypted and never shown again, so each save needs it again.

Projects can use one Monero wallet together: enter the same address, the same view key and leave the restore height empty. Two installs cannot, so give each install its own wallet.

Open payments stay with the wallet of the time when they were made.

## Ethereum, Base, Polygon and BNB Smart Chain

One cold wallet serves the four networks. Turmite computes a factory contract from its address. The factory makes a deposit contract for each payment, and these contracts can only send to that cold wallet.

1. Open **Wallets**. In the **EVM networks** card, enter **Cold wallet address**.
2. Enter a fresh code in **Two-factor code** and click **Save**. The card shows the factory address.
3. Assign an EVM hot wallet to the project. See [Hot wallets](/docs/hot-wallets/).
4. On each network that shows **Not deployed**, enter a fresh code and click **Deploy now**. The worker sends the deployment from the project's EVM hot wallet within a minute.

When the card shows **Deployed**, the network is ready. A customer can pay before that: the first sweep deploys what is missing. To pay the deployment yourself, open **Deploy the factory from your own wallet** and send the transaction that it shows.

If the cold wallet is a contract, for example a multisig, it must exist at the same address on each network that you use. Funds that go to an address with no wallet behind it are lost.

After you change the cold wallet, new payments go to the new one. Payments from before the change still go to the old one.

## Tron, Solana and TON

1. Open **Wallets** and find the card of the network.
2. Enter your **Address**. On TON, enter a **Memo** if the destination needs one.
3. Enter a two-factor code and click **Save**.

On Solana, enter the address of your wallet. Turmite refuses the address of a token account.

These chains have no deposit contracts, so the server holds the key of each deposit address until the sweep. See [Security model](/docs/security-model/).

## Test each wallet

Send a small real payment on each network. Check that:

1. The payment reaches `finished`.
2. The funds are in your wallet. On all networks except Bitcoin and Monero, they arrive with the [sweep](/docs/sweeps/).

## Stop one network

Click **Stop taking payments on** in the card of the network. New customers do not see its coins. Open payments continue. **Take payments on** starts it again.

## Next

- [Hot wallets](/docs/hot-wallets/): the fees for sweeps on EVM, Tron and Solana.
- [Go-live checklist](/docs/go-live/)
