---
title: Architecture
seoTitle: 'Architecture: api, worker and PostgreSQL'
description: How the two processes and PostgreSQL work together, what each one does on a timer, and where the code is.
sidebarTitle: Architecture
---

Turmite is one Rust binary with two roles, `api` and `worker`, and a PostgreSQL database. This page is for people who operate or change it.

```text
 customer browser --+
                    +--> Caddy (TLS) --> api --+
 your shop server --+                          |
                                               +--> PostgreSQL
                                               |
                                    worker ----+
                                      |
                                      +--> RPC nodes, webhook endpoints,
                                           Trocador, SMTP, GitHub
```

- `api` answers HTTP: the merchant API, the checkout and the dashboard. It holds no private key.
- `worker` does what is slow, periodic or needs a key. It opens no port.
- The two roles never call each other. They share only the database.

`turmite serve --role all`, the default, runs both in one process. The Docker Compose stack runs them apart. The [security model](/docs/security-model/#two-processes) explains why.

Run one `worker` for each install. You can run more than one `api`. Each `api` counts rate limits and wrong codes on its own.

## A payment, step by step

1. The shop calls `POST /v1/payment`, or the customer selects a coin on an invoice.
2. `api` gives the payment a [deposit address](#deposit-addresses). The status is `waiting`.
3. `worker` reads the address through the node of the network every 5 seconds, or every 15 seconds through TronGrid. A transfer sets `confirming`.
4. When the transfers with enough confirmations cover 99 % of the amount, the status is `confirmed`. In the same pass, `worker` credits the funds and sets `finished`.
5. Each change writes a webhook to a queue in the database. `worker` sends it.
6. `worker` [sweeps](/docs/sweeps/) the deposit, on the networks that need it.

`worker` watches a payment until one day after its window, and looks one more time after an outage. While no node of the network is connected, a payment does not expire until that day ends. After a crash, `worker` finds the webhooks and the sweeps that were not complete.

## Deposit addresses

| Family | Address | Made by |
|---|---|---|
| Bitcoin | Next receive address of the account key | `api`, through `bitcoind` |
| Monero | New subaddress of the view-only wallet | `api`, through `monero-wallet-rpc` |
| EVM | CREATE2 address from the factory of the project | `api` |
| Tron, Solana, TON | Next key of the deposit seed | `worker`. It keeps 25 free addresses per network in a pool, and `api` takes one |

The deposit seed is a random value from the first start. It is in the database, encrypted to the identity of the worker. When the pool is empty, the API answers `503` with `Retry-After: 30`.

## What the worker does on a timer

| Work | Interval |
|---|---|
| Check the open payments, one task per network | 5 seconds, TronGrid 15 seconds |
| Send the due webhooks | 5 seconds |
| Sign and track payouts | 5 seconds |
| Read the open swaps | 10 seconds |
| Fill the address pool | 30 seconds |
| Send EVM sweeps | 30 seconds |
| Check the nodes | 30 seconds |
| Check the sweeps of old payments | 60 seconds |
| Delete expired sessions | 1 hour |
| Look for updates | 1 minute after start, then once per day |

## Outgoing connections

Allow these in your firewall if it limits outgoing traffic.

| Target | `api` | `worker` |
|---|---|---|
| RPC nodes | Address checks, deposit addresses on Bitcoin, Monero and EVM, node probes every 120 seconds | Chain watching, sweeps, payouts, address pool, node probes every 30 seconds |
| CoinGecko, Coinbase | Prices for quotes and payout limits | Prices for EVM sweep batches |
| Trocador | Starts swaps. Fetches a swap when Trocador reports a change | Polls open swaps every 10 seconds. Refreshes the coin list once a day |
| SMTP server | Payout approval codes | Security advisory emails |
| GitHub | **Check now** on the Updates page | The daily update check |
| Webhook endpoints | None | Every delivery |
| Logo URLs | One download when an admin saves a logo URL | None |

## Where the code is

| Path | Contents |
|---|---|
| `crates/turmite/src/main.rs` | CLI entry point: `serve`, `init`, `migrate`, `setup-link`, `user reset2fa`, `user reset-password`, `counters raise`, `version`, `healthcheck` |
| `crates/turmite/src/init.rs` | `turmite init`: `.env` and `secrets/` |
| `crates/turmite/src/http/` | Merchant API, payout API, checkout, dashboard, static assets, middleware |
| `crates/turmite/src/db/` | PostgreSQL access, one file per area |
| `crates/turmite/src/chains/` | One driver per chain family, the node registry and failover, the EVM factory, the network catalog (`catalog.rs`) |
| `crates/turmite/src/worker/` | The background loops: chain watching, confirmations, sweeps, EVM batch sweeps, address pool refill |
| `crates/turmite/src/payouts/` | Payout limits, approval codes, the signer loop, one module per chain family |
| `crates/turmite/src/exchange/` | The Trocador client and swaps |
| `crates/turmite/src/webhooks.rs` | Webhook queue, signatures and delivery |
| `crates/turmite/src/auth/` | Passwords, two-factor codes, payout API tokens, rate limits |
| `crates/turmite/src/crypto.rs` | Sealing with `TURMITE_SECRET`, age encryption |
| `crates/turmite/src/hot.rs`, `identity.rs` | Hot wallets, and the identity of the worker |
| `crates/turmite/src/netguard.rs` | Outbound HTTP that refuses private addresses on mainnet |
| `crates/turmite/src/reducer.rs` | Payment status from the deposits |
| `crates/turmite/src/rates.rs` | Exchange rates: CoinGecko, Coinbase as check and fallback, cached for 60 seconds |
| `crates/turmite/src/updates.rs` | Update checks |
| `crates/turmite/src/branding.rs` | Logos, colors, return hosts |
| `crates/turmite/src/mail.rs` | Email over SMTP |
| `crates/turmite/templates/` | Server-rendered HTML for the dashboard and the checkout |
| `crates/turmite/assets/` | Static files embedded in the binary, served at `/assets/` |
| `crates/turmite/migrations/` | SQL migrations |
| `contracts/` | Foundry project: EVM `DepositFactory` and `DepositWallet` |
| `sdk/typescript/` | `@turmite/sdk` |
| `plugins/woocommerce/` | WooCommerce gateway plugin |
| `deploy/` | Docker Compose, the panel Compose file, Caddyfile, `install.sh`, Kubernetes manifest, local testnet stack |
| `scripts/` | `backup.sh`, `restore.sh`, `e2e.sh` |
| `site/` | This website and the docs |
| `openapi.yaml` | OpenAPI 3.1 description of the merchant API and webhook payloads |

## Data model

| Table | Holds |
|---|---|
| `settings` | Install settings: the deposit seed (age-encrypted to `TURMITE_HOT_RECIPIENT`), the public key of the worker, the update check state, the nodes in use |
| `users`, `sessions` | Dashboard users with a global role, and sessions stored as SHA-256 hashes |
| `projects`, `project_members` | One row per shop: name, sealed IPN secret, signature header, payment and invoice windows, branding, return URL and hosts, checkout domain, exchange settings with the sealed Trocador key. Members and their project role |
| `api_keys` | Project API keys, stored as SHA-256 hashes with the last four characters |
| `audit_log` | Every sign-in and sensitive action |
| `asset`, `network`, `asset_network` | Coins, networks (confirmations, enabled, last block) and tickers with decimals and token contracts |
| `nodes` | RPC nodes with sealed URLs, a display URL without credentials, a priority and health |
| `project_wallets` | Per project and network: address and memo, Bitcoin account key and check addresses, sealed Monero view key and restore height, EVM factory |
| `deposit_addresses`, `network_address_counter`, `family_address_counter` | Deposit addresses with their derivation index, the address pool, and the next index per network and per family |
| `evm_deposits`, `evm_scans`, `evm_txs` | The factory and cold wallet of each EVM deposit address, its watch state, and the deploy and flush transactions |
| `invoices`, `payments` | Invoices and payments with amounts, status, settlement, deposit address and expiry |
| `payment_transactions` | Every incoming transfer, with transaction, block and confirmations |
| `sweeps` | Transfers from deposit addresses to the cold wallet |
| `hot_wallets`, `project_hot_wallets` | age-encrypted hot keys, and the hot wallet of each project per family |
| `payout_settings`, `payout_addresses` | Payout limits and the address book of each project |
| `payout_batches`, `payouts`, `payout_attempts`, `payout_approval_codes` | Payout requests, their signed transactions, and the emailed approval codes as keyed hashes |
| `webhook_endpoints`, `webhook_deliveries` | Endpoints with sealed secrets, and the delivery queue |
| `exchange_coins`, `exchange_trades` | The coins Trocador lists, and the swaps customers started |

Each `turmite serve` process applies the migrations at start, under a lock.

## Next

- [Contributing](/docs/contributing/): build and test.
- [Threat model](/docs/threat-model/)
