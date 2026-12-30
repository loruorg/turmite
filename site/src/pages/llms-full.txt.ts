import type { APIRoute } from 'astro';
import { getCollection } from 'astro:content';
import { docsMarkdown } from '../lib/docs-markdown';
import { docsOrder } from '../lib/docs-nav';
import { SITE } from '../lib/site';

export const GET: APIRoute = async () => {
  const entries = (await getCollection('docs'))
    .filter((e) => docsOrder.includes(e.id))
    .sort((a, b) => docsOrder.indexOf(a.id) - docsOrder.indexOf(b.id));
  const out = `# Turmite documentation\n\nEvery page of ${SITE}/docs/ in one file. Index: ${SITE}/llms.txt\n\n${entries.map(docsMarkdown).join('\n\n')}`;
  return new Response(out, { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
};
