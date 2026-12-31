---
title: Networks and nodes
seoTitle: Connect RPC nodes for nine crypto networks
description: Connect Turmite to each chain with an RPC node, add a second node for failover, and set confirmations and tokens.
sidebarTitle: Networks and nodes
---

Turmite reads each chain through nodes that you add. A network without a connected node takes no payments. If you have no nodes yet, see [Choose nodes](/docs/node-providers/).

You need the `root` or `admin` role.

## Add a node

1. Open **Server → Networks**.
2. In the card of the network, enter the URL in **Add node**. See [Node URLs](#node-urls).
3. Optional: enter a **Label**.
4. Enter a fresh **Two-factor code** and click **Add**.

The card shows **Connected** and a recent block. If it shows **Not connected**, the table of nodes has the error.

Add a second node of another provider for each network on mainnet. Turmite then changes to it when the first one fails.

To remove a node, enter a two-factor code next to it and click **Remove**.

## Node URLs

| Family | Node | Example URL |
|---|---|---|
| Bitcoin | Bitcoin Core (`bitcoind`) JSON-RPC with wallet support. Put the RPC user and password in the URL | `http://user:password@bitcoind:8332` |
| Monero | `monero-wallet-rpc`, started with `--wallet-dir` and `--disable-rpc-login` | `http://monero-wallet-rpc:18083` |
| EVM | Ethereum JSON-RPC | `https://eth-mainnet.g.alchemy.com/v2/KEY` |
| Tron | Tron full node HTTP API | `https://api.trongrid.io` |
| Solana | Solana JSON-RPC | `https://api.mainnet-beta.solana.com` |
| TON | toncenter HTTP API v2 | `https://toncenter.com/api/v2` |

- A key in the path works for each provider that uses it.
- For Tron and TON, add the key as `?apikey=` or `?api_key=`. Turmite sends it in the header that the provider reads.
- For Bitcoin, put the RPC user and password in the URL.

Turmite stores the URL encrypted. The dashboard and the logs show it without the user, the password, the query and a long path.

### Bitcoin

Turmite makes a watch-only wallet for each project on your `bitcoind`, with the name `turmite-p<project id>`. Use one `bitcoind` for one install.

A `bitcoind` that you add later scans the chain from the day when you saved the account key. The scan can take minutes. A pruned node must still have these blocks.

### Monero

Start `monero-wallet-rpc` with `--wallet-dir` and `--disable-rpc-login`. Give Turmite its own one, on a private network: the wallet files have no password, and each shows the payments of a project.

Turmite makes one view-only wallet file for each project. A second wallet RPC makes these files again when Turmite changes to it, and scans from the restore height. Payments wait during the scan.

### Tron

Use a node with the `/v1/accounts` history API, for example TronGrid. A plain full node gives only balances. Turmite then does not see a second deposit that arrives after a sweep.

TRX that a smart contract sends does not count. TRX from a wallet or an exchange does.

## What Turmite checks

A node of the wrong network does not connect.

| Family | Check |
|---|---|
| EVM | The node's chain ID must be the network's chain ID |
| Solana | The genesis hash must be mainnet-beta on a mainnet install and devnet on a testnet install. On a testnet install, a local URL is also accepted |
| Bitcoin | The chain must be `main` on a mainnet install and a test chain on a testnet install |
| Monero | When Turmite makes a wallet, the wallet RPC must accept the address for its network |
| Tron | The genesis block (block 0) must be mainnet on a mainnet install. A testnet install accepts Nile, Shasta and a local chain, but not mainnet |
| TON | The masterchain zerostate must be mainnet on a mainnet install. A testnet install accepts the public testnet and a local chain, but not mainnet |

A Bitcoin or Monero node in its first sync does not connect either. The table shows the block that it reached. When it is in step, Turmite connects it without a restart.

## Failover

The order of the nodes is the order in which you added them.

- The `worker` checks each node every 30 seconds, and the `api` every 120 seconds.
- A node fails a check when it does not answer in 15 seconds, or when it is too far behind the best node of the network.
- After two failed checks in a row, Turmite changes to the next healthy node.
- When a node earlier in the order passes two checks in a row, Turmite changes back.

**In use** marks the node that the worker reads. Each change writes `node.failover` to the audit log.

| Network | A node fails when it is more blocks behind than |
|---|---|
| Bitcoin | 2 |
| Monero | 3 |
| Ethereum | 10 |
| Base, Polygon | 60 |
| BNB Smart Chain | 160 |
| Solana | 300 |
| Tron, TON | 40 |

## Confirmations

A deposit counts when it has the number of confirmations of its network. The defaults are in [Tickers and networks](/docs/networks/#confirmations).

1. In the card of the network, change **Confirmations**, from 0 to 10000.
2. To lower the number, enter a two-factor code.
3. Click **Save**.

Keep the default or raise it. A low number pays out an order for a deposit that a chain reorganization can remove. Do not use 0 on mainnet. On TON, the number has no effect.

**Network on** in the same form turns the network on or off.

## Tokens

Open **Assets** in the card of a network to see its tickers and contracts.

- To turn a ticker on or off, change **On**, enter a two-factor code and click **Save assets**.
- To add a token of an EVM network, Tron or Solana, enter **Asset**, **Ticker**, **Decimals** and **Contract**. Enter a two-factor code and click **Add token**. Copy the contract from the issuer of the token.

Turmite reads the decimals from the contract and refuses another number, so the network needs a connected node. The ticker has 2 to 20 lowercase letters and digits.

## When a network falls behind

**No new block** shows after 60 minutes on Bitcoin, 20 minutes on Monero and 5 minutes on the other networks.

1. Read the error of the node on the page.
2. Read the worker log: `sudo docker compose logs --since 1h worker | grep -i error`.
3. Add another node, or replace the one that fails.

When a node answers again, Turmite finds the deposits from the time between. It watches a payment until one day after its payment window.

## Trust in a node

A node cannot move your funds, because Turmite signs each transaction itself. It can report a deposit that did not happen. Use a node that you run or pay for, and check a large order on a block explorer.

## Next

- [Wallets per chain](/docs/wallets/)
- [Monitoring and logs](/docs/monitoring/)
