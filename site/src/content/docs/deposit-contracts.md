---
title: Deposit contracts
seoTitle: CREATE2 deposit contracts for EVM payments
description: How the EVM deposit contracts lock each deposit to your cold wallet, how they are tested and how to check yours.
sidebarTitle: Deposit contracts
---

On Ethereum, Base, Polygon and BNB Smart Chain, each payment has its own deposit contract. A deposit contract can only send its funds to your cold wallet. No key changes that, and Turmite has no such key.

## How they work

1. Turmite computes the address of a factory from your cold wallet with CREATE2. The same cold wallet gives the same factory on each network.
2. For each payment, it computes the address of a deposit contract of that factory. The address can receive funds before the contract exists.
3. The first [sweep](/docs/sweeps/) deploys the factory and the deposit contracts that are missing. Then it calls `flush`, which sends the funds to the cold wallet.

Anyone can deploy the factory and call `flush`. The result is always the same.

## What the tests check

The source and the tests are in [`contracts/`](https://github.com/turmitehq/turmite/tree/main/contracts).

- A deposit contract sends coins and tokens only to the cold wallet of its factory.
- The cold wallet never changes. The factory has no owner, no admin and no upgrade path.
- A token that fails, blocks an address, takes a fee or calls back does not stop the other tokens and does not move funds to another place.

| Test kind | What it does |
|---|---|
| Unit tests | Each property above, with standard tokens, tokens without a return value, block lists, fee-on-transfer and reentrant tokens |
| Fuzz tests | 2000 runs each: random salts, amounts, callers and call data |
| Invariant tests | 256 runs of 100 random calls: funding, flushes, block-list changes, reentrant tokens and raw calls. After each call, all funds are at a deposit address or at the cold wallet, and the configuration is the same |
| Fork tests | Real USDC and USDT on Ethereum, Base, Polygon and BNB Smart Chain, including a deposit address on the USDC and USDT block lists |

The contracts have no third-party audit.

## Check your factory

1. Build the contracts with [Foundry](https://getfoundry.sh). The settings are in `contracts/foundry.toml`.

   ```bash
   git clone https://github.com/turmitehq/turmite.git
   cd turmite/contracts
   forge build
   ```

2. Compare the bytecode with `contracts/out-min/DepositFactory.json`. The server uses that file.
3. Compute the factory address with the formula in the same file. It must be the address in the **EVM networks** card on the **Wallets** page.
4. Compute the deposit address of a test payment in the same way. It must be the address on the checkout.

After the factory is deployed, you can also read the cold wallet from it on a block explorer.

## Next

- [Wallets per chain](/docs/wallets/#ethereum-base-polygon-and-bnb-smart-chain): set the cold wallet.
- [What it costs to collect a crypto deposit](/research/evm-deposit-gas/): the gas for each network and batch.
- [Security model](/docs/security-model/)
