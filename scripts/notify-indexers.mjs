// Compares two sitemaps. Sends new pages to Rapid Indexer, and new and changed pages to IndexNow.
// Usage: node scripts/notify-indexers.mjs BEFORE.xml AFTER.xml [--dry-run]
import { readFileSync } from 'node:fs';

const HOST = 'turmite.com';
const INDEXNOW_KEY = '7776cdb916524764a05a44c51ef1b36c';
const [beforeFile, afterFile, flag] = process.argv.slice(2);

const pages = (file) =>
  new Map(
    [...readFileSync(file, 'utf8').matchAll(/<loc>([^<]+)<\/loc>(?:\s*<lastmod>([^<]+)<\/lastmod>)?/g)].map((m) => [m[1], m[2] ?? '']),
  );
const before = pages(beforeFile);
const after = pages(afterFile);
const added = [...after.keys()].filter((url) => !before.has(url));
const changed = [...after].filter(([url, date]) => before.has(url) && date > before.get(url)).map(([url]) => url);

console.log(`${added.length} new, ${changed.length} changed`);
for (const url of added) console.log(`new      ${url}`);
for (const url of changed) console.log(`changed  ${url}`);
if (flag === '--dry-run' || added.length + changed.length === 0) process.exit(0);

async function post(name, url, body, headers = {}) {
  const res = await fetch(url, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json; charset=utf-8', 'User-Agent': 'curl/8.7.1', ...headers },
    body: JSON.stringify(body),
  });
  const text = await res.text();
  console.log(`${name}: HTTP ${res.status} ${text.slice(0, 300)}`);
  if (!res.ok) process.exitCode = 1;
}

if (added.length) {
  const key = process.env.RAPID_INDEXER_API_KEY;
  if (!key) throw new Error('RAPID_INDEXER_API_KEY is not set');
  await post(
    'Rapid Indexer',
    'https://rapid-indexer.com/api/v1/index.php?action=create_task',
    {
      urls: added,
      type: 'indexer',
      engine: 'google',
      title: `${HOST} ${new Date().toISOString().slice(0, 10)}`,
      vip: true,
      enable_google_indexing: true,
      enable_brave_indexing: true,
    },
    { 'X-API-Key': key },
  );
}
await post('IndexNow', 'https://api.indexnow.org/indexnow', {
  host: HOST,
  key: INDEXNOW_KEY,
  keyLocation: `https://${HOST}/${INDEXNOW_KEY}.txt`,
  urlList: [...added, ...changed],
});
