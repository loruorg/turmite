# Turmite

Self-hosted crypto payment gateway: one Rust binary and PostgreSQL. The [README](README.md) has the folders,
[Contributing](https://turmite.com/docs/contributing/) the build and the tests, and
[Architecture](https://turmite.com/docs/architecture/) the code.

- `openapi.yaml`, `site/src/content/docs/` and `sdk/typescript` describe the merchant API. Change them with it. Shops of the common
  hosted-gateway API depend on its paths, fields, statuses and IPN signature: never break them.
- Rules for project settings are in `crates/turmite/src/projects.rs`. The dashboard and `turmite project` both use them.
- The rules for wallets and nodes are in `wallets.rs` and `nodes.rs`, for the dashboard and the command line.
- Coding agents set up Turmite without a browser. `site/src/content/docs/agents.md` is also the text of `turmite instructions`:
  after a change, copy the built page (`pnpm check:docs` prints the command). An MCP tool (`http/mcp.rs`) is a request of the
  merchant API. No tool sends money.
- Each page of the site has a Markdown copy at its address with `.md`. `data-md-skip` keeps a widget out of it. The key facts of the
  README and of the site are the same words (`keyFacts` in `site/src/lib/site.ts`).
- Never edit a migration that is in a release. Add a new file.
- The bytecode in `contracts/out-min` decides every EVM deposit address. Do not change it without a migration plan.
- A setting belongs in the dashboard, not in an environment variable.
- Facts about Turmite and other gateways are in `site/src/data/facts.json` only. State what the code or the source states.
- User-facing text is in ASD-STE100 Simplified Technical English. Name no hosted gateway as compatible: write "the
  common hosted-gateway API".

Before you finish: `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, and in
`site/` `pnpm check && pnpm build && pnpm seo && pnpm check:docs`.

Release: change the version in `crates/turmite/Cargo.toml`, `Cargo.lock` and the files that name it (search for the old
version), then push the tag `vX.Y.Z`. Website: commit, push, then `scripts/deploy-web.sh`.
