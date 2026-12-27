import type { APIRoute } from 'astro';
import { indexedPages } from '../lib/pages';
import { absolute } from '../lib/site';

export const GET: APIRoute = async () => {
  const urls = (await indexedPages()).map(
    (p) => `<url><loc>${absolute(p.path)}</loc>${p.updated ? `<lastmod>${p.updated}</lastmod>` : ''}</url>`,
  );
  return new Response(
    `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls.join('\n')}\n</urlset>\n`,
    { headers: { 'Content-Type': 'application/xml; charset=utf-8' } },
  );
};
