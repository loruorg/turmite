import fs from 'node:fs';
import { defineConfig } from 'astro/config';
import { satteri } from '@astrojs/markdown-satteri';
import { monoLight, monoDark } from './src/lib/shiki-themes.mjs';
import { markdownHref } from './src/lib/markdown-href.mjs';
import { stripVerify } from './src/lib/markdown-plugins.mjs';
import { pageMarkdown } from './src/lib/page-markdown.mjs';

// The host answers /docs/install with a temporary redirect to /docs/install/. These make each one permanent.
const permanentSlashes = {
  name: 'permanent-slashes',
  hooks: {
    'astro:build:done': ({ dir, pages }) => {
      const lines = pages.map((p) => p.pathname.replace(/\/$/, '')).filter((p) => p && p !== '404').map((p) => `/${p} /${p}/ 301`);
      fs.appendFileSync(new URL('_redirects', dir), `${lines.join('\n')}\n`);
    },
  },
};

// Each page has a Markdown copy at its address with .md. The docs pages make theirs from their source files.
const markdownCopies = {
  name: 'markdown-copies',
  hooks: {
    'astro:build:done': ({ dir, pages }) => {
      for (const { pathname } of pages) {
        if (pathname === '404/' || pathname === '404') continue;
        const copy = new URL(`.${markdownHref(`/${pathname}`)}`, dir);
        if (!fs.existsSync(copy)) fs.writeFileSync(copy, pageMarkdown(fs.readFileSync(new URL(`${pathname}index.html`, dir), 'utf8')));
      }
    },
  },
};

export default defineConfig({
  site: 'https://turmite.com',
  trailingSlash: 'ignore',
  build: { format: 'directory' },
  // Scripts stay external (strict CSP).
  vite: { build: { assetsInlineLimit: 0 } },
  integrations: [permanentSlashes, markdownCopies],
  markdown: {
    processor: satteri({ features: { smartPunctuation: false }, hastPlugins: [stripVerify] }),
    shikiConfig: {
      themes: { light: monoLight, dark: monoDark },
      langAlias: { caddyfile: 'text', env: 'dotenv' },
    },
  },
});
