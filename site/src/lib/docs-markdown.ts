// The Markdown copy of a docs page, from its source file. llms-full.txt has the same text.
import type { CollectionEntry } from 'astro:content';
import { stripVerifyText } from './markdown-plugins.mjs';
import { apiMarkdown, loadApi } from './openapi';
import { markdownLinks } from './markdown-href.mjs';
import { keyFacts } from './site';

export function docsMarkdown(entry: CollectionEntry<'docs'>): string {
  let text = `# ${entry.data.title}\n\n> ${entry.data.description}\n\n${stripVerifyText(entry.body ?? '').trim()}\n`;
  if (entry.id === 'api-reference') text += apiMarkdown(loadApi());
  if (entry.data.keyFacts) text += `\n## Key facts\n\n${keyFacts.map((f) => `- ${f.label}: ${f.text}`).join('\n')}\n`;
  return markdownLinks(text);
}
