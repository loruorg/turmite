---
title: Troubleshooting
seoTitle: Fix crypto payment, sweep and webhook problems
description: Find the cause of a problem with the install, sign-in, payments, sweeps, payouts or webhooks, and fix it.
sidebarTitle: Troubleshooting
---

Run each command as root in `/opt/turmite`. Start with the state of the services and the last errors:

```bash
cd /opt/turmite
sudo docker compose ps
sudo docker compose logs --tail 50 api
sudo docker compose logs --since 1h worker | grep -E '"level":"(WARN|ERROR)"'
```

An error names the network, the payment or the delivery that failed.

## Install

### The install script stops

| Message | Fix |
|---|---|
| "/opt/turmite/.env exists. Use --upgrade, or remove /opt/turmite to start again." | Upgrade with `--upgrade`, or remove the directory |
| "pass --site-url https://pay.example.com" | Give `--site-url`. Without a terminal, or with `--yes`, the script cannot ask |
| "set TURMITE_HOT_PASSPHRASE, run in a terminal, or pass --yes" | Run the script in a terminal, or pass `--yes` for a random stored passphrase |
| "this script supports Ubuntu and Debian; install Docker Engine and the Compose plugin yourself" | Install Docker, then run the script again |
| "the API did not become healthy; see the logs above" | Read the log lines above the message. See [The api exits at start](#the-api-exits-at-start) |

### No certificate

- `dig +short pay.example.com` must show the address of this server.
- Ports 80 and 443 must be open to the internet. Check the firewall of the provider too.
- Read the reason: `sudo docker compose logs caddy`.
- Behind Cloudflare, see [Certificates behind Cloudflare](/docs/reverse-proxy/#certificates-behind-cloudflare).

### Containers cannot resolve names

This happens with Tailscale or a local DNS stub on the server. Add other resolvers to `/etc/docker/daemon.json`. Keep the keys that are in the file:

```json
{ "dns": ["1.1.1.1", "9.9.9.9"] }
```

Then run `sudo systemctl restart docker`.

### The api exits at start

The last line of its log starts with `error:`.

| Message | Fix |
|---|---|
| "set TURMITE_SECRET (64 hex characters; ...)" | Set `TURMITE_SECRET`. `turmite init` writes one |
| "TURMITE_SECRET must be hex" or "must be 64 hex characters (32 bytes)" | Use 64 hex characters, for example from `openssl rand -hex 32` |
| "TURMITE_MODE must be mainnet or testnet" | Fix the value of `TURMITE_MODE` |
| "this database was set up for testnet; TURMITE_MODE is mainnet" | Set `TURMITE_MODE` back to the mode of the database, or use a new database for the other mode |
| "TURMITE_SITE_URL must be an http(s) URL" or "must not have a query or fragment" | Use a full `http://` or `https://` URL, without a query or a fragment |
| "mainnet needs an https:// TURMITE_SITE_URL" | Use an `https://` site URL on mainnet |
| "TURMITE_TRUSTED_PROXIES: bad range" | Use CIDR ranges or IP addresses, separated by spaces |
| "TURMITE_SMTP_URL: ..." or "TURMITE_SMTP_FROM: ..." | Fix the SMTP value. Percent-encode special characters in the URL |
| "database error: ..." | Check `TURMITE_DATABASE_URL` and that `postgres` runs |
| "internal error: migration failed: ..." | Restore the last dump before you try again, then report the error |

### The worker exits at start

While the worker is down, Turmite does not confirm, sweep or notify payments. The checkout still works.

| Message | Fix |
|---|---|
| "set TURMITE_HOT_PASSPHRASE or TURMITE_HOT_PASSPHRASE_FILE ..." | Give the passphrase. See [Run without a stored passphrase](/docs/install/#run-without-a-stored-passphrase) |
| "wrong hot-wallet passphrase" | Give the passphrase from the install |
| "... is missing, and the database has keys that only this identity can read" | Restore `hot-identity.age` from your backup. Turmite does not make a new one, because the old keys would be lost |
| "... is not the identity of this database" | Restore `secrets/` and the database from the same install |
| "the hot-wallet identity cannot read the deposit seed (wrong identity file?)" | The same |
| "read /secrets/hot-identity.age: Permission denied" | Run `sudo chown -R 65532:65532 /opt/turmite/secrets` |

## Sign-in

### No account yet

Print the setup link and open it. It works until the first account exists.

```bash
sudo docker compose exec api turmite setup-link
```

### Lost password or authenticator

```bash
sudo docker compose exec api turmite user reset-password user@example.com
sudo docker compose exec api turmite user reset2fa user@example.com
```

The first command prints a new password. The second turns two-factor authentication off, and the user sets it up again. See [Dashboard and roles](/docs/dashboard/#lost-authenticator).

### "Too many attempts. Wait a minute."

Wait one minute. If every user sees this message, Turmite sees one IP address for all visitors. See [Client IP addresses](/docs/reverse-proxy/#client-ip-addresses).

### Two-factor codes are refused

- Each code works one time. Wait for the next one.
- The clock of the server must be right. `timedatectl` must show `System clock synchronized: yes`. If not, run `sudo timedatectl set-ntp true`.
- After 5 wrong codes, wait 15 minutes.

### "Cross-site request refused."

The form did not come from the public address of the server.

- Open the dashboard at the address that the message shows.
- Check the scheme, the host and the path of `TURMITE_SITE_URL`.
- Your proxy must not remove or change the `Origin` header. For a private entrance, see [Private dashboard](/docs/private-dashboard/).

### The session ends at once

Open the dashboard over `https://`. The browser does not send the session cookie over `http://` when the site URL is `https://`.

## Payments

### A coin is not on the checkout

The checkout offers a coin when all of these are true:

- **Server → Networks** shows **Connected** for its network.
- The coin is on under **Assets** in that card.
- The project has a wallet for the network, and it is on.

### A deposit does not show

1. Compare the network and the token contract of the customer's transaction with the payment.
2. Look at **Server → Networks**. With **Not connected** or **No new block**, correct or add a [node](/docs/nodes/#when-a-network-falls-behind). Turmite then finds the deposit.
3. Search the worker log for the number of the payment.
4. Look at the time. Turmite does not see a deposit that arrives more than one day after the payment window. See [Late payments](/docs/statuses/#late-payments).

### A payment stays in confirming

It waits for the [confirmations](/docs/networks/#confirmations) of the network. A Bitcoin block can take more than one hour. The checkout shows the count, for example `1 of 2`.

### The amount is too low, too high or late

See [Payment and payout statuses](/docs/statuses/#when-the-customer-sends-too-little).

### "Exchange rates are not available. Try again in a minute."

The server must reach `api.coingecko.com` and `api.coinbase.com`. The message also shows when the two prices differ by more than 10 %, or for a currency that they do not know. See [Rates](/docs/merchant-api/#rates).

## Wallets

### The first Bitcoin addresses do not match

The key is not from a native SegWit (BIP84) account. Export the account key of such an account. See [Bitcoin](/docs/wallets/#bitcoin).

### Monero payments do not show

- The restore height is above the block of the payment. Save the wallet again with a lower one.
- The `monero-wallet-rpc` still scans, or its daemon is not in sync. Read its log.

### A factory deployment fails

The EVM hot wallet of the project pays the gas. Send it some native coin on that network and click **Deploy now** again.

## Sweeps

### Funds stay at a deposit address

See [When funds wait](/docs/sweeps/#when-funds-wait). On EVM networks, a small deposit also waits while the gas is more than 20 % of its value.

## Payouts

| Problem | Fix |
|---|---|
| The payout stays in **Pending** | Open it and read its message. Check that the worker runs, that a node answers and that the hot wallet has funds |
| "This project has no ... hot wallet" | [Assign one](/docs/hot-wallets/#set-up-a-hot-wallet) |
| No email with the approval code | Check `TURMITE_SMTP_URL` and `TURMITE_SMTP_FROM`. The `api` log has the SMTP error. Percent-encode special characters in the password |
| The payout is in **Needs review** | [Check the chain](/docs/payouts/#needs-review) before you do anything else |

## Webhooks

Open **Webhooks** and look at **Result** under **Deliveries**.

| Result | Fix |
|---|---|
| HTTP 401 or 403 | The signature check of your shop failed. See [Test your check](/docs/verify-webhooks/#test-your-check). Or a firewall blocks the request |
| HTTP 301, 302 or 308 | Use the final URL. Turmite does not follow redirects |
| HTTP 500 | Read the log of your shop |
| Could not connect | The host name, the port or the certificate of your shop is wrong. On mainnet, the address must be public |
| The shop did not answer in time | Answer in 30 seconds. Do slow work after the answer |

Then click **Retry**.

## Pay with another coin

### The checkout does not show it

- It works on mainnet installs only.
- The project needs a Trocador API key, and the option must be on. See [Pay with any coin](/docs/exchange/#turn-it-on).
- The payment must still be open.
- **Hidden in these countries** hides it from visitors in the listed countries, and from everyone when the server does not get the visitor's country. See [Hide it in some countries](/docs/exchange/#hide-it-in-some-countries).

### Errors on the swap page

| Message | Cause | What to do |
|---|---|---|
| The amount to send, ..., is less than the exchange minimum | The amount is below the minimum for that coin | The customer chooses another coin or pays directly |
| The amount to send, ..., is more than the exchange maximum | The amount is above the maximum for that coin | Same as above |
| The exchange has no quote for this coin | No exchange with the KYC rating that you allow offers this pair now | Allow a lower KYC rating, or the customer chooses another coin |
| The exchange cannot do this swap now | Trocador refused the trade or did not answer | Try again later. The customer can pay directly |
| The exchange returned no deposit address | Trocador answered without an address | Try again |
| The exchange cannot send this payment's coin | Trocador does not list the payment's coin and network | The customer pays directly. Or accept a coin that Trocador lists |

### The swap is complete, but the payment is not paid

Turmite counts only what arrives at the deposit address. Open the payment and read its deposits. When the exchange sent less than the amount due, the payment is `partially_paid`. When it refunded the customer, the coins went to the refund address. Without one, the customer contacts the exchange with the swap ID from the swap page.

## Ask for help

Open an issue on [GitHub](https://github.com/turmitehq/turmite/issues) with the version (`sudo docker compose exec api turmite version`), the mode, the network and the log lines. Remove addresses and order numbers. Report a security problem [in private](/docs/report-vulnerability/).
