import type { APIRoute } from 'astro';
import { getCollection } from 'astro:content';
import { docsNav } from '../lib/docs-nav';
import { indexedPages } from '../lib/pages';
import { absolute, BLOG, longDate, product, SITE, usdcNetworks, usdtNetworks } from '../lib/site';

export const GET: APIRoute = async () => {
  const entries = new Map((await getCollection('docs')).map((e) => [e.id, e]));
  const pages = await indexedPages();
  const links = (group: string) =>
    pages.filter((p) => p.group === group).map((p) => `- [${p.title}](${absolute(p.path)}): ${p.description}`).join('\n');
  const bullets = (items: string[]) => items.map((t) => `- ${t}`).join('\n');

  let out = `# ${product.name}

> ${product.oneLiner} ${product.description}

## Facts

- Price: free. No fee per payment, no account, no paid edition.
- License: ${product.license}. Source: ${product.repo}
- Version ${product.version}, ${longDate(product.firstRelease)}. Image: ${product.image} on Docker Hub (linux/amd64, linux/arm64).
- Networks: ${product.networks.map((n) => n.name).join(', ')}.
- USDT: ${usdtNetworks}.
- USDC: ${usdcNetworks}.
- Install on a Linux server: \`curl -fsSL ${SITE}/install.sh | sudo sh -s -- --site-url https://pay.example.com\`
- The merchant API has the same paths, fields, statuses and IPN signature as the common hosted-gateway API. An existing integration changes the base URL, the API key and the IPN secret.
- Published by ${product.company}. Contact: ${product.email}

## Features

${bullets(product.features)}

## Limits

${bullets(product.limits)}

## Keys on the server

${bullets(product.networks.map((n) => `${n.name}: ${n.key}.`))}

## Comparisons

${links('compare')}

## About

${links('about')}
- [Blog](${BLOG}): guides on self-hosted crypto payments
${links('blog')}

# Documentation

Each docs page is also Markdown at the URL below. All pages in one file: ${SITE}/llms-full.txt
`;
  for (const s of docsNav) {
    out += `\n## ${s.section}\n\n`;
    for (const slug of s.items) {
      const e = entries.get(slug);
      if (!e) continue;
      out += `- [${e.data.title}](${SITE}/docs/${slug}.md): ${e.data.description}\n`;
    }
  }
  return new Response(out, { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
};
