// Questions on the home page. The page text and its FAQPage data both use this list.
export interface Question {
  q: string;
  /** HTML with links only. */
  a: string;
}

export const questions: Question[] = [
  {
    q: 'What is Turmite?',
    a: 'Free, open source software that takes crypto payments for your shop. You run it on your own server. Your shop creates an invoice, the customer pays, and your shop gets a signed webhook. <a href="/about/">About Turmite</a>',
  },
  {
    q: 'Who is it for?',
    a: 'Shops and developers that want crypto payments without a payment company in between, and that can run a Linux server. One server can run the payments of many shops.',
  },
  {
    q: 'How is it different from a hosted gateway?',
    a: 'A hosted gateway runs the service and takes a fee. With Turmite, you run the server, customers pay to addresses that your keys control, and there is no fee per payment. The updates, the backups and the nodes are then your work. <a href="/best-self-hosted-crypto-payment-gateway/">Compare gateways</a>',
  },
  {
    q: 'What does Turmite cost?',
    a: 'Nothing. The code has the MIT license, and there is no paid edition, no fee per payment and no account. You pay for your server and the network fees of each chain. <a href="/pricing/">Pricing</a>',
  },
  {
    q: 'Who holds the coins?',
    a: 'You do. Bitcoin and Monero go directly to your wallet. On Ethereum, Base, Polygon and BNB Smart Chain, a deposit contract can only pay your wallet. On Tron, Solana and TON, your server holds the key of each deposit address until the coins move to your wallet. <a href="/docs/security-model/">Security model</a>',
  },
  {
    q: 'How do I connect my shop?',
    a: 'WooCommerce, PrestaShop, OpenCart, Magento, Shopware, Odoo, Drupal Commerce, Medusa, Bagisto, WHMCS, Paymenter and FOSSBilling have a plugin. Another shop calls the merchant API or uses the SDK for TypeScript or PHP: one request creates an invoice, and a webhook tells you when it is paid. <a href="/integrations/">Integrations</a>',
  },
  {
    q: 'Can a coding agent set it up?',
    a: 'Yes. Each step has a command that asks no question, and each docs page has a Markdown copy. You choose the wallets, make the root account and fund the network fees. <a href="/docs/agents/">Set up with a coding agent</a>',
  },
  {
    q: 'Do I need to run my own nodes?',
    a: 'For Bitcoin you need Bitcoin Core, and for Monero you need monero-wallet-rpc. For the other seven networks, the URL of an RPC provider is enough. You can add more than one node per network. <a href="/docs/nodes/">Networks and nodes</a>',
  },
  {
    q: 'Can customers pay with other coins?',
    a: 'Yes, if you add your own Trocador API key. The customer pays with a coin that Trocador lists, and the exchange sends a coin that you accept to the payment address. <a href="/docs/exchange/">Pay with another coin</a>',
  },
  {
    q: 'What happens when a customer sends too little or pays late?',
    a: 'Turmite accepts a payment that is less than 1% short. For a larger gap, the status is <code>partially_paid</code> and the customer can send the rest. It also watches for coins that arrive after the payment expired. <a href="/docs/statuses/">Payment statuses</a>',
  },
  {
    q: 'Can I try it without real coins?',
    a: 'Yes. Demo mode runs on your computer with simulated chains. A testnet install uses the public test networks. <a href="/docs/quick-start/">Quick start</a>',
  },
  {
    q: 'Which server do I need?',
    a: 'A Linux server, amd64 or arm64, with ports 80 and 443 open and a host name. The install script supports Ubuntu and Debian. The repository also has files for Docker Compose and Kubernetes. <a href="/docs/install/">Install on a server</a>',
  },
];
