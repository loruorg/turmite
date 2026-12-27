import type { APIRoute } from 'astro';
import { titleImage } from '../../lib/og.mjs';
import { indexedPages } from '../../lib/pages';

// One social image for each page, at the page's own path: /og/docs/install.png.
export async function getStaticPaths() {
  return (await indexedPages())
    .filter((p) => p.path !== '/')
    .map((p) => ({ params: { page: p.path.replace(/^\/|\/$/g, '') }, props: { title: p.title } }));
}

export const GET: APIRoute = ({ props }) =>
  new Response(titleImage(props.title as string), { headers: { 'Content-Type': 'image/png' } });
