---
title: Deploy on Dokploy, Coolify or another panel
seoTitle: Crypto payment gateway on Dokploy or Coolify
description: Run Turmite from one Compose file with environment variables, behind the reverse proxy of a hosting panel.
sidebarTitle: Dokploy and other panels
---

Use this page if your server already runs a hosting panel or a reverse proxy with TLS. The Compose file needs environment variables only. You do not run `turmite init`, and you copy no files to the server.

On an empty server, [the install script](/docs/install/) is simpler: it also sets up TLS. On a home server without a public domain, see [Home servers and app stores](/docs/home-servers/).

## The Compose file

The file is [`deploy/panel/docker-compose.yml`](https://github.com/turmitehq/turmite/blob/main/deploy/panel/docker-compose.yml) in the repository. It starts three services.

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
| `TURMITE_SETUP_CODE` | Your own setup code, 16 characters or more. Without it, the code is in the log of `api` |
| `TURMITE_VERSION` | An image tag, for example `0.8.5`. The default is `latest`. Set a version in production |
| `TURMITE_SMTP_URL`, `TURMITE_SMTP_FROM` | The mail server that sends payout approval codes. See [Environment variables](/docs/environment/) |
| `TURMITE_TRUSTED_PROXIES` | Address ranges of the proxies in front of the server. The default trusts private ranges, which includes the proxy of the panel. If Cloudflare is in front, use the value of [Keep the real visitor IP](/docs/reverse-proxy/#keep-the-real-visitor-ip) |

## Dokploy

1. Create a project, then **Create Service** → **Compose**.
2. Under **General**, choose **Raw** and paste the Compose file. As an alternative, choose **Git**, enter `https://github.com/turmitehq/turmite.git`, a release tag as the branch and the compose path `deploy/panel/docker-compose.yml`.
3. Under **Environment**, set the variables.
4. Under **Domains**, add your domain for the service `api` and port `8080`, with HTTPS on.
5. Click **Deploy**.
6. Open the log of the `api` service and follow the setup link in it. It makes the root account.

## Coolify and other panels

Add a service from a Compose file, paste the file and set the variables. Send the domain to the service `api`, port 8080. The setup link is in the log of `api`.

## The first start

While no account exists, `api` writes the setup link to its log. The link has a secret code, so a stranger who finds the server cannot make the first account. The code stops when the first account exists.

The `worker` makes the hot-wallet identity in the volume `secrets` on its first start and encrypts it with `TURMITE_HOT_PASSPHRASE`. It publishes only the public part of the identity in the database. If the file is missing later, the worker does not start and does not make a new one, because the old keys would be lost.

The start worked when `https://pay.example.com/healthz` answers `ok` and the log of `worker` has no line with `"level":"ERROR"`.

## Next

1. Turn on [two-factor authentication](/docs/dashboard/#two-factor-authentication).
2. Add [nodes](/docs/nodes/), [wallets](/docs/wallets/) and [hot wallets](/docs/hot-wallets/).
3. Connect your shop: [First payment](/docs/first-payment/).
4. Read the [Go-live checklist](/docs/go-live/).

The commands in these docs use the install script. On a panel, use the terminal of the `api` container and give the part from `turmite`, for example `turmite setup-link`.

## Back up

Keep a copy of these in another place:

- The variables, most of all `TURMITE_SECRET` and `TURMITE_HOT_PASSPHRASE`.
- The file `hot-identity.age` from the volume `secrets`: `docker cp <worker container>:/secrets/hot-identity.age .`
- A dump of the database, each day:

  ```bash
  docker exec <turmite-db container> pg_dump -U turmite -d turmite --clean --if-exists | gzip > turmite.sql.gz
  ```

To restore, stop `api` and `worker`, empty the database and load the dump:

```bash
(echo 'DROP SCHEMA public CASCADE; CREATE SCHEMA public;'; gzip -dc turmite.sql.gz) \
  | docker exec -i <turmite-db container> psql -U turmite -d turmite -v ON_ERROR_STOP=1 --single-transaction -q
```

Then do the steps in [After a restore](/docs/backups/#after-a-restore) and start the services.

## Upgrade

Change `TURMITE_VERSION` and deploy again. Make a dump of the database first. Migrations run at the start. See [Upgrades](/docs/upgrades/).

## Kubernetes

The repository has a manifest in [`deploy/k8s/turmite.yaml`](https://github.com/turmitehq/turmite/blob/main/deploy/k8s/turmite.yaml). The first lines of the file have the commands. Set the image tag and the host of the Ingress, and run one `worker` only.
