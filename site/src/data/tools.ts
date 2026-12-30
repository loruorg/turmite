// The free tools. Each one runs in the browser and works with any wallet or gateway.
import type { Faq } from '../lib/site';

export interface Tool {
  path: string;
  /** The <title>. */
  title: string;
  h1: string;
  description: string;
  /** The short answer under the heading. */
  answer: string;
  faqs: Faq[];
}

export const toolsHub = {
  path: '/tools/',
  title: 'Free tools for crypto payments',
  h1: 'Free tools for crypto payments',
  description: 'Check a Bitcoin account key, make a payment QR code or a crypto invoice, and test a webhook signature. The tools run in your browser and send nothing.',
  answer: 'These tools do small jobs around a crypto payment. They run in your browser, need no account and work with every gateway and wallet.',
};

export const xpubTool: Tool = {
  path: '/tools/xpub-to-address/',
  title: 'Xpub to address: list and convert xpub and zpub',
  h1: 'Xpub to address',
  description: 'Paste an xpub, ypub or zpub to see its first receive addresses and convert the prefix. The key stays in your browser. For Bitcoin accounts.',
  answer: 'Paste the public key of a Bitcoin account to see its receive addresses. Compare them with your wallet before you give the key to a payment gateway or a watch-only wallet.',
  faqs: [
    {
      q: 'Is it safe to paste an xpub?',
      a: 'The key cannot spend coins, but it shows every address and payment of the account. This page keeps it in your browser and sends it nowhere. Never paste a seed phrase or a key that starts with xprv, yprv or zprv on any website.',
    },
    {
      q: 'What is the difference between xpub, ypub and zpub?',
      a: 'The key is the same and only the first four bytes differ. They tell a wallet which addresses to make: xpub for legacy addresses that start with 1, ypub for addresses that start with 3, and zpub for native SegWit addresses that start with bc1q. Some wallets use xpub for all of them.',
    },
    {
      q: 'Why are the addresses different from my wallet?',
      a: 'The key can come from another account or another address type. Export the public key of the native SegWit (BIP84) account again, and select the address type that your wallet shows.',
    },
    {
      q: 'Can I convert a zpub to an xpub?',
      a: 'Yes. The page lists the same key with each prefix. Turmite reads both, and Bitcoin Core reads only the xpub form.',
    },
    {
      q: 'Does it work for multisig wallets?',
      a: 'No. A multisig address needs the public keys of all signers.',
    },
  ],
};

export const qrTool: Tool = {
  path: '/tools/crypto-payment-qr-code/',
  title: 'Crypto payment QR code generator',
  h1: 'Crypto payment QR code generator',
  description: 'Make a payment QR code with address and amount for Bitcoin, Monero, USDT, USDC, ETH, SOL, TRX and TON. It checks the address and downloads as SVG.',
  answer: 'Select a coin, enter your address and an amount, and download the QR code as SVG. The page checks the address first, so a typing error does not end up in the code.',
  faqs: [
    {
      q: 'What is in the QR code?',
      a: 'A payment link with your address and the amount, for example bitcoin:bc1q…?amount=0.001. Wallets follow different rules for links on Tron and the EVM networks, so the code for these networks holds the address only until you choose the link.',
    },
    {
      q: 'Which networks can I use for USDT?',
      a: 'Tron, Ethereum, BNB Smart Chain, Polygon and Solana. The customer must send on the network that you selected. USDT that arrives on another network can be lost.',
    },
    {
      q: 'Can I use one QR code for many customers?',
      a: 'You can, but you cannot tell who paid. A shop needs a new address for each order. A payment gateway makes one and watches it.',
    },
    {
      q: 'Does the code expire?',
      a: 'No. The code holds an address, and the address stays valid. The amount in coins does not follow the price, so make a new code when the rate changes.',
    },
    {
      q: 'Does this page see my address?',
      a: 'No. The code is made in your browser, and the address is not sent.',
    },
  ],
};

export const signatureTool: Tool = {
  path: '/tools/webhook-signature/',
  title: 'Webhook signature checker: HMAC SHA-256, SHA-512',
  h1: 'Webhook signature checker',
  description: 'Paste a webhook body, the secret and the signature to see if they match. Computes HMAC-SHA512 over sorted JSON and timestamped HMAC-SHA256 in the browser.',
  answer: 'Paste the body, the secret and the signature of a payment webhook to find out why your check fails. The page computes both signatures that Turmite sends, and the first one is also the IPN signature of the common hosted-gateway API.',
  faqs: [
    {
      q: 'Why does my signature not match?',
      a: 'The usual causes are a parsed body in place of the raw bytes, another secret, a space or line break at the end of the secret, and JSON with other number formats. 1.10 and 1.1 give different signatures.',
    },
    {
      q: 'What is the difference between the two signatures?',
      a: 'The HMAC-SHA512 signature covers the JSON body with its keys sorted. The HMAC-SHA256 signature covers a timestamp and the raw body, so your code can refuse an old request that somebody sends again.',
    },
    {
      q: 'Is it safe to paste my secret?',
      a: 'The page computes the signature in your browser and sends nothing. Use the secret of a test project when you can, and rotate a live secret if you pasted it somewhere else.',
    },
    {
      q: 'Which header has the signature?',
      a: 'Turmite sends the SHA-512 signature in x-turmite-sig, or in the header name that you set. The SHA-256 signature is in x-turmite-signature, and its time is in x-turmite-timestamp.',
    },
  ],
};

export const invoiceTool: Tool = {
  path: '/tools/crypto-invoice-generator/',
  title: 'Crypto invoice generator and free template',
  h1: 'Crypto invoice generator',
  description: 'Fill in a crypto invoice with a payment QR code and save it as PDF, or download the template as Markdown. Free, without an account, in your browser.',
  answer: 'Fill in the form, check the preview and print the invoice or save it as PDF. It has the price, the coin, the network, your address and a QR code.',
  faqs: [
    {
      q: 'What must a crypto invoice have?',
      a: 'The parts of a normal invoice (seller, customer, number, date, items and price), and four more: the coin, the network, the address and the amount in coins with the time until which it is valid.',
    },
    {
      q: 'Should the price be in crypto or in my currency?',
      a: 'Write the price in your currency and the amount in coins next to it. The coin amount follows the rate, so give it a time limit. The template has 60 minutes, which is also the default of the Turmite checkout.',
    },
    {
      q: 'How do I know that the invoice is paid?',
      a: 'Look at the address in your wallet or on a block explorer and wait for the confirmations. A gateway does this for you: it makes one address per invoice, counts the confirmations and tells your software.',
    },
    {
      q: 'Is the invoice valid for my tax office?',
      a: 'The rules are different in each country. Ask an accountant which fields you need.',
    },
    {
      q: 'Is my data stored?',
      a: 'No. The form works in your browser and sends nothing. It is empty again when you load the page again.',
    },
  ],
};

export const tools: Tool[] = [invoiceTool, qrTool, xpubTool, signatureTool];
