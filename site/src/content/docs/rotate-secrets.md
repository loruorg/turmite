---
title: Rotate secrets
seoTitle: Rotate API keys, webhook secrets and passwords
description: Replace an API key, a webhook secret, a password or another secret after a leak or when a person leaves.
sidebarTitle: Rotate secrets
---

Replace a secret when a person who knew it leaves, or when you think that it leaked.

| Secret | How to rotate | Effect |
|---|---|---|
| API key | Create a key on **API keys**, put it in your shop, then revoke the old key | A revoked key stops at once |
| IPN secret | **Settings → General → IPN secret → Rotate**, with a fresh two-factor code | Each delivery from then on, retries included, is signed with the new secret. Change the secret in your shop at the same time |
| Webhook endpoint secret | Add a new endpoint, switch your receiver to it, then delete the old endpoint | The old endpoint gets no more events |
| Password | **Account**, with the current password. If it is lost, `turmite user reset-password <email>` | Ends the user's other sessions |
| Two-factor | `turmite user reset2fa <email>`, then enroll again | Ends all sessions of the user. See [CLI](/docs/cli/) |
| Node URL or node API key | Add the node with the new URL, then remove the old node | Removing a node needs a fresh two-factor code |
| Trocador API key | Enter the new key on **Settings → Exchange** | The old key is no longer used |
| Hot wallet key | Make or import a new hot wallet. See [Replace a hot wallet](/docs/hot-wallets/#replace-a-hot-wallet) | The old key stays sealed in the database. It holds no balance |
| Database password | Run `ALTER ROLE turmite PASSWORD '<new>';` in the `postgres` container. Set the same value in `POSTGRES_PASSWORD` and `TURMITE_DATABASE_URL` in `.env`, then run `docker compose up -d` | The roles connect with the new password |
| `TURMITE_SECRET` | No command. See [Environment variables](/docs/environment/#turmite_secret) | Do not change it on a running install |
| Deposit seed | Never | Tron, Solana and TON deposit addresses derive from it. Unswept funds at those addresses need it |

After an API key or an IPN secret changes, make a small test payment. The shop must mark the order as paid.

## When a person leaves

1. Disable the user under **Server → Users**. The sessions of the user end at once.
2. Rotate each API key, IPN secret and endpoint secret that the user could see.
3. Read **Server → Audit log** for the last actions of the user.
4. If the user had access to the server, change the SSH keys, the database password and the hot wallets. Send the balance of the hot wallets to new ones first.

## When the server was compromised

Assume that the attacker has every secret on the server.

1. Move the balance of each hot wallet to a safe address. Use the key, if you have a copy outside Turmite, or a [payout](/docs/payouts/#send-a-payout).
2. Stop the stack: `cd /opt/turmite && sudo docker compose stop`.
3. Make a new install on a new server, with a new database and new secrets. Set new hot wallets, and check each wallet address against your own wallet.
4. In your shop, set the new API key and the new IPN secret.
5. Compare the orders since the attack with the chain. The old payment records can be false.

Deposits on Tron, Solana and TON that were not swept are at risk until they are swept. Funds on Bitcoin, Monero and in EVM deposit contracts are safe.

## Next

- [Security model](/docs/security-model/#what-each-secret-protects)
- [Report a vulnerability](/docs/report-vulnerability/)
