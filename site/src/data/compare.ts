// The text of the comparison pages. Facts that a table shows are in facts.json, with their sources.
import type { Faq } from '../lib/site';

export interface Section {
  h: string;
  p: string[];
}

interface ComparePage {
  path: string;
  title: string;
  h1: string;
  description: string;
  answer: string;
  faqs: Faq[];
  /** Articles on the blog about the same products. */
  articles?: { title: string; url: string }[];
}

export interface VersusPage extends ComparePage {
  competitor: string;
  sections: Section[];
  choose: { us: string; them: string };
}

export interface Option {
  name: string;
  /** A product in facts.json. Turmite has none. */
  slug?: string;
  text: string[];
}

export interface AlternativesPage extends ComparePage {
  competitor: string;
  why: Section;
  options: Option[];
  /** Sections after the table. */
  sections?: Section[];
}

export const versus: VersusPage[] = [
  {
    path: '/vs/btcpay-server/',
    articles: [{ title: 'BTCPay Server vs Bitcart', url: 'https://blog.turmite.com/btcpay-server-vs-bitcart' }],
    competitor: 'btcpay-server',
    title: 'Turmite vs BTCPay Server: coins, keys and setup',
    h1: 'Turmite vs BTCPay Server',
    description:
      'BTCPay Server is the better choice for Bitcoin and Lightning. Turmite takes USDT, USDC and native coins on nine networks. Both are free, MIT-licensed and self-hosted.',
    answer:
      'Choose BTCPay Server if your customers pay in Bitcoin, on-chain or by Lightning. Its core team works on Bitcoin only, and its install includes a Bitcoin node. Choose Turmite if your customers pay in USDT, USDC, ETH, SOL, TRX or TON, or if your shop already uses the common hosted-gateway API. Both are free, have the MIT license and run on your own server.',
    sections: [
      {
        h: 'Bitcoin first, or nine networks',
        p: [
          'The BTCPay Server docs say that Bitcoin is the only focus of the project and its core developers. Other coins are opt-in integrations, and the community of each coin maintains its own. You can add Litecoin, Dogecoin, Dash and Zcash that way.',
          'Turmite has nine networks in one program: Bitcoin, Monero, Ethereum, Base, Polygon, BNB Smart Chain, Tron, Solana and TON. You turn each network and each coin on or off in the dashboard.',
        ],
      },
      {
        h: 'USDT and USDC',
        p: [
          'A plugin adds USDT to BTCPay Server on Tron, Ethereum and Polygon. You make the receiving addresses in your own wallet and give them to the plugin. The coin list in the BTCPay Server docs does not have USDC.',
          'Other plugins connect an exchange, for example SideShift or Trocador. The customer pays in another coin, your store receives bitcoin, and the exchange takes a fee.',
          'Turmite takes USDT on Ethereum, Polygon, BNB Smart Chain, Tron and Solana. It takes USDC on Ethereum, Base, Polygon, BNB Smart Chain and Solana. Each payment has its own deposit address, so a customer can pay from an exchange.',
        ],
      },
      {
        h: 'Keys on the server',
        p: [
          'For on-chain Bitcoin, both products need only your extended public key. A person who breaks into the server cannot spend that bitcoin. BTCPay Server also has an optional hot wallet, and a Lightning node has keys on the server.',
          'Turmite has no spending key for Monero and for deposits on Ethereum, Base, Polygon and BNB Smart Chain. On Tron, Solana and TON it has one key per payment until it moves the funds to your cold wallet. A person with full control of the server can take the funds that wait there, and the balance of your hot wallets.',
        ],
      },
      {
        h: 'Monero',
        p: [
          'The Monero plugin of BTCPay Server uses one Monero wallet for all stores on the server. Its README says to use it only if you do not share the server. The BTCPay Server docs advise at least 250 GB of SSD storage for a server with Monero.',
          'Turmite makes one view-only wallet for each project. It needs a Monero wallet RPC, which you run.',
        ],
      },
      {
        h: 'What you must run',
        p: [
          'BTCPay Server comes as a Docker stack with a pruned Bitcoin node. Its docs name 4 GB of RAM, 2 cores and 50 GB of SSD storage as a start for a small Bitcoin-only server.',
          'The Turmite install script sets up the program, PostgreSQL and Caddy. It does not install nodes. You add the address of a node for each network: your own node or a provider. Bitcoin needs a Bitcoin Core node with wallet support.',
        ],
      },
    ],
    choose: {
      us: 'Your customers pay in stablecoins or in the coins of several networks. Or your shop has an integration for the common hosted-gateway API, and you want to keep the code.',
      them: 'You want Bitcoin and Lightning, a point-of-sale app, or a plugin for Shopify or Wix. Or you want software with nine years of public history.',
    },
    faqs: [
      {
        q: 'Is Turmite a fork of BTCPay Server?',
        a: 'No. Turmite is a separate program in Rust. BTCPay Server is a C# program. They share no code.',
      },
      {
        q: 'Does BTCPay Server support USDT?',
        a: 'Yes, with the USDt plugin, on Tron, Ethereum and Polygon, as of December 2026. Its Liquid integration also has USDT.',
      },
      {
        q: 'Does Turmite support Lightning?',
        a: 'No. Turmite takes on-chain Bitcoin only. If you need Lightning, use BTCPay Server, Bitcart or SHKeeper.',
      },
      {
        q: 'Can I move a shop from BTCPay Server to Turmite without new code?',
        a: 'A shop with a Turmite plugin changes the plugin and its settings. A custom integration needs new code, because BTCPay Server has the Greenfield API and Turmite has the paths and fields of the common hosted-gateway API.',
      },
      {
        q: 'Can I run both?',
        a: 'Yes, on two servers. The Turmite docs advise a server that runs nothing else, because a breach of another service can reach the hot wallets.',
      },
      {
        q: 'Which project is older?',
        a: 'BTCPay Server. Its code is public since 2017, and version 2.5.1 came out on 17 December 2026. The first release of Turmite, 0.1.0, came out on 25 October 2026.',
      },
    ],
  },
  {
    path: '/vs/bitcart/',
    articles: [{ title: 'BTCPay Server vs Bitcart', url: 'https://blog.turmite.com/btcpay-server-vs-bitcart' }],
    competitor: 'bitcart',
    title: 'Turmite vs Bitcart: tokens, plugins and server size',
    h1: 'Turmite vs Bitcart',
    description:
      'Bitcart runs on 1 GB of RAM and has Lightning. Payments from an exchange in ETH, BNB, TRX and their tokens need its paid plugin. Turmite has them for free, plus Solana, TON and Base.',
    answer:
      'Choose Bitcart if you have a small server, or if you need Lightning, Litecoin, Bitcoin Cash or a rare token. Choose Turmite if your customers pay in USDT or USDC from an exchange. In Bitcart this needs a paid plugin. In Turmite each payment has its own address on every network, at no charge. Both are self-hosted and have the MIT license.',
    sections: [
      {
        h: 'Payments from an exchange',
        p: [
          'For ETH, BNB, POL, TRX and the tokens on those networks, Bitcart asks the customer for an address before the payment. The ETH payments plugin removes this step and makes payments from an exchange possible.',
          'The plugin is a subscription, monthly or yearly, and volume above USD 2,000 a month costs extra. The Bitcart docs do not state the price. The plugin reports your monthly volume, its version, and the IP address and ID of the machine to a license server.',
          'Turmite has no paid parts and no license server. Its deposit addresses on Ethereum, Base, Polygon and BNB Smart Chain are small contracts, one for each payment.',
        ],
      },
      {
        h: 'Networks and tokens',
        p: [
          'Bitcart lists ten blockchains: Bitcoin, Bitcoin Cash, Litecoin, Monero, Ethereum, BNB Smart Chain, Polygon, Tron, Ergon and Groestlcoin. You can add any ERC-20, BEP-20, TRC-20 or CashToken token by its contract address.',
          'Solana, TON and Base are not on that list. Turmite has all three. Its admin can also add a token contract to a network.',
        ],
      },
      {
        h: 'Light wallets, or your own nodes',
        p: [
          'Bitcart uses Electrum wallets, which check payments without a full copy of the chain. Its docs ask for 1 GB of RAM, or 2 GB with Ethereum, and 10 GB of disk.',
          'Turmite reads each chain from the nodes that you name. For Bitcoin this is a Bitcoin Core node, and for Monero a wallet RPC. The other networks can use an RPC provider. A Turmite server with Bitcoin thus needs more disk than a Bitcart server.',
        ],
      },
      {
        h: 'Deposit keys',
        p: [
          'In its default setup, Bitcart has only your public key or address. With the ETH payments plugin it makes a pool of deposit addresses, and their keys are in the database on your server. It also needs the key of a wallet that pays the network fees.',
          'A Turmite deposit contract can pay only your cold wallet, so on the EVM networks there is no deposit key to steal. A hot wallet pays the gas. On Tron, Solana and TON, Turmite has a key for each payment until it moves the funds.',
        ],
      },
      {
        h: 'WooCommerce',
        p: [
          'You can install the Bitcart plugin from the WordPress admin. Its docs say that it shows only with the classic checkout, which is no longer the WooCommerce default.',
          'The Turmite plugin works with the classic checkout and the block checkout. You download it as a zip file from GitHub and upload it in WordPress.',
        ],
      },
    ],
    choose: {
      us: 'You sell to people who hold stablecoins on an exchange, you need Solana, TON or Base, or your shop uses the WooCommerce block checkout.',
      them: 'You want the smallest server, Lightning, Litecoin or Bitcoin Cash, a ready store with a point-of-sale page, or a Python SDK.',
    },
    faqs: [
      {
        q: 'Is Bitcart free?',
        a: 'The core is free and has the MIT license, with no fee per payment. The ETH payments plugin is a paid subscription, as of December 2026.',
      },
      {
        q: 'Does Bitcart support Solana?',
        a: 'Solana is not in its list of blockchains, as of December 2026. Turmite takes SOL, USDC and USDT on Solana.',
      },
      {
        q: 'Does Turmite take Litecoin or Bitcoin Cash?',
        a: 'Only through a swap. With your own Trocador API key, the customer pays in a coin that Trocador lists, and an exchange sends you a coin that you accept.',
      },
      {
        q: 'Does Turmite report data to a license server?',
        a: 'No. Once a day it reads the latest release and the security advisories from GitHub, and sends only its version. You can turn this off in the dashboard.',
      },
      {
        q: 'How do the dashboards protect a sign-in?',
        a: 'Bitcart has authenticator codes, security keys and passkeys. Turmite has authenticator codes, and it asks for a new code before each sensitive action.',
      },
      {
        q: 'Can I import my Bitcart data?',
        a: 'No. Turmite has no import from other gateways. Send new orders to Turmite, and keep the old server until its open invoices are final.',
      },
    ],
  },
  {
    path: '/vs/shkeeper/',
    competitor: 'shkeeper',
    title: 'Turmite vs SHKeeper: networks, keys and install',
    h1: 'Turmite vs SHKeeper',
    description:
      'SHKeeper takes USDT and USDC on more networks and can pay out Bitcoin and Monero. Turmite keeps the Bitcoin, Monero and EVM deposit keys off the server.',
    answer:
      'Choose SHKeeper if you need Avalanche, Arbitrum, Optimism, Litecoin, Dogecoin, XRP or Lightning, or payouts in Bitcoin. Choose Turmite if the keys that can spend your Bitcoin, Monero and EVM deposits must not be on the server. SHKeeper has its wallets on the server and runs on Kubernetes. Turmite runs with Docker Compose.',
    sections: [
      {
        h: 'Where the money arrives',
        p: [
          'SHKeeper makes its wallets when you create the account, and payments arrive in them, on your server. You can encrypt the wallets with a key that you enter in SHKeeper. Automatic payouts can then move the balance to a cold wallet, on a schedule or at an amount.',
          'In Turmite, bitcoin and monero go directly to a wallet whose spending key the server never had. A deposit on Ethereum, Base, Polygon or BNB Smart Chain goes to a contract that can pay only your cold wallet. Tron, Solana and TON are closer to the SHKeeper method: the server has a key for each deposit until it moves the funds.',
        ],
      },
      {
        h: 'Coins and networks',
        p: [
          'The SHKeeper README lists 16 coins. It has USDT on eight networks and USDC on seven, and a guide in its knowledge base adds both on Solana. Avalanche, Arbitrum, Optimism, and USDT on TON are not in Turmite.',
          'Base is not in the SHKeeper list. Turmite takes ETH and USDC on Base.',
        ],
      },
      {
        h: 'Install and server size',
        p: [
          'You install k3s and Helm on a new server, then the SHKeeper chart. The site asks for 2 cores, 6 GB of RAM and 20 GB of SSD storage for Bitcoin, Litecoin, Dogecoin and Monero. All coins through the public nodes of SHKeeper need 8 cores, 8 GB and 200 GB. All coins on your own nodes need at least 16 cores, 64 GB and two 4 TB drives.',
          'The Turmite script installs Docker, PostgreSQL and Caddy on Ubuntu or Debian. Kubernetes files are in the repository, but you do not need them. Turmite has no public nodes: you add your own or a provider.',
        ],
      },
      {
        h: 'Payouts',
        p: [
          'SHKeeper pays out through its API, to one address or, for most coins, to many in one call. Bitcoin, Litecoin, Dogecoin and Monero have single payouts.',
          'Turmite pays out on the EVM networks, Solana, Tron and TON. An API payout can go only to an address in the address book of the project. You set limits in US dollars. A payout above them waits for a two-factor code and a code by email.',
        ],
      },
      {
        h: 'License and support',
        p: [
          'SHKeeper has the GPL-3.0 license: if you give a changed copy to other people, you also give them its source. The MIT license of Turmite has no such rule. VSYS Host, the company that makes SHKeeper, sells setup and one year of support for USD 2,000. Turmite has no paid support.',
        ],
      },
    ],
    choose: {
      us: 'The deposits that you received in Bitcoin, Monero and on the EVM networks must be safe after a server breach, you need Base, or your shop already uses the common hosted-gateway API.',
      them: 'You need a network or coin that Turmite does not have, payouts in Bitcoin or Monero, or a company that installs it for you.',
    },
    faqs: [
      {
        q: 'Is SHKeeper free?',
        a: 'Yes. The open-source version is free, with no fee per payment. A plan with setup and support costs USD 2,000 a year, as of December 2026.',
      },
      {
        q: 'Can Turmite pay out Bitcoin or Monero?',
        a: 'No. The server has no key that can spend them. You send refunds from your own wallet.',
      },
      {
        q: 'Does SHKeeper support Base?',
        a: 'Base is not in the coin list of its README, as of December 2026.',
      },
      {
        q: 'Do I need Kubernetes for Turmite?',
        a: 'No. The install script uses Docker Compose on one server.',
      },
      {
        q: 'Do SHKeeper and Turmite have the same API?',
        a: 'No. SHKeeper has its own API, with one endpoint for each coin. Turmite has the paths, fields and statuses of the common hosted-gateway API.',
      },
      {
        q: 'Which one has a WHMCS module?',
        a: 'Both. The Turmite module works with WHMCS 8.13 and 9.1. Turmite also has plugins for Paymenter and FOSSBilling, and another billing system can call the merchant API. Both have plugins for WooCommerce, OpenCart and PrestaShop: SHKeeper for OpenCart 3 and PrestaShop 8, Turmite for OpenCart 3 and 4 and PrestaShop 8 and 9. Turmite also has them for Magento, Shopware, Odoo and others.',
      },
    ],
  },
  {
    path: '/vs/coinpayments/',
    competitor: 'coinpayments',
    title: 'Turmite vs CoinPayments: fees, custody and fiat',
    h1: 'Turmite vs CoinPayments',
    description:
      'CoinPayments is a hosted, custodial service with a 1% fee and payouts to a bank account. Turmite is free software for your own server, with no fee and no fiat payouts.',
    answer:
      'Choose CoinPayments if you want the money in a bank account and no server to run. It charges 1% per payment, holds the funds until you withdraw them, and verifies your business first. Choose Turmite if you can run a server and want the coins in your own wallets, with no fee per payment.',
    sections: [
      {
        h: 'Fees',
        p: [
          'The fee table of CoinPayments shows 1% for each coin, as of December 2026. That is USD 100 on sales of USD 10,000. The user agreement adds two fees. An account with no transaction for 12 months loses 5.5% of its funds. The recovery of coins that you sent to a wrong network costs 8%.',
          'Turmite has no fee. You pay for the server, for the nodes if you use a provider, and for the network fees when Turmite moves deposits to your cold wallet.',
        ],
      },
      {
        h: 'Who holds the funds',
        p: [
          'CoinPayments is a custodian: customers pay to its wallets, and you withdraw. The user agreement lets it suspend an account and freeze funds without notice when it decides that the account is part of a prohibited activity.',
          'With Turmite, no company is between you and the customer. No company can help you either: if you lose the key of your cold wallet, the money is gone.',
        ],
      },
      {
        h: 'Money in a bank account',
        p: [
          'CoinPayments converts crypto and pays to a bank account by SWIFT, ACH, SEPA or Faster Payments. It can also convert a payment to a stablecoin when it arrives, so a price change does not affect you.',
          'Turmite does neither. The coin that the customer sends is the coin that you get. To get fiat money, you sell it on an exchange yourself. If you accept stablecoins only, the price risk is small.',
        ],
      },
      {
        h: 'Sign-up and verification',
        p: [
          'CoinPayments verifies the identity of a sole trader. For a company, it verifies the company and its representatives. Its site says that most businesses are live in less than a week.',
          'Turmite has no sign-up, because there is no service behind it. Your duties stay the same: you are responsible for the tax, licensing and sanctions rules of your country.',
        ],
      },
      {
        h: 'Coins',
        p: [
          'CoinPayments has more than 40 coins, with Litecoin, Dogecoin, XRP, Bitcoin Cash and Dash. Monero and TON are not in its coin table. Turmite has both, and USDT and USDC on five networks each.',
        ],
      },
    ],
    choose: {
      us: 'You want the coins in your own wallet at once, you have somebody who can run a Linux server, and you do not need fiat money from the gateway.',
      them: 'You want a bank payout, a support team, and nothing to install or update.',
    },
    faqs: [
      {
        q: 'What does CoinPayments charge?',
        a: '1% per payment for each coin in its fee table, as of December 2026. Withdrawals also have a network fee.',
      },
      {
        q: 'Is CoinPayments custodial?',
        a: 'Yes. Its site and user agreement call its wallets custodial. You hold a balance with the company until you withdraw it.',
      },
      {
        q: 'Can I move a CoinPayments shop to Turmite with a new URL and key only?',
        a: 'No. Turmite has the paths and fields of the common hosted-gateway API, and the CoinPayments API is different. A custom integration needs new code. A shop with a Turmite plugin changes the plugin.',
      },
      {
        q: 'Does CoinPayments take Monero?',
        a: 'Monero is not in its coin table, as of December 2026. Turmite takes Monero with a view-only wallet.',
      },
      {
        q: 'What happens to my shop if the Turmite project stops?',
        a: 'Your server continues to work, but it gets no more updates. The source code has the MIT license, so you or another developer can maintain it.',
      },
      {
        q: 'Can Turmite send money to my bank?',
        a: 'No. Turmite pays only to crypto addresses.',
      },
    ],
  },
  {
    path: '/vs/cryptomus/',
    competitor: 'cryptomus',
    title: 'Turmite vs Cryptomus: fees, balance and control',
    h1: 'Turmite vs Cryptomus',
    description:
      'Cryptomus is a hosted gateway with a 2% fee for new users, many coins and automatic conversion. Turmite is free software for your own server, with no fee and no conversion.',
    answer:
      'Choose Cryptomus if you want more than 100 coins, automatic conversion and no server. New users pay 2% per payment, and Cryptomus holds the balance until you withdraw it. Choose Turmite if you want each payment in your own wallet with no fee, and you can run a server.',
    sections: [
      {
        h: 'What a payment costs',
        p: [
          'Cryptomus charges new users 2% of each payment, which is USD 200 on sales of USD 10,000. Its fee page says that the rate can go down to 0.4% after you contact its team. A withdrawal has a fixed fee, for example 3 USDT on Tron and 1 USDT on Ethereum, as of December 2026.',
          'With Turmite you pay the network fees and your hosting. A sweep of USDT on Tron or Ethereum also has a network fee, so many small payments cost more to collect than a few large ones.',
        ],
      },
      {
        h: 'The balance',
        p: [
          'A Cryptomus business wallet is custodial. The terms say that assets can be with third-party custodians or in pooled accounts, and that no government guarantee covers them. They also let Cryptomus refuse or suspend a withdrawal to obey a law or to solve a technical incident.',
          'Turmite has no balance of yours. Bitcoin and Monero arrive in your wallet. Deposits on the other networks go on to your cold wallet after the payment.',
        ],
      },
      {
        h: 'The FINTRAC penalty',
        p: [
          'On 16 October 2025, the Canadian agency FINTRAC imposed a penalty of CAD 176,960,190 on Xeltox Enterprises Ltd., which operates as Cryptomus. The reason was 2,593 contraventions of the Canadian law on money laundering and terrorist financing. The company appealed to the Federal Court. FINTRAC still listed the appeal on 27 December 2026.',
        ],
      },
      {
        h: 'What Turmite does not have',
        p: [
          'Cryptomus converts each payment to the coin that you choose, at no charge. It has recurring payments, payouts to thousands of addresses in one call, and discounts or extra fees for each coin. Its plugins cover WooCommerce, Magento, OpenCart, PrestaShop, WHMCS and BillManager.',
          'Turmite has plugins for WooCommerce, Magento, OpenCart, PrestaShop, WHMCS and other systems, invoices, payment links and payouts with approvals. It has none for BillManager. It does not convert, and it has no subscriptions.',
        ],
      },
      {
        h: 'Identity checks',
        p: [
          'Cryptomus says that the KYC check is mandatory for all users. Turmite asks for nothing, because you run it. The laws for your business still apply to you.',
        ],
      },
    ],
    choose: {
      us: 'You want no company between you and the payment, and the time to run a server costs you less than a fee of up to 2%.',
      them: 'You want one account for many coins, automatic conversion to USDT, or subscriptions, and you accept a custodial balance.',
    },
    faqs: [
      {
        q: 'What is the Cryptomus merchant fee?',
        a: '2% per payment for new users, and down to 0.4% by agreement, as of December 2026. Withdrawals have a fixed fee for each coin and network.',
      },
      {
        q: 'Is Cryptomus custodial?',
        a: 'Yes. Cryptomus describes its business wallet as a custodial hot wallet.',
      },
      {
        q: 'Do both take Monero?',
        a: 'Yes. Cryptomus lists Monero among the coins for merchants. Turmite takes it with your address and private view key, so the server cannot spend it.',
      },
      {
        q: 'Can Turmite convert a payment to USDT?',
        a: 'No. If the price risk is a problem, accept USDT and USDC only. You choose the coins for each project.',
      },
      {
        q: 'Is the Cryptomus API the same as the Turmite API?',
        a: 'No. A custom integration needs new code. Turmite has the paths and fields of the common hosted-gateway API.',
      },
      {
        q: 'Can I try Turmite before I move?',
        a: 'Yes. The quick start in the docs runs it on your computer in demo mode, with simulated chains.',
      },
    ],
  },
  {
    path: '/vs/nowpayments/',
    competitor: 'nowpayments',
    title: 'Turmite vs NOWPayments: fees, coins and custody',
    h1: 'Turmite vs NOWPayments',
    description:
      'NOWPayments is a hosted gateway with more than 350 coins and a fee from 1%. Turmite is free software for your own server, with nine networks and no fee per payment.',
    answer:
      'Choose NOWPayments if you want hundreds of coins, automatic conversion and no server. Its fee starts at 1% per payment. Choose Turmite if stablecoins, Bitcoin and Monero are enough for your customers, and you want no fee and no company between you and the payment.',
    sections: [
      {
        h: 'What the fee is on a year of sales',
        p: [
          'At 1%, sales of USD 50,000 a month cost USD 6,000 a year. The blockchain fees come on top, and NOWPayments gives discounts for volume. Its pricing page has no table for them, so ask for your rate.',
          'Turmite takes nothing. You pay for a server, for RPC nodes if the free plans are not enough, and for the network fees of the sweeps on the networks other than Bitcoin and Monero.',
        ],
      },
      {
        h: 'Coins',
        p: [
          'NOWPayments lists more than 350 coins. Turmite has 19 pairs of coin and network: the native coins of nine networks, and USDT and USDC on five networks each.',
          'Look at what your customers used in the last months. If most orders come in USDT, USDC, Bitcoin and Ethereum, the long list changes little. If you sell to holders of small coins, it does. Turmite can take other coins through a swap with your own Trocador key, and the customer then pays the rate of the exchange.',
        ],
      },
      {
        h: 'Who holds the coins',
        p: [
          'With NOWPayments you set a payout wallet, or you turn on custody and keep a balance with the company. In both cases the company makes the deposit addresses.',
          'With Turmite, Bitcoin and Monero arrive in your wallet. On the EVM networks a deposit contract can pay only your cold wallet. On Tron, Solana and TON your own server holds the key of each payment until the sweep.',
        ],
      },
      {
        h: 'What you give up',
        p: [
          'NOWPayments has subscriptions, donation pages, a point of sale, a fiat on-ramp and support at all hours. Turmite has none of them. You also become the person who updates the server and checks the backups.',
        ],
      },
    ],
    choose: {
      us: 'Your customers pay in stablecoins, Bitcoin or Monero, you can run a Linux server, and a fee on each sale costs you more than that work.',
      them: 'You need many coins, conversion to one currency or subscriptions, and you have nobody who can run a server.',
    },
    faqs: [
      { q: 'What does NOWPayments cost?', a: 'Its site gives a service fee of 1% per payment to start with, and discounts for volume. The network fees come on top. We read this in December 2026.' },
      { q: 'Does Turmite have a fee?', a: 'No. It has the MIT license and no paid edition.' },
      { q: 'Do both take Monero?', a: 'Yes. Turmite uses a view-only wallet, so the server sees the payments and cannot spend them.' },
      { q: 'Which shop systems do they work with?', a: 'Both have plugins for WooCommerce, PrestaShop, Magento 2, OpenCart, Shopware and WHMCS. NOWPayments also has them for Shopify, Ecwid and Zen Cart. Turmite also has them for Odoo, Drupal Commerce, Medusa, Bagisto, Paymenter and FOSSBilling, and an SDK for TypeScript and one for PHP.' },
      { q: 'Can Turmite convert a payment to USDT?', a: 'No. The coin of the customer goes to your wallet. To avoid price changes, accept only USDT and USDC.' },
      { q: 'Do I need an account for Turmite?', a: 'No. You install it on your server, and the only account is the one that you create there.' },
    ],
  },
  {
    path: '/vs/bitpay/',
    competitor: 'bitpay',
    title: 'Turmite vs BitPay: fees, bank payouts and control',
    h1: 'Turmite vs BitPay',
    description:
      'BitPay pays crypto sales to your bank account for 1% to 2% plus USD 0.25 per payment. Turmite is free software that sends the coins to your own wallets.',
    answer:
      'Choose BitPay if you want dollars or euros in your bank account and never want to hold crypto. Choose Turmite if you want to keep the coins, pay no fee per payment and run the server yourself.',
    sections: [
      {
        h: 'The fee on a small order',
        p: [
          'Below USD 500,000 a month, BitPay takes 2% plus USD 0.25. An order of USD 10 then costs USD 0.45, which is 4.5%. An order of USD 200 costs USD 4.25, which is 2.1%. The page also says that high-risk industries pay more.',
          'Turmite has no fee. On Ethereum, a sweep of a small payment can still cost more than it is worth, so Turmite waits until several payments can go in one transaction.',
        ],
      },
      {
        h: 'Two different results',
        p: [
          'BitPay converts the payment and sends a bank deposit on the next business day, in USD, EUR, GBP, CAD, AUD, NZD or MXN. You can also take crypto, or a part of each.',
          'Turmite ends at your wallet. If your costs are in dollars, you sell the coins yourself, or you accept only USDT and USDC to keep the value.',
        ],
      },
      {
        h: 'Approval and rules',
        p: [
          'BitPay is a licensed company. You apply for a merchant account, and it does the checks on customers and payments for you.',
          'Turmite is software, so nobody approves your shop and nobody does these checks. The laws for your business still apply, and following them is your work.',
        ],
      },
    ],
    choose: {
      us: 'You want to hold the coins, or you sell many small items, and you can run a server.',
      them: 'Your accounts are in a normal currency, and you want a company that does the conversion, the compliance and the support.',
    },
    faqs: [
      { q: 'What does BitPay charge a merchant?', a: '2% plus USD 0.25 per payment below USD 500,000 a month, 1.5% plus USD 0.25 up to USD 999,999, and 1% plus USD 0.25 from USD 1,000,000. We read this in December 2026.' },
      { q: 'Can Turmite pay to my bank?', a: 'No. It pays only to crypto addresses.' },
      { q: 'Is there a self-hosted version of BitPay?', a: 'No. BitPay is a service. Turmite, BTCPay Server, Bitcart and SHKeeper are gateways that you host yourself.' },
      { q: 'Which one is better for small payments?', a: 'With BitPay, the fixed USD 0.25 is a large part of a small order. With Turmite, use a network with low fees, such as Base, Polygon or Solana.' },
      { q: 'Does Turmite have a point of sale?', a: 'No. You can make a payment link in the dashboard and show its QR code.' },
    ],
  },
  {
    path: '/vs/coingate/',
    competitor: 'coingate',
    title: 'Turmite vs CoinGate: fee, euros and stablecoins',
    h1: 'Turmite vs CoinGate',
    description:
      'CoinGate is a licensed EU gateway with a 1% fee and payouts in EUR, USD and GBP. Turmite is free, runs on your server, and takes USDT and Monero, which CoinGate does not list.',
    answer:
      'Choose CoinGate if you are in the EU and want euros in your bank account from a licensed company. Choose Turmite if you want USDT or Monero, no fee per payment and the coins in your own wallet.',
    sections: [
      {
        h: 'USDT is the largest difference',
        p: [
          'CoinGate has a license under MiCA, the EU law for crypto services. Its list of supported currencies has USDC and EURC, and no USDT and no Monero.',
          'Turmite takes USDT on Tron, Ethereum, BNB Smart Chain, Polygon and Solana, and Monero with a view-only wallet. If you do business in the EU, ask a lawyer which stablecoins you can accept.',
        ],
      },
      {
        h: 'Fees',
        p: [
          'CoinGate takes 1% per payment and has no monthly fee. A payout in crypto costs EUR 0.50 plus 0.5%. A SEPA withdrawal is free, a SWIFT withdrawal costs 0.5%, and the smallest withdrawal is EUR 50.',
          'Turmite has no fee for payments or payouts. You pay the network fees and the server.',
        ],
      },
      {
        h: 'Price risk',
        p: [
          'CoinGate can convert a payment at once, so the value in euros stays fixed. Turmite leaves the coin as it is. With USDT and USDC the value stays close to the dollar, and with Bitcoin or Monero it moves until you sell.',
        ],
      },
    ],
    choose: {
      us: 'You need USDT or Monero, or you want payments that no company holds, and you can run a server.',
      them: 'You want euros by SEPA, or a licensed partner for your auditor.',
    },
    faqs: [
      { q: 'What does CoinGate cost?', a: '1% per payment on the standard plan, with no monthly fee. Larger companies get their own rates. We read this in December 2026.' },
      { q: 'Does CoinGate take USDT?', a: 'USDT was not in its list of supported currencies in December 2026. USDC was, on seven networks.' },
      { q: 'Does Turmite have Lightning?', a: 'No. CoinGate, BTCPay Server, Bitcart and SHKeeper have it.' },
      { q: 'Does Turmite need a license?', a: 'Turmite is software that you run for your own shop. Whether your business needs a license depends on your country and what you do. Ask a lawyer.' },
      { q: 'Can I use both?', a: 'Yes. Many shop systems can show two payment methods, for example CoinGate for euros and Turmite for USDT.' },
    ],
  },
  {
    path: '/vs/payram/',
    competitor: 'payram',
    title: 'Turmite vs PayRam: license, networks and cards',
    h1: 'Turmite vs PayRam',
    description:
      'Two gateways for your own server. PayRam adds card payments and publishes no price or license. Turmite is MIT-licensed and adds Monero, Solana, TON and BNB Smart Chain.',
    answer:
      'Both run on your server and sweep EVM deposits to your cold wallet by smart contract. Choose PayRam if customers must be able to pay by card. Choose Turmite if you want open source code under the MIT license, or Monero, Solana, TON or BNB Smart Chain.',
    sections: [
      {
        h: 'License and price',
        p: [
          'Turmite has the MIT license, and the full source is on GitHub. You can read what the server does with a key, change it and keep using it if the project stops.',
          'PayRam publishes install scripts. Its public repositories state no license, and its docs say that terms are agreed case by case. Ask for both in writing before you build on it.',
        ],
      },
      {
        h: 'Networks',
        p: [
          'PayRam takes Bitcoin, and USDC and USDT on Ethereum, Base, Polygon and Tron, with each token on the networks that it has there. Coins from other chains come through a bridge.',
          'Turmite takes the same networks and adds BNB Smart Chain, Solana, TON and Monero. Neither has Lightning.',
        ],
      },
      {
        h: 'Keys',
        p: [
          'Both use smart contracts for EVM deposits, and both keep a hot wallet key on the server for fees and payouts. In Turmite, the server has no key that can spend Bitcoin or Monero, and it holds one key for each payment on Tron, Solana and TON until the sweep.',
        ],
      },
    ],
    choose: {
      us: 'You want code that you can read and keep, with a known price of zero, and the coins above.',
      them: 'Your customers want to pay by card, and you want the result as stablecoins on your own server.',
    },
    faqs: [
      { q: 'Is PayRam open source?', a: 'Its public repositories hold install scripts and state no license, as of December 2026.' },
      { q: 'What does PayRam cost?', a: 'It does not publish a price. Its docs say that terms are agreed case by case.' },
      { q: 'Can Turmite take card payments?', a: 'No. Customers pay from a crypto wallet or an exchange.' },
      { q: 'Do both work with WooCommerce?', a: 'Yes. PayRam also has a Shopify integration.' },
      { q: 'Which one needs the larger server?', a: 'PayRam asks for 4 cores and 4 GB of RAM. Turmite needs a Linux server with Docker and an RPC node for each network, which can be a provider. For Bitcoin and Monero, plan about 120 GB of disk for each node.' },
    ],
  },
  {
    path: '/vs/moneropay/',
    competitor: 'moneropay',
    title: 'Turmite vs MoneroPay: checkout or small API',
    h1: 'Turmite vs MoneroPay',
    description:
      'MoneroPay is a small HTTP API for Monero only. Turmite has a checkout page, a dashboard, shop plugins and eight more networks. Both can use a view-only wallet.',
    answer:
      'Choose MoneroPay if you write your own checkout and need Monero only. Choose Turmite if you want a payment page, a dashboard and other coins next to Monero. Both are free and run on your server.',
    sections: [
      {
        h: 'What you get and what you build',
        p: [
          'MoneroPay gives your backend an address and tells it when money arrives. You make the payment page, the QR code, the price in dollars and the handling of partial payments.',
          'Turmite has these parts. Your shop sends a price and an order number, the customer sees a page with your logo, and a signed webhook tells your shop about the payment. The page works with JavaScript off.',
        ],
      },
      {
        h: 'The wallet',
        p: [
          'Both work with monero-wallet-rpc. With MoneroPay you can use a view-only wallet, or a hot wallet when you also want to send Monero through the API.',
          'Turmite uses view-only wallets, one for each project, so the server can never send Monero. A refund comes from your own wallet.',
        ],
      },
      {
        h: 'Speed',
        p: [
          'MoneroPay can report a payment before its first confirmation. Turmite shows the customer that it saw the payment and marks it finished after 10 confirmations, which is about 20 minutes. An admin can change that number.',
        ],
      },
    ],
    choose: {
      us: 'You want a ready checkout with the price in your currency, or you also take Bitcoin or stablecoins.',
      them: 'You are a developer with your own payment page who wants one small service, or you must send Monero from the server.',
    },
    faqs: [
      { q: 'Can Turmite send Monero?', a: 'No. It has only the view key. Send refunds from your own wallet.' },
      { q: 'Which licenses do they have?', a: 'MoneroPay has GPL-3.0. Turmite has the MIT license.' },
      { q: 'Do I need my own Monero node?', a: 'Turmite needs your own monero-wallet-rpc. It can use a public node behind it, but your own monerod is better, because a public node sees the IP address of your server.' },
      { q: 'Does MoneroPay have a WooCommerce plugin?', a: 'We found none in its repositories in December 2026. Turmite has plugins for WooCommerce and other shop systems.' },
      { q: 'Which database do they use?', a: 'MoneroPay uses PostgreSQL or SQLite. Turmite uses PostgreSQL.' },
    ],
  },
];

export const alternatives: AlternativesPage[] = [
  {
    path: '/alternatives/btcpay-server/',
    articles: [{ title: 'BTCPay Server vs Bitcart', url: 'https://blog.turmite.com/btcpay-server-vs-bitcart' }],
    competitor: 'btcpay-server',
    title: 'BTCPay Server alternatives for stablecoins and Monero',
    h1: 'BTCPay Server alternatives',
    description:
      'Turmite, Bitcart, SHKeeper, PayRam and MoneroPay: which self-hosted gateway to use when BTCPay Server does not fit, with coins, keys and server needs.',
    answer:
      'BTCPay Server is the best self-hosted choice for Bitcoin and Lightning. Look at another project when your customers pay in stablecoins, when the server is small, or when you need Monero for more than one store. Turmite and SHKeeper take the most stablecoin networks, Bitcart needs the smallest server, and MoneroPay is for Monero only.',
    why: {
      h: 'When BTCPay Server does not fit',
      p: [
        'Its core developers work on Bitcoin only. USDT comes from a plugin for Tron, Ethereum and Polygon, USDC is not in the coin list, and there is no Solana or TON.',
        'The stack has a Bitcoin node, so the docs start at 4 GB of RAM and 50 GB of SSD storage. With Monero they advise 250 GB. All stores on the server share one Monero wallet.',
      ],
    },
    options: [
      {
        name: 'Turmite',
        text: [
          'Turmite takes USDT and USDC on five networks each, and Bitcoin, Monero, TON and the native coins. The server has no key that can spend Bitcoin, Monero or EVM deposits. Each project has its own Monero wallet.',
          'It has no Lightning and no point-of-sale app, and you must supply a Bitcoin Core node if you want Bitcoin. The first release came out in October 2026, so it has much less history than BTCPay Server.',
        ],
      },
      {
        name: 'Bitcart',
        slug: 'bitcart',
        text: [
          'Bitcart is the closest in style: a store, an admin panel, point of sale and Lightning, also with the MIT license. Electrum wallets replace the full node, so it runs on 1 GB of RAM.',
          'It has Monero, Litecoin, Bitcoin Cash and tokens on Ethereum, BNB Smart Chain, Polygon and Tron. For these tokens, payments from an exchange need its paid plugin.',
        ],
      },
      {
        name: 'SHKeeper',
        slug: 'shkeeper',
        text: [
          'SHKeeper has Lightning too, and USDT on nine networks. It is a good choice when you need Avalanche, Arbitrum or Optimism. It runs on k3s, and its wallets are on the server.',
        ],
      },
      {
        name: 'PayRam',
        slug: 'payram',
        text: [
          'PayRam takes stablecoins on Ethereum, Base, Polygon and Tron, and card payments through partners. It publishes install scripts, but no license for its code and no price.',
        ],
      },
      {
        name: 'MoneroPay',
        slug: 'moneropay',
        text: [
          'MoneroPay is a small HTTP API for Monero, with no checkout page and no shop plugin. Use it when you write the checkout yourself and need no other coin.',
        ],
      },
    ],
    sections: [
      {
        h: 'Before you leave BTCPay Server',
        p: [
          'Look for a plugin first. The Monero plugin and the USDt plugin add coins to the server that you already run. If one of them covers your customers, you do not need to move.',
          'If you move, run the new gateway next to the old one on its own subdomain. Pay a test order, and check that the webhook arrives and the order changes to paid. Then switch the checkout. Keep BTCPay Server on until its open invoices are paid or expired, and keep watching the old wallet, because a customer can still send money to an old address.',
          'Code that calls the Greenfield API of BTCPay Server needs changes for each of these gateways. Turmite has the paths and fields of the common hosted-gateway API.',
        ],
      },
    ],
    faqs: [
      {
        q: 'What is the best BTCPay Server alternative for USDT?',
        a: 'Turmite or SHKeeper. Turmite takes USDT on Ethereum, Polygon, BNB Smart Chain, Tron and Solana. SHKeeper adds Avalanche, Arbitrum, Optimism and TON, and has its wallets on the server.',
      },
      {
        q: 'Which alternative has Lightning?',
        a: 'Bitcart and SHKeeper. Turmite, PayRam and MoneroPay do not have it.',
      },
      {
        q: 'Which one needs the smallest server?',
        a: 'Bitcart. Its docs ask for 1 GB of RAM, or 2 GB with Ethereum, and 10 GB of disk.',
      },
      {
        q: 'Are all of these open source?',
        a: 'Turmite and Bitcart have the MIT license. SHKeeper and MoneroPay have GPL-3.0. PayRam states no license in its public repositories, as of December 2026.',
      },
      {
        q: 'Can I keep BTCPay Server for Bitcoin and add another gateway for stablecoins?',
        a: 'Yes. Many shop systems can show two payment methods. Run the two gateways on separate servers.',
      },
    ],
  },
  {
    path: '/alternatives/bitcart/',
    articles: [{ title: 'BTCPay Server vs Bitcart', url: 'https://blog.turmite.com/btcpay-server-vs-bitcart' }],
    competitor: 'bitcart',
    title: 'Bitcart alternatives: four self-hosted gateways',
    h1: 'Bitcart alternatives',
    description:
      'Turmite, BTCPay Server, SHKeeper and PayRam compared with Bitcart: payments from exchanges, Solana, TON and Base, the WooCommerce block checkout, and server size.',
    answer:
      'Turmite is the closest free alternative if you want USDT and USDC payments from exchanges without a paid plugin, or if you need Solana, TON or Base. BTCPay Server is better for Bitcoin and Lightning. SHKeeper has more stablecoin networks. PayRam is for card payments.',
    why: {
      h: 'When Bitcart does not fit',
      p: [
        'The free version asks the customer for an address before a payment in ETH, BNB, POL, TRX or their tokens. The plugin that removes this is a subscription with a charge on volume, and it checks its license on a remote server.',
        'The WooCommerce plugin shows only with the classic checkout. Solana, TON and Base are not in the list of blockchains.',
      ],
    },
    options: [
      {
        name: 'Turmite',
        text: [
          'Every payment in Turmite has its own deposit address, on every network, with no paid part. The WooCommerce plugin works with the block checkout. Solana, TON and Base are included.',
          'You give up Lightning, Litecoin, Bitcoin Cash and the light Electrum wallets. Turmite needs a node for each network that you turn on.',
        ],
      },
      {
        name: 'BTCPay Server',
        slug: 'btcpay-server',
        text: [
          'BTCPay Server runs its own Bitcoin node and has the longest list of shop plugins here. Choose it when Bitcoin is most of your sales. USDT needs a plugin and stays on Tron, Ethereum and Polygon.',
        ],
      },
      {
        name: 'SHKeeper',
        slug: 'shkeeper',
        text: [
          'SHKeeper has Litecoin, Dogecoin, XRP, Monero and Lightning next to the stablecoins. It does not have Bitcoin Cash. It needs k3s and at least 6 GB of RAM.',
        ],
      },
      {
        name: 'PayRam',
        slug: 'payram',
        text: [
          'In PayRam, a customer without crypto can pay by card, and you receive stablecoins. Deposits go to your cold wallet by smart contract. It has no Monero, and its terms are not public.',
        ],
      },
    ],
    faqs: [
      {
        q: 'Is there a free alternative to the Bitcart ETH payments plugin?',
        a: 'Turmite and SHKeeper both give each payment its own address on Ethereum, BNB Smart Chain, Polygon and Tron at no charge.',
      },
      {
        q: 'Which alternative works with the WooCommerce block checkout?',
        a: 'Turmite. Its plugin supports the classic checkout and the Cart and Checkout blocks.',
      },
      {
        q: 'Which alternative takes Bitcoin Cash?',
        a: 'None of these four has it as a direct coin, as of December 2026. If Bitcoin Cash is important to you, stay with Bitcart.',
      },
      {
        q: 'Which alternative has the most similar license?',
        a: 'BTCPay Server and Turmite have the MIT license, the same as Bitcart. SHKeeper has GPL-3.0.',
      },
      {
        q: 'How do I move from Bitcart?',
        a: 'Install the new gateway on its own server and use it for new orders. Keep Bitcart until its last open invoice is paid or expired.',
      },
    ],
  },
  {
    path: '/alternatives/shkeeper/',
    competitor: 'shkeeper',
    title: 'SHKeeper alternatives without Kubernetes',
    h1: 'SHKeeper alternatives',
    description:
      'Turmite, BTCPay Server, Bitcart and PayRam as alternatives to SHKeeper: simpler installs, wallets off the server, Base support and permissive licenses.',
    answer:
      'Turmite is the closest alternative for a shop that wants USDT, USDC, Bitcoin and Monero, but with no Kubernetes and with fewer keys on the server. Bitcart is lighter, BTCPay Server is stronger for Bitcoin, and PayRam adds card payments. None of them has as many USDT networks as SHKeeper.',
    why: {
      h: 'Reasons to look further',
      p: [
        'SHKeeper installs on k3s with Helm. A server with all coins needs 8 cores, 8 GB of RAM and 200 GB of storage, also when it uses the public nodes of SHKeeper.',
        'Payments arrive in wallets on that server, and an automatic payout moves them later. If somebody takes over the server before the payout, the balance is at risk. The license is GPL-3.0, and Base is not in the coin list.',
      ],
    },
    options: [
      {
        name: 'Turmite',
        text: [
          'One script installs Turmite with Docker Compose. Bitcoin and Monero go directly to your own wallet, and an EVM deposit can go only to your cold wallet. Base is included.',
          'You lose Avalanche, Arbitrum, Optimism, Lightning, Litecoin, Dogecoin and XRP. Turmite cannot pay out Bitcoin or Monero.',
        ],
      },
      {
        name: 'Bitcart',
        slug: 'bitcart',
        text: [
          'Bitcart asks for 1 GB of RAM and 10 GB of disk, and takes any ERC-20, BEP-20 or TRC-20 token by its contract. It watches your public keys, so the default setup has no wallet on the server. Its plugin for token payments from exchanges is not free.',
        ],
      },
      {
        name: 'BTCPay Server',
        slug: 'btcpay-server',
        text: [
          'If your customers pay mostly in Bitcoin or Lightning, BTCPay Server has the longer history and more shop plugins. Stablecoins are a small part of it.',
        ],
      },
      {
        name: 'PayRam',
        slug: 'payram',
        text: [
          'PayRam sweeps deposits to a cold wallet with a smart contract and asks for 4 cores and 4 GB of RAM. It has payouts with a second approval. Its public repositories have no license, and you must ask for the price.',
        ],
      },
    ],
    faqs: [
      {
        q: 'Which SHKeeper alternative does not need Kubernetes?',
        a: 'Turmite and BTCPay Server install with Docker Compose. Bitcart has a Docker install too.',
      },
      {
        q: 'Which alternative supports USDC on Base?',
        a: 'Turmite and PayRam take USDC on Base.',
      },
      {
        q: 'Can I keep Tron USDT if I leave SHKeeper?',
        a: 'Yes. Turmite, Bitcart, PayRam and the BTCPay Server USDt plugin all take USDT on Tron.',
      },
      {
        q: 'Which alternatives have the MIT license?',
        a: 'Turmite, Bitcart and BTCPay Server.',
      },
      {
        q: 'Is there an alternative with paid support?',
        a: 'Turmite, Bitcart and BTCPay Server are community projects. Some members of the BTCPay Server community sell support. If you need a contract with the maker, SHKeeper has one for USD 2,000 a year.',
      },
    ],
  },
  {
    path: '/alternatives/coinpayments/',
    competitor: 'coinpayments',
    title: 'CoinPayments alternatives: self-hosted and hosted',
    h1: 'CoinPayments alternatives',
    description:
      'Turmite, BTCPay Server, Bitcart and Cryptomus as alternatives to CoinPayments: which take no fee, which hold your funds, and which can pay to a bank account.',
    answer:
      'If you want to stop paying 1% per payment and hold your own coins, use a self-hosted gateway: Turmite for stablecoins and many networks, BTCPay Server for Bitcoin, or Bitcart for a small server. If you want to stay with a hosted service, Cryptomus has more coins but a higher starting fee. Of these four, only BTCPay Server can convert to fiat money, with a plugin.',
    why: {
      h: 'What you gain and lose',
      p: [
        'A self-hosted gateway has no fee per payment, no account that a company can suspend, and no balance that somebody else holds.',
        'It also has no fiat payout, no automatic conversion and no support desk. You update the server, watch the nodes and keep the keys. For a shop with a few crypto orders a month, 1% can cost less than that work.',
      ],
    },
    options: [
      {
        name: 'Turmite',
        text: [
          'Turmite is for shops that take USDT, USDC, Bitcoin, Monero and the main native coins. The install script needs a Linux server and a domain name. The dashboard has invoices, payouts with approvals, team roles and an audit log.',
          'It has nine networks and no Litecoin, Dogecoin or XRP. The merchant API is different from the CoinPayments API.',
        ],
      },
      {
        name: 'BTCPay Server',
        slug: 'btcpay-server',
        text: [
          'BTCPay Server is the simplest start if you sell mostly for Bitcoin. Hosting companies have one-click installs, from about USD 10 a month. A plugin can convert to fiat money, which Turmite and Bitcart cannot do.',
        ],
      },
      {
        name: 'Bitcart',
        slug: 'bitcart',
        text: [
          'Bitcart has Litecoin and Bitcoin Cash, as CoinPayments does. It has plugins for WooCommerce, Shopify and WHMCS, and the smallest server of the three.',
        ],
      },
      {
        name: 'Cryptomus',
        slug: 'cryptomus',
        text: [
          'Cryptomus is hosted and custodial, as CoinPayments is. New users pay 2%. It takes Monero and more than 100 coins. Its operator has an open appeal against a penalty of the Canadian agency FINTRAC, so read about that first.',
        ],
      },
    ],
    faqs: [
      {
        q: 'Which CoinPayments alternative has no fees?',
        a: 'Turmite, BTCPay Server and Bitcart have no fee per payment. You pay for the server and the network fees. The token plugin of Bitcart is a paid subscription.',
      },
      {
        q: 'Which alternative can pay to a bank account?',
        a: 'BTCPay Server has plugins for fiat conversion. Turmite, Bitcart and Cryptomus pay in crypto only.',
      },
      {
        q: 'Do I need business verification for a self-hosted gateway?',
        a: 'The software asks for none. The laws of your country for your business still apply, and an exchange will verify you when you sell coins for fiat money.',
      },
      {
        q: 'How long does a move take?',
        a: 'It depends on your shop. Plan time for the server, the nodes, the wallets, one test payment on each network and the change of the plugin or the code. Keep the CoinPayments account until you withdraw its balance.',
      },
      {
        q: 'Which alternative takes Monero?',
        a: 'Turmite, Bitcart, Cryptomus and, with a plugin, BTCPay Server.',
      },
    ],
  },
  {
    path: '/alternatives/cryptomus/',
    competitor: 'cryptomus',
    title: 'Cryptomus alternatives, self-hosted and hosted',
    h1: 'Cryptomus alternatives',
    description:
      'Turmite, SHKeeper, Bitcart, BTCPay Server and CoinPayments as alternatives to Cryptomus, with fees, custody, coins and what you must run yourself.',
    answer:
      'Turmite and SHKeeper cover the same daily coins as Cryptomus, USDT, USDC, Bitcoin and Monero, on your own server and with no fee. Bitcart does this on a smaller server. CoinPayments is the hosted option in this list, with a 1% fee and bank payouts.',
    why: {
      h: 'Reasons to change',
      p: [
        'New merchants pay 2% per payment, and each withdrawal has a fixed fee. The balance is custodial, and the terms let Cryptomus suspend a withdrawal.',
        'In October 2025 the Canadian agency FINTRAC imposed a penalty of CAD 176,960,190 on the operator, Xeltox Enterprises Ltd. The company appealed, and FINTRAC still listed the appeal in December 2026.',
      ],
    },
    options: [
      {
        name: 'Turmite',
        text: [
          'Each payment goes to an address of its own, and from there to your cold wallet. On Bitcoin, Monero and the EVM networks the server cannot spend it. The checkout shows your name and logo, on your own domain.',
          'Turmite has no conversion and no subscriptions. If you need them, stay with a hosted service.',
        ],
      },
      {
        name: 'SHKeeper',
        slug: 'shkeeper',
        text: [
          'SHKeeper has the widest coin list of the self-hosted projects here, with XRP, Dogecoin and USDT on nine networks. Its multipayout call sends to many addresses at once, as the mass payouts of Cryptomus do.',
        ],
      },
      {
        name: 'Bitcart',
        slug: 'bitcart',
        text: [
          'Bitcart takes any ERC-20, BEP-20 or TRC-20 token, so it is the best match when you sell for less common tokens. Read the terms of its ETH payments plugin first, because it charges for volume above USD 2,000 a month.',
        ],
      },
      {
        name: 'BTCPay Server',
        slug: 'btcpay-server',
        text: [
          'BTCPay Server fits a shop where Bitcoin is the main coin. Its exchange plugins let a customer pay in other coins while you receive bitcoin.',
        ],
      },
      {
        name: 'CoinPayments',
        slug: 'coinpayments',
        text: [
          'CoinPayments is a hosted service that started in 2013. It charges 1%, verifies each business and can pay to a bank account. It holds your funds, as Cryptomus does, and does not list Monero.',
        ],
      },
    ],
    faqs: [
      {
        q: 'Which Cryptomus alternative is self-hosted?',
        a: 'Turmite, SHKeeper, Bitcart and BTCPay Server. CoinPayments is a hosted service.',
      },
      {
        q: 'Which alternative costs less than 2%?',
        a: 'The four self-hosted projects have no fee per payment, but the token plugin of Bitcart is a paid subscription. CoinPayments charges 1%, as of December 2026.',
      },
      {
        q: 'Which alternative converts payments to USDT?',
        a: 'CoinPayments can convert to a stablecoin. Turmite, SHKeeper and Bitcart do not convert. With them, accept USDT directly.',
      },
      {
        q: 'Can I take Monero without a custodian?',
        a: 'Yes. Turmite and MoneroPay can use a view-only wallet, which sees payments and cannot spend them. Bitcart, SHKeeper and a BTCPay Server plugin also take Monero.',
      },
      {
        q: 'Do these alternatives have recurring payments?',
        a: 'Turmite does not. BTCPay Server has a subscriptions function in its docs. Check the docs of the others for your case.',
      },
    ],
  },
  {
    path: '/alternatives/nowpayments/',
    competitor: 'nowpayments',
    title: 'NOWPayments alternatives, self-hosted and hosted',
    h1: 'NOWPayments alternatives',
    description:
      'Turmite, BTCPay Server, SHKeeper, CoinGate and Cryptomus as alternatives to NOWPayments, with the fee, the coins, who holds the funds and what you must run.',
    answer:
      'To stop paying a percentage, host the gateway yourself: Turmite for stablecoins and Monero, BTCPay Server for Bitcoin and Lightning, SHKeeper for the most networks. To stay with a hosted service, look at CoinGate for payouts in euros and at Cryptomus for many coins.',
    why: {
      h: 'What changes when you leave',
      p: [
        'NOWPayments takes a fee from 1% per payment and has more than 350 coins. None of the self-hosted gateways here has that many, so check first which ones your customers use.',
        'A self-hosted gateway has no fee per payment and no account that a company can close. It needs a server, a person who updates it, and wallets that you keep safe.',
      ],
    },
    options: [
      {
        name: 'Turmite',
        text: [
          'Turmite takes USDT and USDC on five networks each, and Bitcoin, Monero, TON and the native coins. It is free under the MIT license. It has a hosted checkout with your logo, payouts with approvals, plugins for shop and billing systems, and an API.',
          'It does not convert coins and has no subscriptions. The first release was in October 2026, and there is no third-party audit.',
        ],
      },
      {
        name: 'BTCPay Server',
        slug: 'btcpay-server',
        text: ['BTCPay Server is the oldest of the self-hosted projects, with Lightning, a point of sale and plugins for most shop systems. It is the best choice for Bitcoin. USDT needs a plugin, and USDC is not in its coin list.'],
      },
      {
        name: 'SHKeeper',
        slug: 'shkeeper',
        text: ['SHKeeper takes stablecoins on more networks than Turmite, and Litecoin, Dogecoin and XRP. Its wallets are on the server. Its maker sells setup and support, which can replace the help of a hosted service.'],
      },
      {
        name: 'CoinGate',
        slug: 'coingate',
        text: ['CoinGate is a hosted service with a license in the EU. It costs 1% per payment and pays out in EUR, USD and GBP. Its list has fewer coins, with no USDT and no Monero.'],
      },
      {
        name: 'Cryptomus',
        slug: 'cryptomus',
        text: ['Cryptomus is a hosted service with more than 100 coins, conversion and recurring payments. New users pay 2%, and it holds the balance until you withdraw. In 2025 the Canadian agency FINTRAC imposed a large penalty on its operator, which has appealed.'],
      },
    ],
    faqs: [
      { q: 'Which NOWPayments alternative has no fee?', a: 'Turmite, BTCPay Server and SHKeeper have no fee per payment. You pay for the server and the network fees.' },
      { q: 'Which alternative is self-hosted?', a: 'Turmite, BTCPay Server, SHKeeper and Bitcart run on your own server. CoinGate and Cryptomus are services.' },
      { q: 'Which one is best for USDT on Tron?', a: 'Turmite and SHKeeper take it without a plugin. BTCPay Server takes it with its USDt plugin.' },
      { q: 'Can I keep automatic conversion?', a: 'Among these, only the hosted services convert. With a self-hosted gateway, accept USDT and USDC to keep the value stable.' },
      { q: 'How do I move without losing orders?', a: 'Run both for some days. Send new orders to the new gateway, and leave the old account open until its last invoice is paid or expired.' },
    ],
  },
  {
    path: '/alternatives/bitpay/',
    competitor: 'bitpay',
    title: 'BitPay alternatives with lower fees or no fee',
    h1: 'BitPay alternatives',
    description:
      'CoinGate, CoinPayments, BTCPay Server and Turmite as alternatives to BitPay: which pay to a bank account, which have no fee, and what each one costs on a small order.',
    answer:
      'If you need bank deposits, CoinGate and CoinPayments do them for 1%. If you want to keep the coins and pay no fee, host BTCPay Server for Bitcoin or Turmite for stablecoins and Monero.',
    why: {
      h: 'Reasons to look further',
      p: [
        'BitPay takes 2% plus USD 0.25 per payment below USD 500,000 a month. On an order of USD 10 that is USD 0.45.',
        'You also apply for a merchant account, and the company decides about it. A gateway on your own server asks nobody. The laws for your business stay the same.',
      ],
    },
    options: [
      {
        name: 'CoinGate',
        slug: 'coingate',
        text: ['CoinGate is the closest in kind: a licensed company that converts payments and pays by bank transfer in EUR, USD or GBP. It costs 1% with no fixed part, so small orders cost less.'],
      },
      {
        name: 'CoinPayments',
        slug: 'coinpayments',
        text: ['CoinPayments has more than 40 coins, also USDT, for 1% per payment, and it pays to bank accounts after approval. The wallets are custodial.'],
      },
      {
        name: 'BTCPay Server',
        slug: 'btcpay-server',
        text: ['BTCPay Server is free and runs on your server. It takes Bitcoin on-chain and by Lightning, and has a point of sale and plugins for the same large shop systems. Payouts to a bank need a plugin.'],
      },
      {
        name: 'Turmite',
        text: ['Turmite is free and runs on your server too. It takes USDT, USDC, Bitcoin, Monero and the native coins of nine networks. It pays only to crypto addresses, so with stablecoins you keep the value and sell when you want.'],
      },
    ],
    faqs: [
      { q: 'Which BitPay alternative pays to a bank account?', a: 'CoinGate pays in EUR, USD and GBP. CoinPayments pays by SWIFT, ACH, SEPA and Faster Payments. Turmite does not.' },
      { q: 'Which is the cheapest for small orders?', a: 'A self-hosted gateway has no fee per payment. Among the services here, 1% without a fixed part costs USD 0.10 on an order of USD 10, against USD 0.45 with BitPay.' },
      { q: 'Which alternatives need no approval?', a: 'BTCPay Server and Turmite, because you run them yourself.' },
      { q: 'Which one takes Monero?', a: 'Turmite takes it with a view-only wallet. BTCPay Server takes it with a plugin.' },
    ],
  },
];

export const best = {
  path: '/best-self-hosted-crypto-payment-gateway/',
  title: 'Best self-hosted crypto payment gateway in 2026',
  h1: 'Best self-hosted crypto payment gateway',
  description:
    'BTCPay Server for Bitcoin, Turmite for stablecoins with fewer keys on the server, SHKeeper for the most networks, Bitcart for a small server. Six projects compared.',
  answer:
    'For Bitcoin and Lightning, use BTCPay Server. For USDT, USDC and native coins with as few keys as possible on the server, use Turmite. For the most stablecoin networks, use SHKeeper. For a small server, use Bitcart. We make Turmite, so check our facts against the sources at the end.',
  competitors: ['btcpay-server', 'bitcart', 'shkeeper', 'payram', 'moneropay'],
  criteria: {
    h: 'How to choose',
    p: [
      'Start with the coins that your customers have now. A gateway with 50 coins is of no use if it does not have USDT on the network that they use.',
      'Then ask what a thief gets who takes over the server. With watch-only Bitcoin, the coins that you already received are safe, but the thief can change the address for new payments. With wallets on the server, the balance since the last payout is at risk too.',
      'Last, count the work: nodes, updates, backups and a plugin for your shop system. A provider can run the nodes of most networks for you. The keys stay with you.',
    ],
  },
  picks: [
    {
      name: 'BTCPay Server',
      slug: 'btcpay-server',
      best: 'Best for Bitcoin and Lightning',
      text: 'BTCPay Server has public code since 2017, about 8,000 stars on GitHub, and a published case study from Namecheap with 1.1 million transactions. It has point of sale, crowdfunding, pull payments and plugins for most shop systems. Stablecoins are its weak part: USDT needs a plugin, and USDC is not in the coin list.',
    },
    {
      name: 'Turmite',
      best: 'Best for stablecoins with fewer keys on the server',
      text: 'Turmite has nine networks, with USDT and USDC on five each. The server has no spending key for Bitcoin, Monero and EVM deposits. The checkout works with JavaScript off, and the API has the paths and fields of the common hosted-gateway API. It is the newest project here: 0.1.0 came out on 25 October 2026. It has plugins for WooCommerce, Magento, PrestaShop and other shop systems. It has no Lightning and no audit.',
    },
    {
      name: 'SHKeeper',
      slug: 'shkeeper',
      best: 'Best for many stablecoin networks',
      text: 'SHKeeper takes USDT on nine networks, and XRP, Dogecoin, Litecoin and Lightning. It can pay out Bitcoin and Monero. The cost is a larger server with k3s, and wallets that are on that server. Its maker sells setup and support.',
    },
    {
      name: 'Bitcart',
      slug: 'bitcart',
      best: 'Best for a small server',
      text: 'Bitcart runs on 1 GB of RAM because it uses Electrum wallets. It takes ten blockchains and any common token by its contract address. For ETH, BNB, POL, TRX and their tokens, the plugin that accepts payments from exchanges is a paid subscription.',
    },
    {
      name: 'PayRam',
      slug: 'payram',
      best: 'Best for card payments that arrive as crypto',
      text: 'PayRam lets a customer pay by card and gives you stablecoins, and an AI agent can install it. Its price is not public, and its public repositories state no license, so ask for both before you build on it.',
    },
    {
      name: 'MoneroPay',
      slug: 'moneropay',
      best: 'Best for Monero only',
      text: 'MoneroPay is one small service with an HTTP API. It has no checkout page and no shop plugin, so you write that part. It can use a view-only wallet, or a hot wallet to send Monero.',
    },
  ] satisfies { name: string; slug?: string; best: string; text: string }[],
  faqs: [
    {
      q: 'What is a self-hosted crypto payment gateway?',
      a: 'It is software on your own server that makes a payment address for each order, watches the blockchain, and tells your shop when the payment is complete. No payment company holds the funds.',
    },
    {
      q: 'Is a self-hosted gateway free?',
      a: 'BTCPay Server, Turmite, SHKeeper and MoneroPay have no fee per payment. Bitcart has a paid plugin, and PayRam does not publish its price. You always pay for the server and the network fees.',
    },
    {
      q: 'Which crypto payment gateway is best?',
      a: 'It depends on who does the work. With a person who can run a server, a self-hosted gateway has no fee and nobody else holds your coins. Without one, or when you need bank payouts, a hosted service such as BitPay or CoinGate fits better, for a fee on each payment.',
    },
    {
      q: 'Can I build my own crypto payment gateway?',
      a: 'Yes, but the address is the small part. You also count confirmations, handle partial, late and repeated payments, sign webhooks, move the coins to a safe wallet and recover after a node failure. The projects here have open source code for this that you can run or change.',
    },
    {
      q: 'Which self-hosted gateway is best for USDT on Tron?',
      a: 'Turmite, SHKeeper, PayRam and BTCPay Server with its USDt plugin all take it. Use a dedicated Tron node or provider: public nodes have rate limits and can delay payments.',
    },
    {
      q: 'Which one is best for WooCommerce?',
      a: 'BTCPay Server, Turmite, SHKeeper, Bitcart and PayRam have a WooCommerce plugin. The Bitcart plugin needs the classic checkout. The Turmite plugin works with the classic checkout and the block checkout.',
    },
    {
      q: 'Can a self-hosted gateway pay to my bank account?',
      a: 'BTCPay Server has plugins for this. The others pay in crypto only, and you sell the coins yourself.',
    },
    {
      q: 'Do I need my own nodes?',
      a: 'BTCPay Server installs a Bitcoin node. Bitcart uses light wallets. Turmite, SHKeeper and PayRam can use an RPC provider for most networks. Turmite needs a Bitcoin Core node for Bitcoin and a wallet RPC for Monero.',
    },
    {
      q: 'Who is responsible for the law and taxes?',
      a: 'You are. The software makers do not see your payments and give no legal advice. Ask a lawyer in your country before you take crypto payments for a business.',
    },
  ] satisfies Faq[],
};
