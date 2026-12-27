import fs from 'node:fs';
import { defineConfig } from 'astro/config';
import { satteri } from '@astrojs/markdown-satteri';
import { monoLight, monoDark } from './src/lib/shiki-themes.mjs';
import { stripVerify } from './src/lib/markdown-plugins.mjs';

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

export default defineConfig({
  site: 'https://turmite.com',
  trailingSlash: 'ignore',
  build: { format: 'directory' },
  // Scripts stay external (strict CSP). The three.js chunk loads on demand, so its size does not block the page.
  vite: { build: { assetsInlineLimit: 0, chunkSizeWarningLimit: 600 } },
  integrations: [permanentSlashes],
  markdown: {
    processor: satteri({ features: { smartPunctuation: false }, hastPlugins: [stripVerify] }),
    shikiConfig: {
      themes: { light: monoLight, dark: monoDark },
      langAlias: { caddyfile: 'text', env: 'dotenv' },
    },
  },
});
