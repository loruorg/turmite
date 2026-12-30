---
title: Sweeps
seoTitle: How crypto deposits sweep to your cold wallet
description: How deposits on EVM, Tron, Solana and TON move to your wallet, who pays the fee and what to do when they wait.
sidebarTitle: Sweeps
---

A sweep moves a deposit from its address to your wallet. Bitcoin and Monero need none, because the customer pays your wallet directly.

A payment is `finished` before its sweep. The sweep does not change the payment status, and your shop does not wait for it. The payment page in the dashboard lists each sweep under **Sweeps to your wallet**, and `payout_hash` in the API has its transaction.

## Who pays the fee

| Asset | Fee comes from |
|---|---|
| ETH, POL, BNB and all EVM tokens | The EVM hot wallet |
| TRX | The deposit |
| USDT on Tron | The Tron hot wallet. It sends the TRX for the transfer to the deposit address first |
| SOL | The deposit |
| USDC and USDT on Solana | The Solana hot wallet. It also pays for your token account if that does not exist |
| TON | The deposit |

Amounts below 1 USDT on Tron and below 0.01 TON stay at the deposit address, because the fee is too high for them.

## EVM: in batches

The worker collects deposits of a project on one network and sends them in one transaction. A batch goes out when one of these is true:

- The gas is at most 2 % of its value.
- It is worth 1000 USD or more.
- It has 150 payments.
- Its oldest payment waited 6 hours.

A batch never goes out while the gas is more than 20 % of its value. Then a small deposit can wait for a long time. This is normal on Ethereum with high gas prices.

Turmite pays at most 1000 gwei, and 10000 gwei on Polygon. A transaction that is in no block after 3 minutes goes out again with a higher fee.

Each deposit contract can only pay the cold wallet of its factory. While the deposits wait, nobody can take them, the server included.

[What it costs to collect a crypto deposit](/research/evm-deposit-gas/) has the gas that we measured on each network.

## Tron, Solana and TON: one by one

The worker sweeps each deposit after it has its confirmations. A sweep that fails goes out again: at once for the first 3 failures, then once per hour. Before that, the worker checks on the chain that the first transaction cannot land any more, so it never sends the same funds two times.

Until the sweep, the server holds the key of the deposit address. Keep these sweeps running.

## When funds wait

The project overview shows **Funds wait at** a deposit address when a sweep is not final after 30 minutes, or when confirmed funds are not swept after 60 minutes. Open the payment and read the reason. Then:

1. Check the balance under **Server → Hot wallets**. This is the most common cause on EVM, for USDT on Tron and for tokens on Solana.
2. Check that the project has a hot wallet of that family.
3. Check the node under **Server → Networks**.
4. Read the worker log:

   ```bash
   cd /opt/turmite
   sudo docker compose logs --since 1h worker | grep -i sweep
   ```

After you correct the cause, the worker sends the funds without a restart. The payment then shows the transaction.

## Next

- [Hot wallets](/docs/hot-wallets/)
- [Deposit contracts](/docs/deposit-contracts/): check them yourself.
