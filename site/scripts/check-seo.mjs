// Checks the built site in dist/. Run after `pnpm build`. Exits 1 on a failure.
import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative, sep } from 'node:path';

const SITE = 'https://turmite.com';
const DIST = new URL('../dist/', import.meta.url).pathname;
const failures = [];
const fail = (file, message) => failures.push(`${file}: ${message}`);

const walk = (dir) =>
  readdirSync(dir).flatMap((name) => {
    const p = join(dir, name);
    return statSync(p).isDirectory() ? walk(p) : [p];
  });
const htmlFiles = walk(DIST).filter((f) => f.endsWith('.html'));
const redirects = new Set(
  readFileSync(join(DIST, '_redirects'), 'utf8').split('\n').filter(Boolean).map((line) => line.split(' ')[0]),
);

/** The page at a path: /docs/ is dist/docs/index.html. */
function exists(href) {
  const path = href.split(/[?#]/)[0];
  return path === '' || redirects.has(path) || existsSync(join(DIST, path, path.endsWith('/') ? 'index.html' : ''));
}
const meta = (html, key, name) => html.match(new RegExp(`<meta ${key}="${name}" content="([^"]*)"`))?.[1];

const titles = new Map();
const indexable = [];
for (const file of htmlFiles) {
  const name = relative(DIST, file).split(sep).join('/');
  const path = `/${name.replace(/index\.html$/, '').replace(/\.html$/, '')}`;
  const html = readFileSync(file, 'utf8');
  const noindex = html.includes('<meta name="robots" content="noindex"');
  if (!noindex) indexable.push(path);

  const h1 = html.match(/<h1[\s>]/g)?.length ?? 0;
  if (h1 !== 1) fail(name, `${h1} h1 elements`);
  const title = html.match(/<title>([^<]*)<\/title>/)?.[1] ?? '';
  if (title.length < 10 || title.length > 70) fail(name, `title has ${title.length} characters: ${title}`);
  if (titles.has(title)) fail(name, `same title as ${titles.get(title)}`);
  titles.set(title, name);
  const description = meta(html, 'name', 'description') ?? '';
  if (!noindex && (description.length < 40 || description.length > 200)) fail(name, `description has ${description.length} characters`);
  if (!noindex && html.match(/<link rel="canonical" href="([^"]+)"/)?.[1] !== SITE + path) fail(name, 'wrong canonical');
  const image = meta(html, 'property', 'og:image');
  if (!image || !existsSync(join(DIST, new URL(image).pathname))) fail(name, `no social image at ${image}`);

  const graph = JSON.parse(html.match(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/)?.[1] ?? '{}')['@graph'] ?? [];
  const types = graph.map((node) => node['@type']);
  for (const type of ['Organization', 'WebSite']) if (!types.includes(type)) fail(name, `no ${type} in the schema`);
  if (!noindex && path !== '/' && !types.includes('BreadcrumbList')) fail(name, 'no BreadcrumbList in the schema');

  for (const [, href] of html.matchAll(/<a [^>]*?href="([^"]+)"/g)) if (href.startsWith('/') && !exists(href)) fail(name, `broken link ${href}`);
  // The compiler removes a line break between a word and a link. Write {' '} at the end of the line.
  for (const [text] of html.matchAll(/[a-z.,:]<(?:a|code|button)[ >][^<]{0,80}|<\/(?:a|code)>[a-zA-Z][^<]{0,20}/g)) fail(name, `no space at a link: ${text.slice(0, 100)}`);
  for (const [tag] of html.matchAll(/<img [^>]*>/g)) {
    if (!/ alt[="\s>]/.test(tag)) fail(name, `image without alt: ${tag.slice(0, 80)}`);
    if (!/ width=/.test(tag) || !/ height=/.test(tag)) fail(name, `image without size: ${tag.slice(0, 80)}`);
  }
}

// Names that no text of the site may have. This file may not have them either, so it holds their hashes.
const FORBIDDEN = new Set(['4f37a58108330d24', '26341521cd5df537', '955c196a938d6cef']);
const hashes = new Map();
for (const file of walk(DIST).filter((f) => /\.(html|md|txt|json|xml|yaml|svg)$/.test(f))) {
  for (const word of new Set(readFileSync(file, 'utf8').toLowerCase().match(/[a-z]{6,20}/g) ?? [])) {
    if (!hashes.has(word)) hashes.set(word, createHash('sha256').update(word).digest('hex').slice(0, 16));
    if (FORBIDDEN.has(hashes.get(word))) fail(relative(DIST, file), 'has a name that the texts of Turmite never use. The owner\'s rule names it');
  }
}

const locs = [...readFileSync(join(DIST, 'sitemap.xml'), 'utf8').matchAll(/<loc>([^<]+)<\/loc>(<lastmod>\d{4}-\d{2}-\d{2}<\/lastmod>)?/g)];
const inSitemap = new Set(locs.map((m) => m[1].slice(SITE.length)));
for (const m of locs) if (!m[2]) fail('sitemap.xml', `no lastmod for ${m[1]}`);
for (const p of indexable) if (!inSitemap.has(p)) fail('sitemap.xml', `no ${p}`);
for (const p of inSitemap) if (!indexable.includes(p)) fail('sitemap.xml', `${p} is not a page that search engines may index`);

if (failures.length) {
  console.error(`${failures.length} problems:\n  ${failures.join('\n  ')}`);
  process.exit(1);
}
console.log(`SEO check passed: ${htmlFiles.length} pages, ${inSitemap.size} in the sitemap.`);
