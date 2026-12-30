// The addresses of the Markdown copies of the pages. The site and the Worker use them.
const SITE = 'https://turmite.com';

/** The address of the Markdown copy of a page: /about/ is /about.md. */
export function markdownHref(path) {
  if (path === '/' || path === '/docs/') return `${path}index.md`;
  return `${path.replace(/\/$/, '')}.md`;
}

/** A link in a Markdown copy: absolute, and to the Markdown copy when it goes to a page of this site. */
export function markdownLink(href) {
  const [, path, rest] = href.match(/^([^?#]*)(.*)$/);
  if (path === '') return href;
  if (!path.startsWith('/') || path.startsWith('//')) return href;
  return SITE + (path.endsWith('/') ? markdownHref(path) : path) + rest;
}

/** The links of a Markdown source, as in the copies. */
export function markdownLinks(text) {
  return text.replace(/\]\((\/[^)\s]*)\)/g, (_, href) => `](${markdownLink(href)})`);
}
