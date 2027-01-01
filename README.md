# Turmite

Self-hosted crypto payments. You run the server, the coins go to your own wallets, and no third party holds funds or sees your orders.

- Payments and invoices with a hosted checkout that has your logo and colors.
- Bitcoin (watch-only xpub), Monero (view-only wallet), Ethereum, Base, Polygon, BNB Smart Chain, Tron, Solana and TON, with USDT and USDC where the chain has them.
- Signed webhooks, payouts from hot wallets with approvals, projects, team roles and two-factor sign-in.
- With your own Trocador key, customers can pay with other coins.
- Merchant API compatible with the common hosted-gateway API: to move a shop, change the base URL, the API key and the IPN secret.
- [Plugins](https://turmite.com/integrations/) for WooCommerce, PrestaShop, OpenCart, Magento, Shopware, Odoo, Drupal Commerce, Medusa, Bagisto, HikaShop, VirtueMart, WHMCS, Paymenter, FOSSBilling, Moodle and n8n.
- SDKs for [TypeScript](https://turmite.com/docs/sdk/) and [PHP](https://turmite.com/docs/php/).

## Key facts

- What it is: A self-hosted crypto payment gateway for shops and developers. It takes Bitcoin, Monero, Ethereum, Base, Polygon, BNB Smart Chain, Tron, Solana and TON, with USDT and USDC.
- Price: Free, with the MIT license. No fee per payment, no account and no paid edition. You pay for your server and the network fees.
- How to start: Try demo mode on your computer with Docker. Then install Turmite on a Linux server with one command.
- Main difference: Customers pay to addresses that your keys control. No other company holds the money or sees your orders.

## Start

```sh
curl -fsSL https://turmite.com/install.sh | sudo sh -s -- --site-url https://pay.example.com
```

Read [Install on a server](https://turmite.com/docs/install/) first. To try it on your computer with simulated chains, see [Quick start](https://turmite.com/docs/quick-start/). With Dokploy, Coolify or another panel, see [Dokploy and other panels](https://turmite.com/docs/panels/).

A coding agent can do the setup: give it [the guide for agents](https://turmite.com/docs/agents.md), or install the skill with `npx skills add turmitehq/turmite`. Each server has an MCP server at `/v1/mcp`.

## Repository

| Path | Content |
| --- | --- |
| `crates/turmite` | Server: API, checkout, dashboard and chain watcher (Rust) |
| `contracts` | EVM deposit contracts (Solidity, Foundry) |
| `sdk/typescript` | `@turmite/sdk` |
| `plugins/woocommerce` | WooCommerce plugin |
| `skills/turmite` | Skill for coding agents |
| `deploy` | Docker Compose, Caddy, Kubernetes and local testnets |
| `site` | turmite.com and the docs |
| `openapi.yaml` | API reference |

## Develop

Requirements: Rust (version in `rust-toolchain.toml`) and Docker, which runs PostgreSQL 18.

```sh
docker compose -f deploy/testnets/docker-compose.yml up -d postgres
cargo test
```

Tests use PostgreSQL on `127.0.0.1:5433`. To use another server, set `TURMITE_TEST_PG=postgres://user:pass@host:port`.

The web fonts of the site and the dashboard come from `site/scripts/subset-fonts.py`. After new characters in content or UI text, a new font weight or OpenType feature in CSS, or a font update, run `pnpm build && uv run scripts/subset-fonts.py` in `site/` and commit the result.

See [Contributing](https://turmite.com/docs/contributing/).

## Star History

<a href="https://gitdebt.com/turmitehq/turmite?ref=readme">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.gitdebt.com/api/repos/turmitehq/turmite/chart.svg?theme=dark&animate=1" />
    <img alt="Cumulative GitHub stars for turmitehq/turmite over time" src="https://api.gitdebt.com/api/repos/turmitehq/turmite/chart.svg?theme=light&animate=1" />
  </picture>
</a>

## Contributors

<a href="https://gitdebt.com/turmitehq/turmite?ref=readme">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.gitdebt.com/api/repos/turmitehq/turmite/stats/contributors.svg?theme=dark&animate=1" />
    <img alt="Everyone who has landed commits in turmitehq/turmite, ranked by commit count" src="https://api.gitdebt.com/api/repos/turmitehq/turmite/stats/contributors.svg?theme=light&animate=1" />
  </picture>
</a>

## Contact

[contact@turmite.com](mailto:contact@turmite.com). Security reports: [SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE). The WooCommerce plugin is GPLv2 or later.

[![As seen on Open Source Alternatives](https://www.opensourcealternatives.to/badge-osa.svg)](https://www.opensourcealternatives.to)
