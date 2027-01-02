---
title: Choose nodes
seoTitle: Which RPC nodes to use for crypto payments
description: Which node to use for each network in production, and which public endpoints work for a trial.
sidebarTitle: Choose nodes
---

Seven of the nine networks work with the URL of an RPC provider. Bitcoin and Monero need software that you run.

## For a shop in production

| Network | Use | Second node |
|---|---|---|
| Ethereum, Base, Polygon, BNB Smart Chain, Solana | A paid plan of an RPC provider, or your own node | Another provider |
| Tron | TronGrid with an API key | Another provider with the `/v1/accounts` API |
| TON | toncenter with an API key | Your own toncenter API |
| Bitcoin | Your own Bitcoin Core | Another Bitcoin Core |
| Monero | Your own `monero-wallet-rpc`, best with your own `monerod` | Another wallet RPC |

An EVM node must allow `eth_getLogs` and keep the state of the last 64 blocks or more. The free plan of TronGrid is enough for some tens of payments per day.

Run your own chain nodes on another machine than Turmite. They need much more disk, memory and CPU.

## Bitcoin and Monero with a panel

For an install from the panel Compose file, [`deploy/panel/nodes.yml`](https://github.com/turmitehq/turmite/blob/main/deploy/panel/nodes.yml) runs Bitcoin Core and Monero next to it. No port is open. You set two variables: the network of the Turmite stack and an RPC password. The comments in the file show the URLs for the dashboard.

- Disk: about 120 GB for each chain. Both are pruned.
- The first sync takes a day or more. Bitcoin takes no payments until then.
- Monero works at once. Until your `monerod` is in step, Turmite uses a second wallet RPC with a public node.

## How many requests Turmite sends

Turmite checks an open payment every 5 seconds, and every 15 seconds through TronGrid. After it is paid, it checks it every 5 minutes until one day after the payment window. Each check takes 1 to 4 requests. A payment that is paid in a few minutes uses about 1000 requests in total.

## Public endpoints for a trial

These need no key. On 28 December 2026 we read the chain, the height and one real transfer of each coin through them. Their limits can change at any time.

| Network | Passed | Limits | Did not pass |
|---|---|---|---|
| Ethereum | `https://ethereum-rpc.publicnode.com` | State of the last 80 to 119 blocks | `rpc.flashbots.net` refuses contract calls. `eth.drpc.org` hit its rate limit |
| Base | `https://base-rpc.publicnode.com`, `https://base.drpc.org` | dRPC: 100 blocks per log request | `mainnet.base.org` limits log requests |
| Polygon | `https://polygon-bor-rpc.publicnode.com`, `https://polygon.drpc.org` | PublicNode: state of the last 80 to 119 blocks. dRPC: 100 blocks per log request | |
| BNB Smart Chain | `https://bsc-rpc.publicnode.com` | | `bsc-dataseed.bnbchain.org` refuses log requests. `bsc.drpc.org` hit its rate limit |
| Tron | `https://api.trongrid.io` | 300 credits per second without a key. The free plan has 500 per second and 3,000,000 per day. Each check of an open payment costs 200. Turmite keeps its requests below the limit per second, so it checks one payment per second with a key, and 3 payments in 5 seconds without one | |
| Tron | `https://tron-rpc.publicnode.com` | Balances only, no history | |
| Solana | `https://solana-rpc.publicnode.com` | | `api.mainnet-beta.solana.com` limits requests per IP address. Payments passed, but the check took minutes |
| TON | `https://toncenter.com/api/v2` | 1 request per second without a key | |
| Bitcoin | `https://bitcoin-rpc.publicnode.com` answers, but Turmite cannot use it | No wallet calls | |
| Monero | A `monero-wallet-rpc` of your own with `node.sethforprivacy.com:18089` as its daemon | The daemon sees your IP address | |

To repeat this check from the source tree, with the [test database](/docs/contributing/#build-and-run) running:

```bash
cargo test --test mainnet_check -- --ignored --nocapture
```

## For a testnet install

Use the testnet endpoint of the same provider, for example `https://base-sepolia-rpc.publicnode.com`, `https://api.devnet.solana.com`, `https://nile.trongrid.io` or `https://testnet.toncenter.com/api/v2`.

## Next

[Add the nodes](/docs/nodes/#add-a-node) in the dashboard.
