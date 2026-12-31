// The use case pages. Each fact is in the docs.
import type { Faq } from '../lib/site';
import type { ShotName } from '../components/Screenshot.astro';
import type { Section } from './compare';

export interface UseCase {
  path: string;
  title: string;
  h1: string;
  /** The name in lists. */
  name: string;
  description: string;
  answer: string;
  steps: { h: string; items: string[] };
  sections: Section[];
  /** The dashboard page for this case. */
  shot: ShotName;
  /** What Turmite does not do for this case. */
  limits: string[];
  links: [string, string][];
  faqs: Faq[];
}

export const useCasesHub = {
  path: '/use-cases/',
  title: 'What you can do with a self-hosted crypto gateway',
  h1: 'Use cases',
  description: 'How to use Turmite for digital products, invoices, hosting companies, several shops on one server, and payouts to sellers. With the steps and the limits.',
  answer: 'Each page shows how one kind of business takes or sends crypto payments with Turmite, which steps to do, and what it cannot do.',
};

export const useCases: UseCase[] = [
  {
    path: '/use-cases/digital-products/',
    shot: 'webhooks',
    title: 'Crypto payments for digital products and downloads',
    h1: 'Crypto payments for digital products',
    name: 'Digital products',
    description: 'Sell license keys, downloads and game items for crypto. Release the file from a signed webhook, choose fast networks, and handle partial and late payments.',
    answer: 'Release the key or the file when the webhook says that the payment is finished. With the default confirmations of Turmite, a payment needs 2 blocks on Bitcoin and 1 on TON, and you can change the number for each network.',
    steps: {
      h: 'Set it up',
      items: [
        'Create an invoice with POST /v1/invoice when the customer clicks Buy, and put your order number in order_id.',
        'Send the customer to invoice_url. The customer selects a coin and pays.',
        'Check the signature of the webhook, and look at payment_status.',
        'On finished, send the key or the download link one time. Keep the payment_id with the order, so a repeated webhook does not send a second key.',
      ],
    },
    sections: [
      {
        h: 'Do not release on the return page',
        p: [
          'The success_url is a link for the customer. Anybody can open it without a payment, and a customer who closes the browser never opens it. The signed webhook comes from your payment server and works in both cases.',
          'The status confirming means that the coins are on the chain but do not have all confirmations. For a cheap download you can decide to release at that point. For a license key that you cannot take back, wait for finished.',
        ],
      },
      {
        h: 'Confirmations and small amounts',
        p: [
          'A global admin sets the confirmations of each network in the dashboard. A lower number is faster and has more risk that a payment disappears in a reorganization of the chain.',
          'For cheap products the network fee matters more. The customer pays it on top of the price, and on Ethereum it can be higher than the product. Offer USDC on Base or a stablecoin on Solana or Polygon too.',
        ],
      },
      {
        h: 'Too little, too late',
        p: [
          'Some exchanges take their fee from the amount, so less arrives. Turmite accepts a payment that is less than 1% short. For a larger gap, the checkout shows the rest, and the customer sends it to the same address.',
          'A payment that arrives within one day after the window still counts, and the order goes from expired to finished. Your code must accept that change.',
        ],
      },
    ],
    limits: ['Turmite has no store and does not host your files. Your shop does that part.', 'It has no recurring payments. A renewal is a new invoice.'],
    links: [
      ['Accept your first payment', '/docs/first-payment/'],
      ['Integrations for shop systems', '/integrations/'],
      ['Verify webhooks', '/docs/verify-webhooks/'],
      ['Payment statuses', '/docs/statuses/'],
    ],
    faqs: [
      { q: 'How long does a customer wait for the product?', a: 'Until the payment has the confirmations of its network. The defaults are 2 on Bitcoin, 10 on Base, 12 on Ethereum, 19 on Tron, 32 on Solana and 1 on TON.' },
      { q: 'Can a customer take the money back after the download?', a: 'No. A confirmed blockchain payment has no chargeback. You can send a refund yourself with a payout or from your wallet.' },
      { q: 'Does it work with my shop system?', a: 'There are plugins for WooCommerce, PrestaShop, OpenCart, Magento, Shopware, Odoo, Drupal Commerce, Medusa and Bagisto. In WooCommerce, the plugin sets the order to the status that you choose when the payment is finished, and WooCommerce can then release the download.' },
      { q: 'Can I test the flow without real coins?', a: 'Yes. Demo mode runs on your computer with simulated chains, and a testnet install uses free test coins.' },
    ],
  },
  {
    path: '/use-cases/invoices/',
    shot: 'payments',
    title: 'Send crypto invoices and payment links',
    h1: 'Crypto invoices without a shop',
    name: 'Invoices and payment links',
    description: 'Send a client a payment link with a price in your currency. The client picks a coin, and the coins go to your own wallet. For freelancers, agencies and B2B.',
    answer: 'Make a payment link in the dashboard, send it by mail or chat, and see when it is paid. The price is in your currency, and the client selects the coin when they open the link.',
    steps: {
      h: 'Send the first invoice',
      items: [
        'Install Turmite on a server and set a wallet for each network that you accept.',
        'Open Invoices in the dashboard and select New payment link.',
        'Enter the price, your invoice number and a description, and copy the link.',
        'The page of the link changes to Paid when the coins have their confirmations, and Payments in the dashboard shows the transaction for your records.',
      ],
    },
    sections: [
      {
        h: 'The amount follows the rate until the client pays',
        p: [
          'An invoice for 400 USD has no coin amount until the client selects a coin. Turmite then converts the price at the current rate and keeps that amount for 60 minutes. You can change this window from 5 minutes to 7 days.',
          'The link itself stays open for 24 hours. For clients who pay later, set the invoice window up to 30 days in the settings of the project.',
        ],
      },
      {
        h: 'One address for each invoice',
        p: ['Each payment has its own address, so you see which client paid without a transaction ID from them. This also keeps clients from seeing your other payments at one public address.'],
      },
      {
        h: 'Your name on the page',
        p: ['The payment page has your logo, colors and support contacts, and it can run on your own domain. It works with JavaScript off, so it also opens in strict company browsers.'],
      },
    ],
    limits: ['Turmite makes the payment page. It does not make a tax invoice as PDF. The invoice generator in our tools does.', 'It sends no mail to your client. You send the link.', 'It does not convert to a bank account.'],
    links: [
      ['Crypto invoice generator', '/tools/crypto-invoice-generator/'],
      ['Checkout', '/docs/checkout/'],
      ['Create invoices with the API', '/docs/create-payments/'],
    ],
    faqs: [
      { q: 'Does my client need an account?', a: 'No. The client opens the link, selects a coin and pays from any wallet or exchange.' },
      { q: 'Can I fix the coin for the client?', a: 'Yes. Set pay_currency when you create the invoice with the API. The client then goes to the payment page directly.' },
      { q: 'Can I write the price in euros?', a: 'Yes. The price can be in a currency that the rate source knows, for example usd or eur.' },
      { q: 'What if the client pays a day late?', a: 'Turmite watches the address for one day after the payment window and still counts the payment. After that, look at the address on a block explorer and mark the payment as paid by hand.' },
    ],
  },
  {
    path: '/use-cases/hosting-companies/',
    shot: 'webhooks',
    title: 'Crypto payments for hosting and VPN companies',
    h1: 'Crypto payments for hosting companies',
    name: 'Hosting companies',
    description: 'Take Bitcoin, Monero and stablecoins for servers, domains and VPN plans on a server that you run. Renewals, API, team roles, and where the keys are.',
    answer: 'A hosting company runs servers already, and this is one more. Your billing system creates an invoice for each period, and the signed webhook turns the service on. WHMCS, Paymenter and FOSSBilling have a plugin for this. Another system uses the API.',
    steps: {
      h: 'Connect your billing',
      items: [
        'Install Turmite with the install script, Kubernetes files or a panel such as Dokploy or Coolify.',
        'Create an API key for the billing system and keep it on that server only.',
        'With WHMCS, Paymenter or FOSSBilling, install the Turmite plugin and enter the key. The plugin does the next two steps.',
        'For each invoice of your billing, call POST /v1/invoice with the invoice number as order_id.',
        'Turn the service on, or add the next period, when the webhook has the status finished.',
      ],
    },
    sections: [
      {
        h: 'Renewals',
        p: [
          'Crypto has no card on file, so each renewal is a payment that the customer starts. Send the link some days before the end of the period. The invoice window can be up to 30 days, so one link can stay open for the full notice time.',
          'Longer periods cost everybody less: one payment for a year has one network fee.',
        ],
      },
      {
        h: 'Coins that hosting customers ask for',
        p: [
          'Bitcoin and Monero payments go from the customer to your wallet, and the server has no key that can spend them. USDT and USDC keep the price stable during the payment and are on five networks each.',
          'For other coins, you can turn on a swap with your own Trocador API key.',
        ],
      },
      {
        h: 'Support staff without the keys',
        p: ['Give support staff the role read_only. They can answer "did my payment arrive" and cannot change a wallet, send a payout or mark an order as paid. The audit log records each sensitive action.'],
      },
    ],
    limits: ['Turmite has no subscriptions and cannot take a payment without the customer.', 'No Lightning.'],
    links: [
      ['WHMCS payment gateway', '/docs/whmcs/'],
      ['Paymenter extension', '/docs/paymenter/'],
      ['FOSSBilling payment gateway', '/docs/fossbilling/'],
      ['Integrations', '/integrations/'],
      ['Dokploy and other panels', '/docs/panels/'],
      ['Merchant API', '/docs/merchant-api/'],
      ['Dashboard and roles', '/docs/dashboard/'],
    ],
    faqs: [
      { q: 'Which billing systems have a plugin?', a: 'WHMCS 8.13 and 9.1, and Paymenter 1.6 and FOSSBilling 0.8.9 and their later versions. WHMCS and Paymenter activate or renew the service after the payment. In FOSSBilling, the payment goes to the balance of the client, which pays the invoice.' },
      { q: 'Can I run it on my own hardware?', a: 'Yes. The image runs on amd64 and arm64 Linux. The repository has files for Docker Compose and Kubernetes.' },
      { q: 'Which nodes do I need?', a: 'Bitcoin Core for Bitcoin and monero-wallet-rpc for Monero. For the other seven networks, the URL of an RPC provider is enough.' },
      { q: 'What happens to payments while the server is down?', a: 'Customers cannot open the checkout in that time. When the worker starts again, it finds the deposits that arrived.' },
      { q: 'Can I keep the dashboard off the internet?', a: 'Yes. The checkout and the API stay public, and the dashboard can be reachable only for your team, for example through a private network.' },
    ],
  },
  {
    path: '/use-cases/multiple-shops/',
    shot: 'team',
    title: 'One crypto payment server for several shops',
    h1: 'One server for several shops',
    name: 'Several shops',
    description: 'Run the crypto payments of several shops or clients on one install. Each shop has its own wallets, API keys, team, branding and checkout domain.',
    answer: 'Make a project for each shop. A project has its own wallets, API keys, webhooks, logo, team and checkout domain, and the customers of one shop see nothing of the others.',
    steps: {
      h: 'Add a shop',
      items: [
        'Select New project in the dashboard and enter the name of the shop.',
        'Set the wallets of this shop. The coins of one shop never go to the wallet of another.',
        'Set the logo and the colors, and give the shop its checkout domain, for example pay.shop-two.com.',
        'Create an API key for the shop and add its people to the team.',
      ],
    },
    sections: [
      {
        h: 'What is separate and what is shared',
        p: [
          'Wallets, API keys, webhook secrets, branding, payout limits, the address book and the team belong to the project. An API key works for its own project only.',
          'The server, the users, the networks and nodes, and the hot wallets are shared. An admin assigns a hot wallet to each project, so you can give each shop its own or share one.',
        ],
      },
      {
        h: 'For agencies',
        p: [
          'Set the wallet of your client in the project of your client. The payments then go to the client. On Tron, Solana and TON your server holds the key of each payment until the sweep. Give the client the role project_admin for their project and yourself the admin role for the server.',
          'You still run the server that shows the addresses, so the client must trust you with that. A client who does not want this can run the same software on their own server.',
        ],
      },
      {
        h: 'A checkout domain for each shop',
        p: ['On a checkout domain, Turmite answers only for the checkout and the API of that shop. The dashboard and the pages of other shops give a 404 there.'],
      },
    ],
    limits: ['A project cannot be deleted. You can stop its networks, keys and domain.', 'All shops use the same version and the same server, so an outage stops all of them.'],
    links: [
      ['Projects and checkout domains', '/docs/projects/'],
      ['Checkout theme', '/docs/checkout-theme/'],
      ['Dashboard and roles', '/docs/dashboard/'],
    ],
    faqs: [
      { q: 'How many shops can one install have?', a: 'There is no limit on projects or users in the software. Your server and your nodes set the limit.' },
      { q: 'Can two shops use the same wallet?', a: 'Yes. Projects with the same Bitcoin key share one address counter, so they never give out the same address.' },
      { q: 'Can customers see that two shops use one server?', a: 'The pages do not show it. The DNS records of the two domains can point to the same IP address, which anybody can look up.' },
      { q: 'Can I take a fee from the payments of my clients?', a: 'Turmite has no such function. Send your clients an invoice.' },
    ],
  },
  {
    path: '/use-cases/marketplace-payouts/',
    shot: 'payout',
    title: 'Crypto payouts to sellers and affiliates by API',
    h1: 'Crypto payouts to sellers and affiliates',
    name: 'Payouts to sellers',
    description: 'Pay sellers, affiliates and refunds in USDT, USDC or native coins from your own hot wallet. Batches of up to 100, limits, an address book and approvals.',
    answer: 'Send up to 100 payouts in one API call from a hot wallet on your server. Limits, an address book and two-factor approval keep a stolen API key from emptying it.',
    steps: {
      h: 'Send a batch',
      items: [
        'Make a hot wallet for the network, assign it to the project and send it the coins and the native coin for the fees.',
        'Add the address of each seller to the address book. API payouts can go to these addresses only.',
        'Call POST /v1/payout with 1 to 100 withdrawals, each with your own unique_external_id.',
        'Verify the batch with a two-factor code. Follow each payout by webhook until its status is sent.',
      ],
    },
    sections: [
      {
        h: 'What stops a thief',
        p: [
          'A payout by API needs the API key, the login of a project admin and a current two-factor code. It can go only to an address in the address book, and each change of the address book needs a two-factor code too.',
          'Above the limits that you set for one payout, an hour and a day, a payout waits until an admin approves it with a two-factor code and a code from an email.',
          'Keep about one week of payouts in the hot wallet. The balance of that wallet is the most that a person who controls the server can take from it.',
        ],
      },
      {
        h: 'No double payment',
        p: ['When a request times out, send it again with the same unique_external_id. Turmite returns the first payout. If it cannot tell whether a transaction landed, the payout waits in needs-review for a person, and Turmite does not send it again.'],
      },
      {
        h: 'Networks',
        p: ['Payouts work on Ethereum, Base, Polygon, BNB Smart Chain, Solana and Tron with their native coins, USDT and USDC where the network has them, and in TON. A network with a low fee matters when you pay many people small amounts.'],
      },
    ],
    limits: ['No payouts in Bitcoin or Monero, because the server has no key for them.', 'No payouts to a bank account.', 'Turmite does not split a payment between sellers. Your marketplace computes the shares and sends the payouts.'],
    links: [
      ['Payouts with the API', '/docs/payouts-api/'],
      ['Payouts in the dashboard', '/docs/payouts/'],
      ['Hot wallets', '/docs/hot-wallets/'],
    ],
    faqs: [
      { q: 'What does a payout cost?', a: 'The network fee, which the hot wallet pays. Turmite takes nothing.' },
      { q: 'Can the payouts run without a person?', a: 'The batch needs a two-factor code each time. Payouts inside your limits then go out without an approval.' },
      { q: 'Can I pay refunds this way?', a: 'Yes. Ask the customer for an address, because the coins can come from an exchange, and add it to the address book.' },
      { q: 'Can I send payouts by hand?', a: 'Yes. A payout from the dashboard can go to any valid address, with the same limits.' },
    ],
  },
];
