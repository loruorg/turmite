# Set up with a coding agent

> The steps for a coding agent that sets up crypto payments for a shop, from the install to the first paid order, without a browser.

A coding agent with a shell on the server can do each step on this page. No command asks a question, and `--json` gives an answer that a program can read. `turmite instructions` prints this page.

To start, give your agent this task:

```text
Read https://turmite.com/docs/agents.md and set up crypto payments for my shop.
```

## What only a person does

- Keep the private keys and the seed phrases of the wallets. Never give one to an agent or to Turmite. Turmite needs only an address or a public key.
- Choose the wallet for each network, and check each address after the setup.
- Open the setup link, make the root account and turn on two-factor.
- Send the coins for the network fees to the hot wallets.
- Approve payouts. No command and no MCP tool sends money.

## Run the commands

The examples show the command only. Run it in the `api` container:

| Install | Command |
|---|---|
| `install.sh` | `cd /opt/turmite && sudo docker compose exec -T api turmite check` |
| [Demo](https://turmite.com/docs/quick-start.md) | `docker compose exec -T turmite turmite check` |
| Another container | `docker exec <container> turmite check` |

`turmite check` shows the coins that each project accepts. Below them, it lists what is still necessary, each with its command. Run it after each step.

## 1. Start a server

To test on a computer, do the first two steps of the [quick start](https://turmite.com/docs/quick-start.md). The demo has a project, wallets and nodes. Continue with [the API key](#5-get-the-api-key-and-the-ipn-secret).

For a server, point a host name at it and run the install script. Use `testnet` for test coins and `mainnet` for real payments. The mode cannot change later.

```bash
curl -fsSL https://turmite.com/install.sh | sudo sh -s -- --yes --mode testnet --site-url https://pay.example.com
```

The script prints the setup link. `turmite setup-link` prints it again. Give it to the owner of the server, and to nobody else.

## 2. Make a project

A project is one shop. The command prints its ID. The examples below use project 1.

```bash
turmite project create "My shop"
```

## 3. Add nodes and wallets

A coin works when its network has a node and the project has a wallet there. [Choose nodes](https://turmite.com/docs/node-providers.md) has public endpoints for a trial.

```bash
turmite node add base https://base-sepolia-rpc.publicnode.com
turmite wallet set 1 evm --address 0xYourWallet

turmite node add tron https://nile.trongrid.io
turmite wallet set 1 tron --address TYourWallet

turmite node add bitcoin http://user:password@bitcoind:8332
turmite wallet set 1 bitcoin --xpub vpubYourAccountKey
```

| Network name | Wallet |
|---|---|
| `ethereum`, `base`, `polygon`, `bsc` | `turmite wallet set 1 evm --address`. One address for the four networks |
| `tron`, `solana`, `ton` | `--address`. On TON also `--memo` when the address needs one |
| `bitcoin` | `--xpub`: the account public key of a native SegWit account |
| `monero` | `--address` and `--view-key`. Optional: `--restore-height` |

With `-` in place of the node URL or the view key, the command reads it from stdin. The key then does not stay in the shell history.

For Bitcoin, the command prints the first receive addresses. Ask the owner to compare them with the wallet.

## 4. Make a hot wallet for the fees

Turmite moves deposits on the EVM networks, and tokens on Tron and Solana, to the wallet of the shop. A hot wallet pays the network fee. Without one, these deposits stay at their addresses until you add it.

```bash
turmite hot-wallet create 1 evm
```

The command prints an address. Ask the owner to send a small amount of the native coin to it. See [Hot wallets](https://turmite.com/docs/hot-wallets.md).

## 5. Get the API key and the IPN secret

Each command prints only the value, so you can write it into the environment of the shop without showing it:

```bash
echo "TM_API_KEY=$(turmite project api-key 1 --label shop)" >> .env
echo "TM_IPN_SECRET=$(turmite project ipn-secret 1)" >> .env
```

Keep both on the server of the shop. Turmite shows an API key one time.

## 6. Connect the shop

1. When the customer checks out, call [`POST /v1/invoice`](https://turmite.com/docs/create-payments.md#create-an-invoice) with the price and your order number. Send the customer to `invoice_url`.
2. Turmite sends a [webhook](https://turmite.com/docs/webhooks.md) to `ipn_callback_url` at each status change. [Check its signature](https://turmite.com/docs/verify-webhooks.md) with the IPN secret before you read it.
3. Mark the order as paid only at the status `finished`. The same webhook can arrive two times.

```bash
curl -s https://pay.example.com/v1/invoice \
  -H "x-api-key: $TM_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "price_amount": 25,
    "price_currency": "usd",
    "order_id": "ORDER-1001",
    "ipn_callback_url": "https://shop.example.com/turmite/ipn",
    "success_url": "https://shop.example.com/orders/1001"
  }'
```

[`@turmite/sdk`](https://turmite.com/docs/sdk.md) has these calls and the signature check for TypeScript and JavaScript. WooCommerce has a [plugin](https://turmite.com/docs/woocommerce.md). [`/openapi.yaml`](https://turmite.com/openapi.yaml) describes each endpoint.

## 7. Test a payment

On a demo server, create a payment and pay it on its simulated chain. The payment becomes `finished`, and Turmite sends the webhooks as for a real deposit:

```bash
curl -s http://localhost:8080/v1/payment \
  -H "x-api-key: $TM_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"price_amount": 25, "price_currency": "usd", "pay_currency": "btc", "order_id": "ORDER-1002"}'

curl -s http://localhost:8080/v1/demo/deposit \
  -H "x-api-key: $TM_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"payment_id": 5524759814}'
```

`amount` pays only a part, and `confirmations` stops before the end. From the container, a shop on the same computer has the address `http://host.docker.internal:<port>`. On Linux, add `extra_hosts: ["host.docker.internal:host-gateway"]` to the service.

On a testnet server, pay an invoice with coins from a faucet. Before real payments, go through the [go-live checklist](https://turmite.com/docs/go-live.md) with the owner.

## MCP server

Each Turmite server has an MCP server at `/v1/mcp`. Its tools create invoices and payments, read them, convert prices and check addresses. It uses the API key of a project and speaks Streamable HTTP.

```bash
claude mcp add --transport http turmite https://pay.example.com/v1/mcp --header "x-api-key: $TM_API_KEY"
```

For another client:

```json
{
  "mcpServers": {
    "turmite": {
      "type": "http",
      "url": "https://pay.example.com/v1/mcp",
      "headers": { "x-api-key": "tm_..." }
    }
  }
}
```

A client that sends only a bearer token can send the key as `Authorization: Bearer tm_...`.

## Skill

The [skill in the repository](https://github.com/loruorg/turmite/blob/main/skills/turmite/SKILL.md) tells an agent when to use Turmite and sends it to this page:

```bash
npx skills add loruorg/turmite
```

## Docs for agents

- [`/llms.txt`](https://turmite.com/llms.txt) is the index of the docs. [`/llms-full.txt`](https://turmite.com/llms-full.txt) has all pages in one file.
- Each page is Markdown at its address with `.md`, for example [`/docs/webhooks.md`](https://turmite.com/docs/webhooks.md).
- An [error](https://turmite.com/docs/errors.md) of the API says what is wrong and what to do.
