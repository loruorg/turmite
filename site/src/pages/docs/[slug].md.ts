import type { APIRoute } from 'astro';
import { getCollection, type CollectionEntry } from 'astro:content';
import { docsMarkdown } from '../../lib/docs-markdown';
import { docsOrder } from '../../lib/docs-nav';

export async function getStaticPaths() {
  const entries = await getCollection('docs');
  return entries.filter((e) => docsOrder.includes(e.id)).map((entry) => ({ params: { slug: entry.id }, props: { entry } }));
}

export const GET: APIRoute = ({ props }) =>
  new Response(docsMarkdown(props.entry as CollectionEntry<'docs'>), { headers: { 'Content-Type': 'text/markdown; charset=utf-8' } });
