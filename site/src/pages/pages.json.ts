import type { APIRoute } from 'astro';
import { indexedPages } from '../lib/pages';

// The Worker reads this list to answer a missing page with the closest real ones.
export const GET: APIRoute = async () =>
  new Response(JSON.stringify((await indexedPages()).map(({ path, title, description }) => ({ path, title, description }))), {
    headers: { 'Content-Type': 'application/json; charset=utf-8' },
  });
