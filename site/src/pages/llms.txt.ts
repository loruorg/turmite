import type { APIRoute } from 'astro';
import { getCollection } from 'astro:content';
import { docsMarkdown } from '../lib/docs-markdown';
import { docsNav } from '../lib/docs-nav';
import { markdownHref, markdownLink } from '../lib/markdown-href.mjs';
import { indexedPages, type IndexedPage } from '../lib/pages';
import { BLOG, keyFacts, product, SITE } from '../lib/site';

const line = (path: string, title: string, description: string) => `- [${title}](${markdownLink(path)}): ${description}`;

/** The first pages for each task. The rest of the docs follow by section. */
const START = ['agents', 'quick-start', 'install', 'first-payment', 'verify-webhooks', 'api-reference'];
const GROUPS: Partial<Record<IndexedPage['group'], string>> = { compare: 'Comparisons', about: 'About' };

export const GET: APIRoute = async () => {
  const entries = await getCollection('docs');
  const docs = new Map(entries.map((e) => [e.id, e.data]));
  // About four characters make one token.
  const tokens = Math.round(entries.reduce((sum, e) => sum + docsMarkdown(e).length, 0) / 40_000) * 10_000;
  const doc = (slug: string) => {
    const e = docs.get(slug);
    return e ? [line(slug === 'index' ? '/docs/' : `/docs/${slug}/`, e.title, e.description)] : [];
  };
  const pages = (await indexedPages()).filter((p) => p.group !== 'docs' && p.group !== 'home');
  const groups = [...new Set(pages.map((p) => p.group))].map((group) => {
    const lines = pages.filter((p) => p.group === group).map((p) => line(p.path, p.title, p.description));
    return `## ${GROUPS[group] ?? group[0].toUpperCase() + group.slice(1)}\n\n${lines.join('\n')}`;
  });

  const out = `# ${product.name}

> ${product.oneLiner}

${keyFacts.map((f) => `- ${f.label}: ${f.text}`).join('\n')}
- Version: ${product.version}. Source: ${product.repo}. Image: ${product.image} on Docker Hub.

Each page has a Markdown copy at its address with \`.md\`, for example ${SITE}${markdownHref('/pricing/')}.

## Start

${START.flatMap(doc).join('\n')}
- [OpenAPI file](${SITE}/openapi.yaml): the merchant API as OpenAPI 3.1. Also as [JSON](${SITE}/openapi.json)
- [MCP server](${markdownLink('/docs/agents/')}#mcp-server): each Turmite server has one at \`/v1/mcp\`, with tools for the merchant API
- [All docs in one file](${SITE}/llms-full.txt): about ${tokens.toLocaleString('en-US')} tokens

${docsNav.map((s) => `## ${s.section === 'Start' ? 'Install' : s.section}\n\n${s.items.filter((i) => !START.includes(i)).flatMap(doc).join('\n')}`).join('\n\n')}

${groups.join('\n\n')}
- [Blog](${BLOG}): guides on self-hosted crypto payments
`;
  return new Response(out, { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
};
