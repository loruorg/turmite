// Sidebar order. Each slug is a file in src/content/docs/<slug>.md ("index" is /docs/).
export const docsNav: { section: string; items: string[] }[] = [
  { section: 'Start', items: ['index', 'quick-start', 'install', 'panels', 'home-servers', 'first-payment', 'agents', 'migrate'] },
  {
    section: 'Set up',
    items: ['nodes', 'node-providers', 'wallets', 'hot-wallets', 'sweeps', 'projects', 'dashboard', 'checkout', 'checkout-theme', 'exchange', 'go-live'],
  },
  {
    section: 'Integrate',
    items: [
      'merchant-api',
      'create-payments',
      'payment-object',
      'statuses',
      'webhooks',
      'verify-webhooks',
      'errors',
      'networks',
      'sdk',
      'php',
      'n8n',
      'api-reference',
    ],
  },
  {
    section: 'Shop plugins',
    items: ['woocommerce', 'prestashop', 'opencart', 'magento', 'shopware', 'odoo', 'drupal-commerce', 'medusa', 'bagisto', 'joomla', 'whmcs', 'paymenter', 'fossbilling', 'moodle'],
  },
  { section: 'Payouts', items: ['payouts', 'payouts-api'] },
  {
    section: 'Run the server',
    items: ['environment', 'cli', 'reverse-proxy', 'path-prefix', 'private-dashboard', 'backups', 'upgrades', 'monitoring', 'troubleshooting'],
  },
  { section: 'Security', items: ['security-model', 'threat-model', 'deposit-contracts', 'rotate-secrets', 'report-vulnerability'] },
  { section: 'Project', items: ['architecture', 'contributing', 'license'] },
];

export const docsOrder: string[] = docsNav.flatMap((s) => s.items);

export function docsHref(slug: string): string {
  return slug === 'index' ? '/docs/' : `/docs/${slug}/`;
}

export function sectionOf(slug: string): string | undefined {
  return docsNav.find((s) => s.items.includes(slug))?.section;
}
