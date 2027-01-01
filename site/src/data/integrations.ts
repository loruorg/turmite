// The platforms that have a Turmite plugin, package or guide. /integrations/ shows them.
import type { Faq } from '../lib/site';

export interface Integration {
  name: string;
  /** What the merchant or the developer gets. */
  text: string;
  /** The setup guide. */
  docs: string;
  /** Where the code is. */
  source?: string;
}

export interface IntegrationGroup {
  id: string;
  title: string;
  items: Integration[];
}

const REPO = 'https://github.com/turmitehq/turmite';

export const integrationGroups: IntegrationGroup[] = [
  {
    id: 'shops',
    title: 'Shop systems',
    items: [
      {
        name: 'WooCommerce',
        text: 'A payment method for the classic checkout and the block checkout. The customer pays on your Turmite server, and the order changes to paid when the payment is finished.',
        docs: '/docs/woocommerce/',
        source: `${REPO}/tree/main/plugins/woocommerce`,
      },
      {
        name: 'PrestaShop',
        text: 'A payment module for PrestaShop 8 and 9, also with multistore. The order page in the back office shows each payment update and the transaction hash.',
        docs: '/docs/prestashop/',
        source: `${REPO}-prestashop`,
      },
      {
        name: 'OpenCart',
        text: 'A payment extension for OpenCart 3 and 4, with one zip file for each. A late payment opens a cancelled order again.',
        docs: '/docs/opencart/',
        source: `${REPO}-opencart`,
      },
      {
        name: 'Magento and Adobe Commerce',
        text: 'A payment method for Magento Open Source, Adobe Commerce and Mage-OS 2.4.7 and later. It works with the Luma checkout, REST and GraphQL.',
        docs: '/docs/magento/',
        source: `${REPO}-magento`,
      },
      {
        name: 'Shopware',
        text: 'A payment plugin for Shopware 6.6 and 6.7, in English and German. Each sales channel can have its own Turmite project.',
        docs: '/docs/shopware/',
        source: `${REPO}-shopware`,
      },
      {
        name: 'Odoo',
        text: 'A payment provider for Odoo 18, 19 and 20. Customers pay website orders, invoices and sales orders.',
        docs: '/docs/odoo/',
        source: `${REPO}-odoo`,
      },
      {
        name: 'Drupal Commerce',
        text: 'An off-site payment gateway for Drupal Commerce 3 and 4. Commerce places the order when the payment is finished.',
        docs: '/docs/drupal-commerce/',
        source: `${REPO}-drupal`,
      },
      {
        name: 'Medusa',
        text: 'A payment provider for Medusa v2 on npm, with the storefront code for the redirect to the checkout.',
        docs: '/docs/medusa/',
        source: `${REPO}-medusa`,
      },
      {
        name: 'Bagisto',
        text: 'A Composer package for Bagisto 2 and Laravel 13. A paid order gets its invoice, and a refund in Turmite becomes a refund of the order.',
        docs: '/docs/bagisto/',
        source: `${REPO}-bagisto`,
      },
      {
        name: 'HikaShop and VirtueMart',
        text: 'One Joomla package with a payment plugin for each shop: HikaShop 6 on Joomla 5.4 and 6, and VirtueMart 4.8 on Joomla 5.4.',
        docs: '/docs/joomla/',
        source: `${REPO}-joomla`,
      },
    ],
  },
  {
    id: 'billing',
    title: 'Hosting and client billing',
    items: [
      {
        name: 'WHMCS',
        text: 'A gateway module for WHMCS 8.13 and 9.1. The client pays from the order form or from an invoice. A second payment goes to the credit balance of the client.',
        docs: '/docs/whmcs/',
        source: `${REPO}-whmcs`,
      },
      {
        name: 'Paymenter',
        text: 'A gateway extension for Paymenter 1.6 and later. The customer pays each invoice, and Paymenter then activates or renews the service.',
        docs: '/docs/paymenter/',
        source: `${REPO}-paymenter`,
      },
      {
        name: 'FOSSBilling',
        text: 'A payment adapter for FOSSBilling 0.8.9 and later. A payment goes to the balance of the client, and FOSSBilling pays the invoice from it.',
        docs: '/docs/fossbilling/',
        source: `${REPO}-fossbilling`,
      },
    ],
  },
  {
    id: 'courses',
    title: 'Online courses',
    items: [
      {
        name: 'Moodle',
        text: 'A payment gateway for Moodle 4.5 to 5.3. Moodle enrols the user when the payment is finished.',
        docs: '/docs/moodle/',
        source: `${REPO}-moodle`,
      },
    ],
  },
  {
    id: 'code',
    title: 'Your own code',
    items: [
      {
        name: 'TypeScript and JavaScript',
        text: 'The @turmite/sdk package on npm has typed calls for payments, invoices and payouts, and it checks webhook signatures. It runs on Node.js, Deno, Bun and Cloudflare Workers.',
        docs: '/docs/sdk/',
        source: `${REPO}/tree/main/sdk/typescript`,
      },
      {
        name: 'PHP, Laravel and Symfony',
        text: 'The turmite/sdk package for Composer has the same calls and checks. The guide has a controller for Laravel and one for Symfony.',
        docs: '/docs/php/',
        source: `${REPO}-php`,
      },
      {
        name: 'n8n',
        text: 'A node that creates invoices and payments, and a trigger that starts a workflow when a payment or a payout changes.',
        docs: '/docs/n8n/',
        source: `${REPO}-n8n`,
      },
      {
        name: 'Other languages',
        text: 'Create an invoice with one HTTP request and send the customer to its page. The API has an OpenAPI file, from which you can generate a client.',
        docs: '/docs/merchant-api/',
        source: '/openapi.yaml',
      },
      {
        name: 'Webhooks',
        text: 'Turmite sends a signed request at each status change. The guide has code that checks the signature in six languages.',
        docs: '/docs/verify-webhooks/',
      },
      {
        name: 'Code for a hosted gateway',
        text: 'The merchant API has the paths, fields, statuses and IPN signature of the common hosted-gateway API. Change the base URL, the API key and the IPN secret, and keep your code.',
        docs: '/docs/migrate/',
      },
    ],
  },
  {
    id: 'servers',
    title: 'Servers and panels',
    items: [
      {
        name: 'Dokploy, Coolify and other panels',
        text: 'One Compose file with environment variables, behind the reverse proxy of the panel.',
        docs: '/docs/panels/',
        source: `${REPO}/tree/main/deploy/panel`,
      },
      {
        name: 'Home servers',
        text: 'Turmite on a machine at home, without a public domain, and as a package for an app store.',
        docs: '/docs/home-servers/',
      },
      {
        name: 'Kubernetes',
        text: 'One manifest file. Set the image tag and the host of the Ingress.',
        docs: '/docs/panels/#kubernetes',
        source: `${REPO}/tree/main/deploy/k8s`,
      },
    ],
  },
  {
    id: 'exchange',
    title: 'Other coins',
    items: [
      {
        name: 'Trocador',
        text: 'With your own Trocador API key, a customer can pay with a coin that your project does not accept. An exchange swaps it, and you receive a coin that you do accept. The option is off by default.',
        docs: '/docs/exchange/',
      },
    ],
  },
];

export const integrationFaqs: Faq[] = [
  {
    q: 'My shop system is not on this page. Can I still use Turmite?',
    a: 'Yes, if the shop can run your code. Create an invoice through the API, send the customer to its page and mark the order as paid when the webhook says finished. A plugin for the common hosted-gateway API also works when it lets you set the base URL.',
  },
  {
    q: 'What do the plugins cost?',
    a: 'Nothing. They are free and open source, and Turmite takes no fee per payment.',
  },
  {
    q: 'Does a plugin hold keys or coins?',
    a: 'No. It has an API key and the IPN secret of your Turmite project. The coins do not go through the shop.',
  },
];
