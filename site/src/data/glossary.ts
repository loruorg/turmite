// The terms of the glossary, by topic. Each text is plain. `links` lead to the pages with the details.
export interface Term {
  id: string;
  name: string;
  text: string;
  links?: [string, string][];
}

export interface Topic {
  name: string;
  terms: Term[];
}

export const glossary = {
  path: '/glossary/',
  h1: 'Crypto payment glossary',
  description: 'Short definitions of the terms in crypto payments: xpub, view key, confirmation, sweep, IPN, TRC-20, partial payment and more, with the values that Turmite uses.',
  answer: 'The terms that you meet when a shop takes crypto payments, in plain words. Where a term has a number, it is the default of Turmite.',
};

export const topics: Topic[] = [
  {
    name: 'Gateways and custody',
    terms: [
      { id: 'payment-gateway', name: 'Crypto payment gateway', text: 'Software that makes a payment address for each order, watches the blockchain and tells the shop when the order is paid.', links: [['Six self-hosted gateways compared', '/best-self-hosted-crypto-payment-gateway/']] },
      { id: 'self-hosted-gateway', name: 'Self-hosted gateway', text: 'A gateway on a server that the merchant runs. The merchant does the updates and backups, and no payment company holds the coins or sees the orders.', links: [['Install Turmite on a server', '/docs/install/']] },
      { id: 'hosted-gateway', name: 'Hosted gateway', text: 'A gateway that a company runs as a service. The shop needs an account there and usually pays a percentage of each payment.', links: [['Turmite vs CoinPayments', '/vs/coinpayments/'], ['Turmite vs Cryptomus', '/vs/cryptomus/']] },
      { id: 'custodial', name: 'Custodial', text: 'A company holds the private keys, and the merchant has a balance with it until a withdrawal.' },
      { id: 'non-custodial', name: 'Non-custodial', text: 'Nobody but the merchant can spend the coins. Ask for each network, because one gateway can work in different ways. With Turmite, Bitcoin and Monero arrive in your wallet directly, and on Tron, Solana and TON your own server holds a key for each payment until the sweep.', links: [['Security model', '/docs/security-model/']] },
      { id: 'cold-wallet', name: 'Cold wallet', text: 'A wallet whose private key is never on an online computer, for example a hardware wallet. It is the place for the money that a shop received.' },
      { id: 'hot-wallet', name: 'Hot wallet', text: 'A wallet whose key is on an online server, so that software can send from it. Turmite uses hot wallets for network fees and payouts only. Keep about one week of fees and payouts in it.', links: [['Hot wallets', '/docs/hot-wallets/']] },
      { id: 'swap', name: 'Swap', text: 'An exchange of one coin for another during the checkout. The customer pays with a coin that the shop does not take, and an exchange sends a coin that it does take.', links: [['Pay with any coin', '/docs/exchange/']] },
    ],
  },
  {
    name: 'Keys and addresses',
    terms: [
      { id: 'xpub', name: 'Extended public key (xpub)', text: 'A public key from which a wallet makes all receive addresses of an account. It cannot spend coins, but a person who has it can see every payment of the account.', links: [['List the addresses of an xpub', '/tools/xpub-to-address/'], ['Generate Bitcoin addresses from an xpub', 'https://blog.turmite.com/generate-bitcoin-addresses-xpub']] },
      { id: 'zpub', name: 'zpub', text: 'An extended public key with another prefix. The prefix tells a wallet to make native SegWit addresses. The key itself is the same as the xpub.', links: [['Convert a zpub to an xpub', '/tools/xpub-to-address/']] },
      { id: 'bip84', name: 'BIP84', text: 'The Bitcoin standard for accounts with native SegWit addresses. Its account path is m/84\'/0\'/0\', and its addresses start with bc1q.' },
      { id: 'gap-limit', name: 'Gap limit', text: 'The number of unused addresses in a row after which a wallet stops to look for payments. It is 20 in many wallets. Unpaid orders leave unused addresses, so a shop needs a higher limit in its wallet.', links: [['Set the gap limit', '/docs/wallets/#set-the-gap-limit']] },
      { id: 'watch-only', name: 'Watch-only wallet', text: 'A wallet with public keys only. It shows payments and makes addresses, and it cannot send.' },
      { id: 'view-key', name: 'View key', text: 'A Monero key that shows incoming payments and cannot spend them. A Monero gateway needs the primary address and the private view key.', links: [['Connect a Monero wallet', '/docs/wallets/#monero']] },
      { id: 'subaddress', name: 'Subaddress', text: 'One of many receive addresses of a Monero wallet. A gateway gives each payment its own subaddress, so it knows which order was paid.' },
      { id: 'deposit-address', name: 'Deposit address', text: 'The address that the customer pays to. With one address per payment, the shop knows which order the coins are for.' },
      { id: 'deposit-contract', name: 'Deposit contract', text: 'A small smart contract that receives a payment on Ethereum, Base, Polygon or BNB Smart Chain. In Turmite it can only pay the cold wallet of the merchant, and no key changes that.', links: [['Deposit contracts', '/docs/deposit-contracts/']] },
      { id: 'create2', name: 'CREATE2', text: 'An EVM instruction that gives a contract an address before the contract exists. Customers can pay to the address at once, and the contract goes on the chain with the first sweep.' },
    ],
  },
  {
    name: 'Networks and tokens',
    terms: [
      { id: 'stablecoin', name: 'Stablecoin', text: 'A token that follows the price of a currency. USDT and USDC follow the US dollar, so the amount of an order stays the same while the customer pays.' },
      { id: 'trc-20', name: 'TRC-20', text: 'The token standard of Tron. "USDT TRC-20" is USDT on Tron.' },
      { id: 'erc-20', name: 'ERC-20', text: 'The token standard of Ethereum. The same coin on another network is another token with its own contract.', links: [['Token contracts', '/docs/networks/#token-contracts-on-mainnet']] },
      { id: 'bep-20', name: 'BEP-20', text: 'The token standard of BNB Smart Chain. USDT and USDC have 18 decimals there and 6 on Ethereum, which breaks code that expects one number.' },
      { id: 'spl', name: 'SPL token', text: 'A token on Solana. Each wallet has a separate token account for each token.' },
      { id: 'chain-id', name: 'Chain ID', text: 'The number of an EVM network: 1 for Ethereum, 8453 for Base, 137 for Polygon and 56 for BNB Smart Chain. Turmite refuses a node with another chain ID.' },
      { id: 'rpc-node', name: 'RPC node', text: 'A server that answers questions about a blockchain and accepts transactions. A shop can use a provider for most networks. Turmite needs your own software for Bitcoin and Monero.', links: [['Choose nodes', '/docs/node-providers/']] },
      { id: 'network-fee', name: 'Network fee (gas)', text: 'What a network takes for a transaction. The customer pays it for the payment. The merchant pays it for a sweep or a payout.', links: [['Measured gas of a deposit', '/research/evm-deposit-gas/']] },
      { id: 'confirmation', name: 'Confirmation', text: 'A block that includes the payment or comes after it. More confirmations make it less likely that the payment disappears. Turmite waits for 2 on Bitcoin, 10 on Monero, 12 on Ethereum, 10 on Base, 64 on Polygon, 15 on BNB Smart Chain, 19 on Tron, 32 on Solana and 1 on TON. You can change each number.', links: [['Default confirmations', '/docs/networks/#confirmations']] },
    ],
  },
  {
    name: 'Payments',
    terms: [
      { id: 'invoice', name: 'Invoice', text: 'A request for one payment with a price in your currency. The customer selects the coin, and the gateway then sets the amount and the address. An invoice of Turmite stays open for 24 hours by default.', links: [['Make a crypto invoice', '/tools/crypto-invoice-generator/']] },
      { id: 'payment-window', name: 'Payment window', text: 'The time for which the amount in coins is valid. It is 60 minutes in Turmite, and you can set it from 5 minutes to 7 days.' },
      { id: 'partial-payment', name: 'Partial payment', text: 'The customer sent less than the amount, often because an exchange took its fee from it. Turmite accepts a payment that is less than 1% short. For a larger gap, the customer can send the rest to the same address.', links: [['When the customer sends too little', '/docs/statuses/#when-the-customer-sends-too-little']] },
      { id: 'late-payment', name: 'Late payment', text: 'Coins that arrive after the payment window. Turmite watches the address for one more day and still counts them.', links: [['Late payments', '/docs/statuses/#late-payments']] },
      { id: 'sweep', name: 'Sweep', text: 'The transfer of a deposit from its address to the wallet of the merchant. Bitcoin and Monero need none in Turmite, because the customer pays the wallet directly.', links: [['Sweeps', '/docs/sweeps/']] },
      { id: 'payout', name: 'Payout', text: 'A payment that the merchant sends, for example a refund or the share of a seller.', links: [['Payouts', '/docs/payouts/']] },
      { id: 'refund', name: 'Refund', text: 'A blockchain payment cannot be taken back, so a refund is a new payment to the customer. Ask the customer for the address, because the coins can come from an exchange.' },
    ],
  },
  {
    name: 'API and webhooks',
    terms: [
      { id: 'webhook', name: 'Webhook', text: 'An HTTP request that the gateway sends to your shop when a payment changes. The shop marks the order as paid from it.', links: [['Webhooks', '/docs/webhooks/']] },
      { id: 'ipn', name: 'IPN', text: 'Instant payment notification, an older name for a payment webhook.' },
      { id: 'hmac', name: 'HMAC signature', text: 'A code that the sender computes from the message and a shared secret. The shop computes it too. When both are the same, the message is from the gateway and nobody changed it.', links: [['Check a webhook signature', '/tools/webhook-signature/'], ['Verify webhooks', '/docs/verify-webhooks/']] },
      { id: 'idempotency-key', name: 'Idempotency key', text: 'A value that you send with a request, for example the order number. When you send the request again after a timeout, the gateway returns the first payment and makes no second one.', links: [['Create a payment', '/docs/create-payments/#create-a-payment']] },
      { id: 'payment-link', name: 'Payment URI', text: 'A link with the address and the amount that a wallet can open, such as bitcoin:ADDRESS?amount=0.001. A payment QR code holds the same text.', links: [['Make a payment QR code', '/tools/crypto-payment-qr-code/']] },
    ],
  },
];

export const termCount = topics.reduce((sum, t) => sum + t.terms.length, 0);
