---
title: Contributing
seoTitle: Build from source and contribute
description: Build Turmite from source with Rust and Docker, run the tests, and send a pull request that passes the checks.
---

Turmite is a community project. The code, the issues and the pull requests are on [GitHub](https://github.com/turmitehq/turmite). Contributions are under the MIT license.

[Architecture](/docs/architecture/#where-the-code-is) shows where the code is.

Report security problems in private. Do not open a public issue. See [Reporting a vulnerability](/docs/report-vulnerability/).

## Requirements

- Rust 1.99.1. `rust-toolchain.toml` selects it when you use `rustup`.
- Docker with the Compose plugin, for PostgreSQL 18 and the testnet stack.
- Foundry, only to change the EVM contracts.
- Node.js 26 and pnpm 12, only for the SDK and the site. CI uses these versions.

## Build and run

1. Clone the repository:

   ```bash
   git clone https://github.com/turmitehq/turmite.git
   cd turmite
   ```

2. Start PostgreSQL. It listens on `127.0.0.1:5433`:

   ```bash
   docker compose -f deploy/testnets/docker-compose.yml up -d postgres
   ```

3. Run the server with mock chains:

   ```bash
   cargo run -- serve --demo
   ```

   The default of `TURMITE_DATABASE_URL` points to this database. Without `TURMITE_SITE_URL`, a testnet server uses `http://localhost:8080`. With `--demo`, Turmite makes a random `TURMITE_SECRET` when none is set.

4. Open the link that the log shows (`demo mode: open ...`) and create the first user. Without a fixed `TURMITE_SECRET`, the link changes at each start.

## Tests

```bash
cargo test
```

One test runs the checkout in a browser. It needs Node.js:

```bash
(cd crates/turmite/tests/browser && npm ci && npx playwright install --only-shell chromium)
cargo test --test browser -- --ignored
```

The tests need the PostgreSQL server from step 2. Each test makes its own database there. To use another server, set `TURMITE_TEST_PG=postgres://user:pass@host:port`. The default features build every chain, so the tests need no feature flag.

The real-chain tests skip unless `TURMITE_TEST_CHAINS` names their chain (`bitcoin,monero`) or is `all`. They need the [local testnet stack](#local-testnet-stack).

Before you send a pull request, also run:

```bash
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
```

For the EVM contracts:

```bash
cd contracts && forge test
```

Do not change the deployed contract bytecode without a migration plan. The factory bytecode decides every EVM deposit address.

## Local testnet stack

`deploy/testnets` runs PostgreSQL and a local node for each chain. All images run on `arm64` and `amd64`.

```bash
docker compose -f deploy/testnets/docker-compose.yml up -d                # PostgreSQL, Bitcoin, Monero, EVM
docker compose -f deploy/testnets/docker-compose.yml --profile all up -d  # adds Solana, Tron, TON

deploy/testnets/verify.sh     # checks each local node
scripts/e2e.sh                # every test, with the real-chain tests on every chain
```

`scripts/e2e.sh` fails when a real-chain test skips. The profile `public` adds clients for the public testnets (Bitcoin Signet, Monero Stagenet). Optional settings, such as API keys for `verify.sh --public`, go in `deploy/testnets/.env`. See `.env.example`. `deploy/testnets/README.md` lists the ports, the funding commands and the faucets.

## Pull requests

- Keep each pull request to one change.
- Tick the box of the [Contributor License Agreement](https://github.com/turmitehq/turmite/blob/main/CONTRIBUTOR_LICENSE_AGREEMENT.md) in the description. You keep the rights to your code.
- Add or update tests for the change.
- Update the docs in `site/src/content/docs/` when behavior changes.
- Write user-facing text in ASD-STE100 Simplified Technical English: short sentences, active voice, one fact per sentence.
- Do not add telemetry, analytics or third-party trackers.
- Do not add an environment variable that turns a feature on or off. Settings belong in the dashboard. Open an issue first if you think a new variable is necessary.

## The website

The site is an Astro project in `site/`:

```bash
cd site
pnpm install
pnpm dev
```

Before you send a change, run the checks that CI runs:

```bash
pnpm check
pnpm build
pnpm seo
pnpm check:docs
```

`pnpm check:docs` fails on a broken link or anchor, and on a variable or a `turmite` command in the docs that the code does not have.
