// Every page that search engines may index, with the date its content last changed.
// The sitemap, llms.txt and the social images read this list.
import { execFileSync } from 'node:child_process';
import { getCollection } from 'astro:content';
import { alternatives, best, versus } from '../data/compare';
import { docsHref, docsOrder } from './docs-nav';
import { pageDates } from './site';

export interface IndexedPage {
  path: string;
  title: string;
  description: string;
  /** Group in llms.txt. Docs pages have their own index there. */
  group: 'home' | 'docs' | 'compare' | 'about' | 'blog';
  updated?: string;
}

/** The date of the last commit that changed one of the files. Never the build time. */
export function gitDate(...files: string[]): string | undefined {
  try {
    return execFileSync('git', ['log', '-1', '--format=%cs', '--', ...files], { encoding: 'utf8' }).trim() || undefined;
  } catch {
    return undefined;
  }
}

export function docsUpdated(slug: string): string | undefined {
  const files = [`src/content/docs/${slug}.md`];
  if (slug === 'api-reference') files.push('../openapi.yaml');
  return gitDate(...files);
}

export async function indexedPages(): Promise<IndexedPage[]> {
  const docs = (await getCollection('docs')).filter((e) => docsOrder.includes(e.id));
  docs.sort((a, b) => docsOrder.indexOf(a.id) - docsOrder.indexOf(b.id));
  const posts = await getCollection('blog');
  return [
    {
      path: '/',
      title: 'Turmite',
      description: 'Self-hosted crypto payment gateway',
      group: 'home',
      updated: gitDate('src/pages/index.astro', 'src/components/home'),
    },
    { path: best.path, title: best.h1, description: best.description, group: 'compare', updated: pageDates(best.path, best.competitors).updated },
    ...versus.map((p) => ({
      path: p.path,
      title: p.h1,
      description: p.description,
      group: 'compare' as const,
      updated: pageDates(p.path, [p.competitor]).updated,
    })),
    ...alternatives.map((p) => ({
      path: p.path,
      title: p.h1,
      description: p.description,
      group: 'compare' as const,
      updated: pageDates(p.path, [p.competitor, ...p.options.flatMap((o) => o.slug ?? [])]).updated,
    })),
    { path: '/about/', title: 'About Turmite', description: 'What Turmite is, the key facts and who makes it', group: 'about', updated: pageDates('/about/').updated },
    { path: '/privacy/', title: 'Privacy', description: 'What this website records, and what a Turmite server sends', group: 'about', updated: pageDates('/privacy/').updated },
    { path: '/terms/', title: 'Terms', description: 'License, warranty and who is responsible for a server', group: 'about', updated: pageDates('/terms/').updated },
    ...docs.map((e) => ({
      path: docsHref(e.id),
      title: e.data.title,
      description: e.data.description,
      group: 'docs' as const,
      updated: docsUpdated(e.id),
    })),
    ...posts.map((p) => ({
      path: `/blog/${p.id}/`,
      title: p.data.title,
      description: p.data.description,
      group: 'blog' as const,
      updated: gitDate(`src/content/blog/${p.id}.md`),
    })),
  ];
}
