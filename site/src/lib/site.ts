// Typed access to src/data/facts.json. Pages, tables, llms.txt, the sitemap and the schema read it from here.
import facts from '../data/facts.json';

export const product = facts.product;
export const SITE = product.url;
export const BLOG = 'https://blog.turmite.com/';

export type Competitor = (typeof facts.competitors)[number];

export interface Faq {
  q: string;
  a: string;
}

export function competitor(slug: string): Competitor {
  const found = facts.competitors.find((c) => c.slug === slug);
  if (!found) throw new Error(`No competitor "${slug}" in facts.json`);
  return found;
}

export interface PageDates {
  published: string;
  updated: string;
}

/** The dates of a page from facts.json. A comparison page also changes when a fact that it shows is checked again. */
export function pageDates(path: string, competitors: string[] = []): PageDates {
  const dates = (facts.pages as Record<string, PageDates>)[path];
  if (!dates) throw new Error(`No dates for "${path}" in facts.json`);
  const updated = [dates.updated, ...competitors.map((slug) => competitor(slug).checked)].sort().at(-1) as string;
  return { published: dates.published, updated };
}

export function absolute(path: string): string {
  return `${SITE}${path}`;
}

const MONTHS = 'January February March April May June July August September October November December'.split(' ');

/** "2026-12-27" as "27 December 2026". */
export function longDate(date: string): string {
  const [y, m, d] = date.split('-').map(Number);
  return `${d} ${MONTHS[m - 1]} ${y}`;
}

export function monthYear(date: string): string {
  const [y, m] = date.split('-').map(Number);
  return `${MONTHS[m - 1]} ${y}`;
}

const networksWith = (key: 'usdc' | 'usdt') =>
  product.networks.filter((n) => n[key]).map((n) => n.name);

function list(names: string[]): string {
  return names.length < 2 ? names.join('') : `${names.slice(0, -1).join(', ')} and ${names.at(-1)}`;
}

export const usdtNetworks = list(networksWith('usdt'));
export const usdcNetworks = list(networksWith('usdc'));

/** The same words on the home page, pricing, docs home, quick start and in the README. check-docs.mjs compares the README. */
export const keyFacts: { label: string; text: string }[] = [
  {
    label: 'What it is',
    text: `A self-hosted crypto payment gateway for shops and developers. It takes ${list(product.networks.map((n) => n.name))}, with USDT and USDC.`,
  },
  {
    label: 'Price',
    text: `Free, with the ${product.license} license. No fee per payment, no account and no paid edition. You pay for your server and the network fees.`,
  },
  {
    label: 'How to start',
    text: 'Try demo mode on your computer with Docker. Then install Turmite on a Linux server with one command.',
  },
  {
    label: 'Main difference',
    text: 'Customers pay to addresses that your keys control. No other company holds the money or sees your orders.',
  },
];

/** The Turmite side of each comparison table. */
export const us = {
  hosting: 'Self-hosted',
  price: 'Free. No fee per payment',
  license: product.license,
  bitcoin: 'Yes, on-chain',
  lightning: 'No',
  monero: 'Yes. One view-only wallet per project',
  usdt: `On ${usdtNetworks}`,
  usdc: `On ${usdcNetworks}`,
  otherCoins: 'ETH, POL, BNB, TRX, SOL and TON. Other coins through a Trocador swap',
  keys: 'No spending key for Bitcoin, Monero and the EVM deposits. One key per payment on Tron, Solana and TON until the sweep. Hot wallets for gas and payouts',
  payouts: 'On the EVM networks, Solana, Tron and TON, with limits and two-factor approval',
  fiat: 'No',
  account: 'None. An account on your own server',
  shops: 'WooCommerce (classic and block checkout), PrestaShop, OpenCart, Magento, Shopware, Odoo, Drupal Commerce, Medusa, Bagisto, HikaShop, VirtueMart, WHMCS, Paymenter, FOSSBilling and Moodle',
  server: 'A Linux server with Docker, and an RPC node for each network',
  since: '2026',
  release: product.version,
};

const ROWS: [keyof typeof us, string][] = [
  ['hosting', 'Where it runs'],
  ['price', 'Price'],
  ['license', 'License'],
  ['account', 'Account'],
  ['bitcoin', 'Bitcoin'],
  ['lightning', 'Lightning'],
  ['monero', 'Monero'],
  ['usdt', 'USDT'],
  ['usdc', 'USDC'],
  ['otherCoins', 'Other coins'],
  ['keys', 'Keys'],
  ['payouts', 'Payouts'],
  ['fiat', 'Fiat money'],
  ['shops', 'Shop plugins'],
  ['server', 'What you run'],
  ['since', 'Public code since'],
  ['release', 'Latest release'],
];

/** Rows of a two-product table: label, Turmite, the other product. */
export function rows(c: Competitor): [string, string, string][] {
  return ROWS.filter(([key]) => c[key] !== 'Not applicable').map(([key, label]) => [label, us[key], c[key]]);
}
