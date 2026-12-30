# Turmite

Self-hosted crypto payments. You run the server, the coins go to your own wallets, and no third party holds funds or sees your orders. Free and open source (MIT).

- Bitcoin, Monero, Ethereum, Base, Polygon, BNB Smart Chain, Tron, Solana and TON, with USDT and USDC where the chain has them.
- A hosted checkout with your logo and colours, invoices, payment links and signed webhooks.
- Payouts with limits and approvals, team roles, two-factor sign-in and an audit log.
- A merchant API compatible with the common hosted-gateway API.

[Website](https://turmite.com) | [Docs](https://turmite.com/docs/) | [Source](https://github.com/loruorg/turmite) | [WooCommerce plugin](https://turmite.com/docs/woocommerce/) | [TypeScript SDK](https://www.npmjs.com/package/@turmite/sdk)

## Install on a server

On Ubuntu or Debian, with Docker Compose, PostgreSQL and TLS:

```sh
curl -fsSL https://turmite.com/install.sh | sudo sh -s -- --site-url https://pay.example.com
```

Read [Install on a server](https://turmite.com/docs/install/) first.

## Try it on your computer

Demo mode uses simulated chains. No real coins move, and you need no nodes or wallets. The Compose file is in [Quick start](https://turmite.com/docs/quick-start/).

## Set it up with a coding agent

The image prints its guide for agents. Each step from the install to the first paid order has a command:

```sh
docker run --rm loruorg/turmite instructions
```

The same guide is at https://turmite.com/docs/agents.md. Each server has an MCP server at `/v1/mcp`.

## Tags

- `latest`: the newest stable release.
- `X.Y.Z`: one release, for example `0.7.0`. Use this in production.

Platforms: `linux/amd64` and `linux/arm64`. Each release has an SBOM and a build attestation. To check it:

```sh
gh attestation verify oci://index.docker.io/loruorg/turmite:0.7.0 --repo loruorg/turmite
```

## Processes

The image has one binary with two roles.

- `serve --role api` answers the API, the checkout and the dashboard on port 8080. It holds no private key. `GET /healthz` answers `ok`.
- `serve --role worker` watches the chains and sends webhooks, sweeps and payouts. It opens no port.

The variables are in [Environment variables](https://turmite.com/docs/environment/).

## Help

Questions: contact@turmite.com. Bugs: [GitHub issues](https://github.com/loruorg/turmite/issues). Security reports: [SECURITY.md](https://github.com/loruorg/turmite/blob/main/SECURITY.md).
