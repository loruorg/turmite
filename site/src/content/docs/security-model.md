---
title: Security model
seoTitle: 'Security model: what a hacked server can lose'
description: What an attacker can and cannot do with full control of your server, on each chain, and how to keep the damage small.
sidebarTitle: Security model
---

Where the chain allows it, the keys that receive your money are not on the server. This page tells you what is at risk if an attacker controls the server, the database and every secret on it.

## What an attacker can do

| Network | Money that already arrived | The attacker can take |
|---|---|---|
| Bitcoin | Safe. It is in your wallet | Nothing |
| Monero | Safe. It is in your wallet | Nothing. The attacker can see your payments |
| Ethereum, Base, Polygon, BNB Smart Chain | Safe. A deposit contract can only pay your cold wallet | The balance of the hot wallet |
| Tron, Solana, TON | Safe after the [sweep](/docs/sweeps/) | Deposits that wait for the sweep, and the balance of the hot wallet |

On every chain, the attacker can also change records: mark an unpaid order as paid, or replace your wallet address so that new payments go to the attacker.

## How to keep the damage small

1. Run nothing else on the server.
2. Use a hardware wallet or a multisig as the cold wallet.
3. Keep about one week of fees and payouts in each [hot wallet](/docs/hot-wallets/).
4. Set low [payout limits](/docs/payouts/#set-the-limits).
5. For large amounts, prefer Bitcoin, Monero or an EVM network.
6. Turn on two-factor authentication for each user, and keep the [dashboard private](/docs/private-dashboard/).
7. Check large orders on a block explorer before you ship.
8. Compare the wallet addresses in the dashboard with your own from time to time.

The [go-live checklist](/docs/go-live/) has the full list.

## Two processes

Turmite runs as two processes. Only the one without a port can sign.

| Process | Reachable from the internet | Can decrypt keys |
|---|---|---|
| `api` | Yes, behind the reverse proxy | No |
| `worker` | No. It opens no port | Hot wallet keys and the deposit seed |

They share only the PostgreSQL database. A person who runs code in the `api` process gets no key. That person can write to the database, and the worker acts on what is there. The attacker can release payouts up to the balance of the hot wallet, and change the address to which Tron, Solana and TON deposits are swept. The [threat model](/docs/threat-model/) covers this in T1, T4, R1 and R2.

In the Docker Compose stack:

- Only the `worker` container mounts `secrets/`.
- Both containers have a read-only file system, no Linux capabilities and a user that is not root. The image has no shell.
- PostgreSQL is on an internal network and has no published port.

## What each secret protects

| Secret | Where | Protects |
|---|---|---|
| `TURMITE_SECRET` | `.env` | Encrypts two-factor secrets, IPN and webhook secrets, node URLs, Monero view keys and Trocador keys in the database. Signs payout tokens and the setup link |
| Hot-wallet identity | `secrets/hot-identity.age`, encrypted with the passphrase | Decrypts the hot wallet keys and the deposit seed |
| Hot-wallet passphrase | `secrets/hot_passphrase`, or only with you | Unlocks the identity |
| Database password | `.env` | Access to every record |

A copy of the database alone shows none of these keys. Passwords are Argon2id hashes. API keys and sessions are SHA-256 hashes. Keep the [backups](/docs/backups/) of the database apart from `.env` and `secrets/`.

You can [keep the passphrase off the disk](/docs/install/#run-without-a-stored-passphrase). Then you type it after each new worker container.

The wallet files of the Monero wallet RPC have no password. A person who can read them sees the payments of each project. Keep that host private.

## Accounts

- The first account needs the setup code: the value of `TURMITE_SETUP_CODE`, or a code from `TURMITE_SECRET` in the setup link. Keep it and the log of `api` private until the account exists.
- Actions that move money or change keys need a [fresh two-factor code](/docs/dashboard/#actions-that-need-a-fresh-code). On mainnet, Turmite refuses them until two-factor authentication is on.
- Sign-in is limited to 10 attempts per minute, and 5 wrong codes lock the check for up to 15 minutes. Each `api` process counts on its own, and a restart clears the count.
- The audit log records each sign-in and each sensitive action. It does not record a direct change in the database.

[Dashboard and roles](/docs/dashboard/) has the rules for sessions and roles.

## Web pages

Turmite sends a content security policy with each page. The checkout policy allows no scripts and nothing from other sites, and other sites cannot put the checkout in a frame. The [checkout page](/docs/checkout/#security) has the policy.

- Each dashboard form must come from the origin of the site URL, or from the local address that the browser uses. Local addresses work only when `TURMITE_SITE_URL` is not set. See [Home servers and app stores](/docs/home-servers/#security-at-a-local-address).
- Turmite loads fonts, images and logos from your server only.
- Turmite decodes each logo and stores it again as PNG. It refuses SVG.

## Outgoing requests

On mainnet, webhooks and logo downloads go only to public `https` addresses. Turmite checks the address when it connects, so a DNS name cannot lead it into your network. It does not follow redirects.

## Nodes

Turmite trusts its node to report deposits. A bad node cannot move money, but it can report a deposit that did not happen. Turmite reads one node per network at a time and does not compare nodes. See [Networks and nodes](/docs/nodes/#trust-in-a-node).

## Releases

GitHub Actions builds each image from a version tag, with an SBOM and a build attestation. To check an image:

```bash
gh attestation verify oci://index.docker.io/turmitehq/turmite:0.8.5 --owner turmitehq
```

Turmite tells admins about security advisories for the running version. See [Update checks](/docs/upgrades/#update-checks).

No third party has audited Turmite.

## Next

- [Threat model](/docs/threat-model/): each threat with its mitigation.
- [Deposit contracts](/docs/deposit-contracts/)
- [Rotate secrets](/docs/rotate-secrets/)
