---
name: turmite
description: Set up crypto payments for a shop with Turmite, a free self-hosted payment gateway for Bitcoin, Monero, Ethereum, Base, Polygon, BNB Smart Chain, Tron, Solana and TON with USDT and USDC. Use it to install a Turmite server, connect wallets and nodes, create invoices or payments, check webhook signatures, or move a shop from a hosted crypto gateway.
---

# Turmite

Turmite takes crypto payments on the user's own server. Customers pay to addresses that the user's keys control. A shop creates an invoice with one request and gets a signed webhook when it is paid.

Read https://turmite.com/docs/agents.md and follow it. On a server that has Turmite, run `turmite instructions` for the guide of that version, and `turmite check` for what is still necessary.

Never ask the user for a private key or a seed phrase. Turmite needs only addresses and public keys.
