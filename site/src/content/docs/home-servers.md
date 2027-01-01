---
title: Home servers and app stores
seoTitle: Crypto payments from a home server
description: Start Turmite at a local address, set the public address in the dashboard, and package Turmite for the app store of a home server.
sidebarTitle: Home servers and app stores
---

A home server opens its apps at a local address such as `http://umbrel.local:8080`. Customers need a public address with HTTPS. Without the variable `TURMITE_SITE_URL`, Turmite starts at the local address first, and you set the public address in the dashboard.

## First start

1. Open Turmite from your home server.
2. Enter the setup code. An app store shows it as the password of the app.
3. Create the root account and turn on [two-factor authentication](/docs/dashboard/#two-factor-authentication).
4. [Give the server a public address](#give-the-server-a-public-address).
5. Add [wallets](/docs/wallets/) and connect your shop: [First payment](/docs/first-payment/).

## Give the server a public address

You need a domain. A tunnel sends it to your home server and gives it HTTPS, without an open port in your router. With [Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/):

1. Add your domain to Cloudflare and install the tunnel on the home server.
2. Add a public host name to the tunnel, for example `pay.example.com`. As the service, enter the local address of Turmite, for example `http://umbrel.local:8080`. Leave **HTTP Host Header** empty.
3. In Turmite, open **Server → Public address**, enter `https://pay.example.com` with a fresh two-factor code and click **Save**.

Turmite opens the address and tells you if it got an answer. Until an address is set, it creates no payments and no invoices. A project with its own [checkout domain](/docs/projects/#give-a-project-a-checkout-domain) does not need the address.

If you change the address later, payment links that you already sent stop working.

## What each address opens

| Address | Dashboard | Checkout and API |
|---|---|---|
| The public address | Yes | Yes |
| A local address, also over plain HTTP | Yes | No. On testnet, yes |
| A project's checkout domain | No | Yes |
| Any other host name or public IP address | No | No |

These addresses are local: private IP addresses, names without a dot, and names that end in `.local`, `.localhost`, `.lan`, `.home`, `.home.arpa`, `.internal` or `.onion`.

To keep the dashboard off the public address, see [Private dashboard](/docs/private-dashboard/).

## Security at a local address

- Plain HTTP is not encrypted. A person on your network can read your password and take over your session. Use HTTPS when your home server has it.
- All apps on one host name get the same cookies from the browser, on every port. Install only apps that you trust.

## Limits

The mail server is a variable, `TURMITE_SMTP_URL`. On mainnet, Turmite sends the approval codes of [held payouts](/docs/payouts/) by email. Without a mail server, you cannot approve them. Payments and sweeps need no mail.

## Package Turmite for an app store

Use the image [`turmitehq/turmite`](https://hub.docker.com/r/turmitehq/turmite) with a fixed version, and PostgreSQL 18. One container with `serve --role all` is enough. Two containers, `serve --role api` and `serve --role worker`, keep the hot wallet keys out of the process that answers the web. The [Compose file for panels](/docs/panels/#the-compose-file) shows both.

| Variable | Value |
|---|---|
| `TURMITE_SITE_URL` | Do not set it |
| `TURMITE_MODE` | `mainnet` |
| `TURMITE_DATABASE_URL` | The PostgreSQL URL |
| `TURMITE_SETUP_CODE` | A random value for each install, with 16 characters or more. Show it to the user |
| `TURMITE_SECRET` | 64 hex characters for each install. It must never change |
| `TURMITE_HOT_PASSPHRASE` | A random value for each install, with 12 characters or more. It must never change |
| `TURMITE_HOT_IDENTITY_FILE` | A path in a volume that you back up, for example `/secrets/hot-identity.age` |

- Send the web port to port 8080 and keep the `Host` header.
- Put the database and the volume of the identity file in the backup of the app. Without the identity file, the hot wallets are lost.
- If the platform asks for its own sign-in before the app, let these paths through: `/pay/`, `/i/`, `/x/`, `/v1/`, `/assets/`, `/branding/`, `/favicon.svg` and `/healthz`.

The user cannot see the setup code in the log, because the operator chose it. Without `TURMITE_SETUP_CODE`, the log and `turmite setup-link` show a code.

## Next

- [Networks and nodes](/docs/nodes/)
- [Go-live checklist](/docs/go-live/)
