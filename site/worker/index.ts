// The Worker in front of the static files of turmite.com. It does three things that files cannot do:
// - a missing page answers with the closest real pages;
// - a client that prefers Markdown gets the .md copy of a page;
// - Micaforge counts the requests of crawlers and AI agents, which run no JavaScript. People are not in it.
import { isAgent, Micaforge } from '@micaforge/sdk-server';
import { markdownHref, markdownLink } from '../src/lib/markdown-href.mjs';
import { closest, type PageEntry } from './closest.ts';

interface Env {
  ASSETS: { fetch(request: Request | string): Promise<Response> };
  MICAFORGE_INGEST_KEY?: string;
}
interface Context {
  waitUntil(promise: Promise<unknown>): void;
}

const SITE = 'https://turmite.com';
const MICAFORGE_SITE = 57;
/** 404.html has this comment in the place of the list. */
const SLOT = '<!--closest-->';

let pages: Promise<PageEntry[]> | undefined;
/** pages.json of the build. A failed read is not kept. */
function allPages(env: Env): Promise<PageEntry[]> {
  pages ??= env.ASSETS.fetch(`${SITE}/pages.json`)
    .then((r) => r.json() as Promise<PageEntry[]>)
    .catch(() => {
      pages = undefined;
      return [];
    });
  return pages;
}

const escape = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/** True when the client names Markdown and does not put HTML first, as coding agents do. */
export function wantsMarkdown(accept: string | null): boolean {
  if (!accept) return false;
  const types = accept.split(',').map((part) => {
    const [type, ...params] = part.trim().toLowerCase().split(';');
    const q = params.map((p) => p.trim()).find((p) => p.startsWith('q='));
    return { type: type.trim(), q: q ? Number(q.slice(2)) : 1 };
  });
  const quality = (name: string) => types.find((t) => t.type === name)?.q ?? 0;
  return quality('text/markdown') > 0 && quality('text/markdown') >= quality('text/html');
}

async function missing(request: Request, env: Env, page: Response): Promise<Response> {
  const { pathname } = new URL(request.url);
  const near = closest(pathname, await allPages(env));
  const headers = new Headers(page.headers);
  headers.delete('etag');
  headers.delete('content-length');
  if (/\.(md|mdx|txt)$/.test(pathname) || wantsMarkdown(request.headers.get('accept'))) {
    headers.set('content-type', 'text/markdown; charset=utf-8');
    const list = near.map((p) => `- [${p.title}](${markdownLink(p.path)}): ${p.description}`).join('\n');
    const body = `# Page not found\n\nThere is no page at ${pathname}.\n\n${list ? `The closest pages:\n\n${list}\n\n` : ''}All pages: ${SITE}/llms.txt\n`;
    return new Response(body, { status: 404, headers });
  }
  const list = near.map((p) => `<li><a href="${escape(p.path)}">${escape(p.title)}</a><span>${escape(p.description)}</span></li>`).join('');
  const html = (await page.text()).replace(SLOT, () => (list ? `<h2>The closest pages</h2><ul>${list}</ul>` : ''));
  return new Response(html, { status: 404, headers });
}

async function answer(request: Request, env: Env): Promise<Response> {
  const url = new URL(request.url);
  const isPage = url.pathname.endsWith('/');
  if (isPage && wantsMarkdown(request.headers.get('accept'))) {
    const copy = await env.ASSETS.fetch(new Request(new URL(markdownHref(url.pathname), url), request));
    if (copy.ok) return withHeaders(copy, { vary: 'accept', link: `<${SITE}${url.pathname}>; rel="canonical"` });
  }
  const response = await env.ASSETS.fetch(request);
  if (response.status === 404 && (request.method === 'GET' || request.method === 'HEAD')) return missing(request, env, response);
  if (isPage && response.ok) return withHeaders(response, { vary: 'accept' });
  if (url.pathname.endsWith('.md') && response.ok) {
    const page = url.pathname.replace(/(index)?\.md$/, (_, index) => (index ? '' : '/'));
    return withHeaders(response, { link: `<${SITE}${page}>; rel="canonical"` });
  }
  return response;
}

function withHeaders(response: Response, add: Record<string, string>): Response {
  const out = new Response(response.body, response);
  for (const [name, value] of Object.entries(add)) out.headers.set(name, value);
  return out;
}

/** Sends the request of a crawler or an AI agent to Micaforge. It never fails and never delays the answer. */
function report(request: Request, response: Response, env: Env, context: Context, started: number): void {
  const agent = request.headers.get('user-agent');
  if (!env.MICAFORGE_INGEST_KEY || !agent || !isAgent(agent)) return;
  const client = new Micaforge({
    host: 'https://api.micaforge.com',
    siteId: MICAFORGE_SITE,
    ingestKey: env.MICAFORGE_INGEST_KEY,
    logger: null,
    flushOnExit: false,
  });
  client.agentHit({
    userAgent: agent,
    url: request.url,
    method: request.method,
    status: response.status,
    bytes: Number(response.headers.get('content-length')) || undefined,
    durationMs: Date.now() - started,
    contentType: response.headers.get('content-type')?.split(';')[0],
    conditional: request.headers.has('if-none-match') || request.headers.has('if-modified-since'),
    ip: request.headers.get('cf-connecting-ip') ?? undefined,
  });
  context.waitUntil(client.flush());
}

export default {
  async fetch(request: Request, env: Env, context: Context): Promise<Response> {
    const started = Date.now();
    const response = await answer(request, env);
    report(request, response, env, context, started);
    return response;
  },
};
