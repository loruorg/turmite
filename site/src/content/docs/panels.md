---
title: Deploy on Dokploy, Coolify or another panel
description: Run Turmite from one Compose file with environment variables, behind the reverse proxy of a hosting panel.
sidebarTitle: Dokploy and other panels
---

Use this page if your server already runs a hosting panel or a reverse proxy with TLS. The Compose file needs environment variables only. You do not run `turmite init`, and you copy no files to the server.

On an empty server, [the install script](/docs/install/) is simpler: it also sets up TLS.

## The Compose file

The file is [`deploy/panel/docker-compose.yml`](https://github.com/loruorg/turmite/blob/main/deploy/panel/docker-compose.yml) in the repository. It starts three services.

| Service | Runs | Port |
|---|---|---|
| `turmite-db` | PostgreSQL 18 | None published |
| `api` | API, checkout and dashboard. It holds no private key | 8080, for the proxy |
| `worker` | Chains, webhooks, sweeps and payouts | None |

## Variables

Set these variables in the panel before the first start.

| Variable | Value |
|---|---|
| `TURMITE_SITE_URL` | The public URL, for example `https://pay.example.com` |
| `TURMITE_MODE` | `mainnet` or `testnet`. An install keeps its mode |
| `TURMITE_SECRET` | 64 hex characters: `openssl rand -hex 32` |
| `TURMITE_HOT_PASSPHRASE` | 12 characters or more: `openssl rand -hex 24` |
| `POSTGRES_PASSWORD` | Letters and digits only, because it goes into a URL: `openssl rand -hex 24` |

These are optional.

| Variable | Value |
|---|---|
| `TURMITE_VERSION` | An image tag, for example `0.2.0`. The default is `latest`. Set a version in production |
| `TURMITE_SMTP_URL`, `TURMITE_SMTP_FROM` | The mail server that sends payout approval codes. See [Environment variables](/docs/environment/) |
| `TURMITE_TRUSTED_PROXIES` | Address ranges of the proxies in front of the server. The default trusts private ranges, which includes the proxy of the panel. Add the Cloudflare ranges if Cloudflare is in front. See [Reverse proxy](/docs/reverse-proxy/) |

## Dokploy

1. Create a project, then **Create Service** → **Compose**.
2. Under **General**, choose **Raw** and paste the Compose file. As an alternative, choose **Git**, enter `https://github.com/loruorg/turmite.git`, a release tag as the branch and the compose path `deploy/panel/docker-compose.yml`.
3. Under **Environment**, set the variables.
4. Under **Domains**, add your domain for the service `api` and port `8080`, with HTTPS on.
5. Click **Deploy**.
6. Open the log of the `api` service and follow the setup link in it. It makes the root account.

## Coolify and others

Add a service from a Compose file, paste the file and set the variables. Send the domain to the service `api`, port 8080. The setup link is in the log of `api`.

## The first start

While no account exists, `api` writes the setup link to its log. The link has a secret code, so a stranger who finds the server cannot make the first account. The code stops when the first account exists.

The `worker` makes the hot-wallet identity in the volume `secrets` on its first start and encrypts it with `TURMITE_HOT_PASSPHRASE`. It publishes only the public part of the identity in the database. If the file is missing later, the worker does not start and does not make a new one, because the old keys would be lost.

Next, turn on two-factor sign-in, add [nodes](/docs/nodes/) and [wallets](/docs/wallets/), and read [Before you go live](/docs/go-live/).

## Back up

Keep a copy of these in another place:

- the variables, most of all `TURMITE_SECRET` and `TURMITE_HOT_PASSPHRASE`;
- the volume `secrets` with the file `hot-identity.age`;
- a dump of the database: `docker exec <turmite-db container> pg_dump -U turmite -d turmite --clean --if-exists`.

See [Backups](/docs/backups/).

## Upgrade

Change `TURMITE_VERSION` and deploy again. Make a dump of the database first. Migrations run at the start. See [Upgrades](/docs/upgrades/).
