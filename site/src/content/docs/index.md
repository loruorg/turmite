---
title: Turmite documentation
seoTitle: 'Turmite docs: install, wallets, API and webhooks'
description: Install Turmite, connect your wallets and nodes, and take crypto payments in your shop.
sidebarTitle: Overview
keyFacts: true
---

Turmite is a crypto payment gateway that you run on your own server. Your shop creates an invoice, the customer pays, and the coins go to your own wallet. It is free, with the MIT license.

## Find your page

| You want to | Read |
|---|---|
| Try it on your computer, without real coins | [Quick start](/docs/quick-start/) |
| Install it on an empty server | [Install on a server](/docs/install/) |
| Install it with Dokploy, Coolify or another panel | [Dokploy and other panels](/docs/panels/) |
| Run it on a home server, or package it for an app store | [Home servers and app stores](/docs/home-servers/) |
| Connect a shop that you write yourself | [First payment](/docs/first-payment/) |
| Give the setup to a coding agent | [Set up with a coding agent](/docs/agents/) |
| Connect WooCommerce | [WooCommerce](/docs/woocommerce/) |
| Give the checkout your colours and logo | [Checkout theme](/docs/checkout-theme/) |
| Move from a hosted gateway | [Migrate](/docs/migrate/) |
| Know what happens if the server is hacked | [Security model](/docs/security-model/) |
| Fix a problem | [Troubleshooting](/docs/troubleshooting/) |

## How a payment works

1. Your shop sends `POST /v1/invoice` to your Turmite server and sends the customer to the checkout page.
2. The customer selects a coin and pays to an address that belongs to this payment only.
3. Turmite sees the transaction and waits for the confirmations.
4. The payment becomes `finished`. Your shop gets a signed [webhook](/docs/webhooks/) and ships the order.
5. The coins are in your wallet, or Turmite [sweeps](/docs/sweeps/) them there.

## What you need

- A Linux server and a host name.
- A wallet for each network that you accept. See [Wallets per chain](/docs/wallets/).
- A node for each network. For most networks, the URL of an RPC provider is enough. Bitcoin and Monero need your own node software. See [Choose nodes](/docs/node-providers/).
- A small balance for network fees, on EVM networks and for tokens on Tron and Solana. See [Hot wallets](/docs/hot-wallets/).

## Networks and coins

| Network | Coins |
|---|---|
| Bitcoin | BTC |
| Monero | XMR |
| Ethereum | ETH, USDC, USDT |
| Base | ETH, USDC |
| Polygon | POL, USDC, USDT |
| BNB Smart Chain | BNB, USDC, USDT |
| Tron | TRX, USDT |
| Solana | SOL, USDC, USDT |
| TON | TON |

[Tickers and networks](/docs/networks/) has the codes for the API. With your own Trocador key, customers can also [pay with any coin](/docs/exchange/).

## Who holds the keys

On Bitcoin, Monero and the EVM networks, the server has no key that can take a customer's payment. On Tron, Solana and TON, the server holds the key of each deposit address until the sweep. The [security model](/docs/security-model/) has the details for each chain.

## What Turmite does not do

- There is no hosted service and no account on turmite.com. You run the server.
- It does not convert coins, and it does not pay out in fiat money.
- It sends no telemetry. A daily [update check](/docs/upgrades/#update-checks) reads GitHub and sends only the version.

## For coding agents

- [Set up with a coding agent](/docs/agents/) has each step from the install to the first paid order, without a browser.
- [`/llms.txt`](/llms.txt) is an index of the docs. [`/llms-full.txt`](/llms-full.txt) has all pages in one file.
- Each page is also Markdown at its path with `.md`, for example [`/docs/webhooks.md`](/docs/webhooks.md).
- [`/openapi.yaml`](/openapi.yaml) describes the merchant API. Each server has an [MCP server](/docs/agents/#mcp-server) for it.
