import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';
import { z } from 'astro/zod';

const docs = defineCollection({
  loader: glob({ pattern: '*.md', base: './src/content/docs' }),
  schema: z.object({
    title: z.string(),
    /** The <title> for search results. The heading of the page stays `title`. */
    seoTitle: z.string().max(50).optional(),
    description: z.string(),
    sidebarTitle: z.string().optional(),
    /** Shows the key facts at the end of the page. */
    keyFacts: z.boolean().default(false),
  }),
});

const blog = defineCollection({
  loader: glob({ pattern: '*.md', base: './src/content/blog' }),
  schema: z.object({
    title: z.string(),
    description: z.string(),
    date: z.coerce.date(),
  }),
});

const legal = defineCollection({
  loader: glob({ pattern: '*.md', base: './src/content/legal' }),
  schema: z.object({
    title: z.string(),
    h1: z.string(),
    description: z.string(),
    /** The line in llms.txt. */
    summary: z.string(),
    /** The day of the last edit. */
    updated: z.iso.date(),
  }),
});

export const collections = { docs, blog, legal };
