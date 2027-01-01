// Checks the docs against the built site and the source code. Run after `pnpm build`. Exits 1 on a failure.
// - each link to a page or an anchor of this site works, from the docs and from the other pages;
// - each page has a Markdown copy that is not too long, and the README has the key facts of the site;
// - each environment variable and each `turmite` command in a code block exists in the code.
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { markdownHref } from '../src/lib/markdown-href.mjs';

const path = (p) => new URL(`../${p}`, import.meta.url).pathname;
const DIST = path('dist/');
const DOCS = path('src/content/docs/');
const REPO = path('../');
const failures = [];
const fail = (file, message) => failures.push(`${file}: ${message}`);
const read = (file) => readFileSync(file, 'utf8');
const walk = (dir, end) =>
  readdirSync(dir).flatMap((name) => {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) return name === 'node_modules' ? [] : walk(p, end);
    return p.endsWith(end) ? [p] : [];
  });

// ---- links and anchors -----------------------------------------------------------

const redirects = new Map(
  read(join(DIST, '_redirects')).split('\n').filter(Boolean).map((line) => line.split(/\s+/).slice(0, 2)),
);

/** The file that answers a path. Undefined when no file does. */
function fileFor(href) {
  let p = redirects.get(href) ?? href;
  if (/^https?:/.test(p)) return p;
  if (p.endsWith('/')) p += 'index.html';
  const file = join(DIST, p);
  return existsSync(file) && statSync(file).isFile() ? file : undefined;
}
const ids = new Map();
function idsOf(file) {
  if (!ids.has(file)) ids.set(file, new Set([...read(file).matchAll(/\sid="([^"]+)"/g)].map((m) => m[1])));
  return ids.get(file);
}

let links = 0;
for (const file of walk(DIST, '.html')) {
  const page = `/${relative(DIST, file).replace(/index\.html$/, '')}`;
  for (const [, raw] of read(file).matchAll(/<a\s[^>]*?href="([^"]+)"/g)) {
    const href = raw.replaceAll('&amp;', '&').replace(/^https:\/\/turmite\.com(?=\/|$)/, '');
    if (!/^[/#]/.test(href) || href.startsWith('//')) continue;
    links += 1;
    const [target, anchor] = href.split('#');
    const to = target.split('?')[0];
    const found = to === '' ? file : fileFor(to);
    if (!found) fail(page, `broken link ${href}`);
    else if (anchor && found.endsWith('.html') && !idsOf(found).has(decodeURIComponent(anchor))) fail(page, `no anchor for ${href}`);
  }
}

// ---- Markdown copies and key facts ---------------------------------------------------

/** Coding agents cut a longer page. */
const MAX_MARKDOWN = 50_000;
let copies = 0;
for (const file of walk(DIST, '.html')) {
  const page = `/${relative(DIST, file).replace(/index\.html$/, '')}`;
  if (read(file).includes('<meta name="robots" content="noindex"')) continue;
  const copy = join(DIST, markdownHref(page));
  if (!existsSync(copy)) fail(page, 'no Markdown copy');
  else if (statSync(copy).size > MAX_MARKDOWN) fail(page, `the Markdown copy has ${statSync(copy).size} bytes, more than ${MAX_MARKDOWN}`);
  copies += 1;
}
const readme = read(join(REPO, 'README.md'));
for (const fact of read(join(DIST, 'docs/index.md')).split('## Key facts')[1].match(/^- .+$/gm)) {
  if (!readme.includes(fact)) fail('README.md', `the key facts differ from the site: ${fact}`);
}

if (read(join(DIST, 'docs/agents.md')) !== read(join(REPO, 'crates/turmite/assets/instructions.md'))) {
  fail('docs/agents.md', '`turmite instructions` prints another text. Run: cp site/dist/docs/agents.md crates/turmite/assets/instructions.md');
}

// ---- variables and commands in code blocks ------------------------------------------

/** Every `TURMITE_*`, `POSTGRES_*` and `TM_*` name that the product reads. */
const sources = [
  ...walk(path('../crates/turmite/src/'), '.rs'),
  ...walk(path('../crates/turmite/tests/'), '.rs'),
  ...walk(path('../deploy/'), ''),
  ...walk(path('../scripts/'), '.sh'),
];
const NAME = /\b(?:TURMITE|POSTGRES)_[A-Z0-9_]+\b/g;
const known = new Set([
  ...sources.flatMap((f) => read(f).match(NAME) ?? []),
  // The variables of a shop that uses a client package. The server does not read them.
  ...['TURMITE_URL', 'TURMITE_API_KEY', 'TURMITE_IPN_SECRET'],
]);
// Names that the docs give to values in the reader's own shop.
const SHOP = new Set(['TM_API_KEY', 'TM_IPN_SECRET', 'TM_WEBHOOK_SECRET']);

/** clap's name for a variant or a field: `ResetPassword` is `reset-password`, `Reset2fa` is `reset2fa`. */
const kebab = (s) => s.replace(/([a-z0-9])([A-Z])/g, '$1-$2').replaceAll('_', '-').toLowerCase();

/** The body of an `enum` or a `struct` of the source, without comments. */
function body(source, name) {
  const start = source.search(new RegExp(`(?:enum|struct) ${name}\\b`));
  if (start < 0) throw new Error(`check-docs: no ${name} in the source of the CLI`);
  let depth = 0;
  for (let i = source.indexOf('{', start); i < source.length; i += 1) {
    if (source[i] === '{') depth += 1;
    if (source[i] === '}' && (depth -= 1) === 0) return source.slice(source.indexOf('{', start) + 1, i);
  }
  throw new Error(`check-docs: cannot read ${name}`);
}
const flagsIn = (text) => [...text.matchAll(/#\[arg\(long[^\]]*\]\s*(?:pub )?(\w+):/g)].map((m) => `--${kebab(m[1])}`);

/** Command name to { subcommands, flags }, read from the clap definitions. */
function commandTree(source, name) {
  const tree = new Map([['help', { subs: new Map(), flags: new Set() }]]);
  const text = body(source, name).replace(/^\s*\/\/\/.*$/gm, '');
  let depth = 0;
  let item = '';
  const add = (chunk) => {
    const variant = chunk.replace(/#\[(?!arg)[^\]]*\]/g, '').match(/^\s*([A-Z]\w*)/)?.[1];
    if (!variant) return;
    const sub = chunk.match(/command: (?:\w+::)*(\w+)/)?.[1];
    const args = chunk.match(/\((?:\w+::)*(\w+Args)\)/)?.[1];
    const flags = new Set(['--help', ...flagsIn(chunk), ...(args ? flagsIn(body(source, args)) : [])]);
    tree.set(kebab(variant), { subs: sub ? commandTree(source, sub) : new Map(), flags });
  };
  for (const c of text) {
    if ('{(['.includes(c)) depth += 1;
    if ('})]'.includes(c)) depth -= 1;
    if (c === ',' && depth === 0) {
      add(item);
      item = '';
    } else item += c;
  }
  add(item);
  return tree;
}
const clapSource = walk(path('../crates/turmite/src/'), '.rs').map(read).filter((s) => /^use clap::/m.test(s)).join('\n');
const cli = commandTree(clapSource, 'Command');

/** Checks the words after `turmite`. */
function checkCommand(file, words) {
  let level = cli;
  let flags = new Set(['--help', '--version']);
  for (const word of words) {
    if (/^[|&;<>#)]/.test(word)) return;
    if (word.startsWith('--')) {
      const flag = word.split('=')[0];
      if (!flags.has(flag)) fail(file, `turmite ${words.join(' ')}: no option ${flag}`);
    } else if (level.size > 0 && /^[a-z]/.test(word)) {
      const next = level.get(word);
      if (!next) return fail(file, `turmite ${words.join(' ')}: no command ${word}`);
      flags = next.flags;
      level = next.subs;
    }
  }
}

let commands = 0;
const SHELL = new Set(['bash', 'sh', 'shell', 'text', 'yaml']);
const files = [...walk(DOCS, '.md'), ...['README.md', 'sdk/typescript/README.md', 'plugins/woocommerce/README.md'].map((f) => join(REPO, f))];
for (const file of files) {
  const name = relative(REPO, file);
  const text = read(file);
  const blocks = [...text.matchAll(/^[ \t]*```(\w*)[^\n]*\n([\s\S]*?)^[ \t]*```/gm)].map((m) => ({ lang: m[1], code: m[2] }));
  const inline = [...text.replace(/^[ \t]*```[\s\S]*?^[ \t]*```/gm, '').matchAll(/`([^`\n]+)`/g)].map((m) => ({ lang: 'text', code: m[1] }));
  for (const { lang, code } of [...blocks, ...inline]) {
    for (const v of code.match(NAME) ?? []) if (!known.has(v) && !code.includes(`${v}*`)) fail(name, `no variable ${v} in the code`);
    for (const v of code.match(/\bTM_[A-Z_]+\b/g) ?? []) if (!SHOP.has(v)) fail(name, `${v} is not one of the shop variables of the docs`);
    if (!SHELL.has(lang)) continue;
    const joined = code.replace(/\\\n\s*/g, ' ');
    // `turmite <words>`, `docker compose run api <words>`, `docker run <image> <words>` and `command: [words]` in Compose.
    const calls = [
      ...joined.matchAll(/(?:^|[\s(]|release\/)turmite[ \t]+(?:turmite[ \t]+)?([a-z-][^\n`|]*)/gm),
      ...joined.matchAll(/docker compose run (?:--[\w-]+ )*(?:api|worker) ([^\n`|]+)/g),
      ...joined.matchAll(/turmitehq\/turmite:\S+ ([a-z][^\n`|]*)/g),
      ...joined.matchAll(/command: \[([^\]]+)\]/g),
    ];
    for (const [whole, rest] of calls) {
      // PostgreSQL uses `turmite` as a user and a database name.
      if (/psql|pg_dump|-U turmite|cd turmite|mcp add|\$@/.test(joined.split('\n').find((l) => l.includes(whole.trim())) ?? '')) continue;
      commands += 1;
      checkCommand(name, rest.replace(/["'\[\],]/g, ' ').trim().split(/\s+/).filter((w) => !/^[\[<]/.test(w)));
    }
  }
}

const problems = [...new Set(failures)];
if (problems.length) {
  console.error(`${problems.length} problems:\n  ${problems.join('\n  ')}`);
  process.exit(1);
}
console.log(`Docs check passed: ${links} links, ${copies} Markdown copies, ${commands} commands, ${known.size} known variables.`);
