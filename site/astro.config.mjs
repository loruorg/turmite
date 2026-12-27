import { defineConfig } from 'astro/config';
import sitemap from '@astrojs/sitemap';
import { satteri } from '@astrojs/markdown-satteri';
import { monoLight, monoDark } from './src/lib/shiki-themes.mjs';
import { stripVerify } from './src/lib/markdown-plugins.mjs';

export default defineConfig({
  site: 'https://turmite.com',
  trailingSlash: 'ignore',
  build: { format: 'directory' },
  // Scripts stay external (strict CSP).
  vite: { build: { assetsInlineLimit: 0 } },
  integrations: [sitemap({ filter: (page) => !page.endsWith('/404/') })],
  markdown: {
    processor: satteri({ features: { smartPunctuation: false }, hastPlugins: [stripVerify] }),
    shikiConfig: {
      themes: { light: monoLight, dark: monoDark },
      langAlias: { caddyfile: 'text', env: 'dotenv' },
    },
  },
});
