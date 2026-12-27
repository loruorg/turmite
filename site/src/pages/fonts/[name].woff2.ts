import fs from 'node:fs';
import type { APIRoute } from 'astro';

// The site fonts at a fixed address, for blog.turmite.com.
export function getStaticPaths() {
  return ['inter-core', 'jetbrains-mono-core'].map((name) => ({ params: { name } }));
}

export const GET: APIRoute = ({ params }) =>
  new Response(fs.readFileSync(`src/fonts/${params.name}.woff2`), { headers: { 'Content-Type': 'font/woff2' } });
