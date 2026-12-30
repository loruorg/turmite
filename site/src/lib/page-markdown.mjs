// The Markdown copy of a page, made from the <main> of its built HTML. So a page and its copy always say the same.
import rehypeParse from 'rehype-parse';
import rehypeRemark from 'rehype-remark';
import remarkGfm from 'remark-gfm';
import remarkStringify from 'remark-stringify';
import { unified } from 'unified';
import { markdownLink } from './markdown-href.mjs';

const SKIP = new Set(['script', 'style', 'svg', 'canvas', 'button', 'form', 'fieldset', 'label', 'nav', 'dialog', 'template', 'iframe', 'img', 'del']);
const isElement = (node, name) => node.type === 'element' && (!name || node.tagName === name);
const classes = (node) => [node.properties?.className ?? []].flat();

/** Removes what only a person at a screen needs. `data-md-skip` marks more of it in a page. */
function prune(node) {
  node.children = (node.children ?? []).filter((child) => {
    if (!isElement(child)) return true;
    const p = child.properties;
    return !SKIP.has(child.tagName) && !p.hidden && p.ariaHidden !== 'true' && p.dataMdSkip === undefined && !classes(child).includes('dates');
  });
  for (const child of node.children) prune(child);
}

function find(node, test) {
  if (isElement(node) && test(node)) return node;
  for (const child of node.children ?? []) {
    const found = find(child, test);
    if (found) return found;
  }
  return undefined;
}

const heading = (state, node) => ({ type: 'heading', depth: 3, children: state.all(node).flatMap((c) => c.children ?? [c]) });

const handlers = {
  /** Questions become headings. Another list of terms becomes a list of "term: text". */
  dl(state, node) {
    const parts = [];
    const walk = (n) => {
      for (const c of n.children) if (isElement(c, 'dt') || isElement(c, 'dd')) parts.push(c);
        else if (isElement(c)) walk(c);
    };
    walk(node);
    if (classes(node).includes('faq')) return parts.flatMap((c) => (c.tagName === 'dt' ? heading(state, c) : state.toFlow(state.all(c))));
    const items = [];
    for (const c of parts) {
      const text = state.all(c).flatMap((x) => (x.type === 'paragraph' ? x.children : [x]));
      if (c.tagName === 'dt') items.push({ type: 'listItem', spread: false, children: [{ type: 'paragraph', children: text }] });
      else items.at(-1)?.children[0].children.push({ type: 'text', value: ': ' }, ...text);
    }
    return { type: 'list', ordered: false, spread: false, children: items };
  },
  details: (state, node) => state.toFlow(state.all(node)),
  summary: heading,
  a(state, node) {
    const href = String(node.properties.href ?? '');
    return { type: 'link', url: markdownLink(href), children: state.all(node) };
  },
};

/** Shiki puts the language on <pre>. The Markdown writer looks for it on <code>. */
function codeLanguages(node) {
  if (isElement(node, 'pre') && node.properties.dataLanguage) {
    const code = find(node, (n) => n.tagName === 'code');
    if (code) code.properties.className = [`language-${node.properties.dataLanguage}`];
  }
  for (const child of node.children ?? []) codeLanguages(child);
}

/** Links that stand next to each other, as buttons do, become a list. */
function linkRows(node) {
  const inside = (node.children ?? []).filter((c) => isElement(c) || c.value?.trim());
  if (isElement(node) && ['div', 'p'].includes(node.tagName) && inside.length > 1 && inside.every((c) => isElement(c, 'a'))) {
    node.tagName = 'ul';
    node.children = inside.map((a) => ({ type: 'element', tagName: 'li', properties: {}, children: [a] }));
  } else for (const child of node.children ?? []) linkRows(child);
}

const parser = unified().use(rehypeParse);
const writer = unified()
  .use(rehypeRemark, { handlers })
  .use(remarkGfm, { tablePipeAlign: false })
  .use(remarkStringify, { bullet: '-', rule: '-', emphasis: '_' });

export function pageMarkdown(html) {
  const main = find(parser.parse(html), (n) => n.tagName === 'main');
  if (!main) throw new Error('The page has no <main>.');
  prune(main);
  codeLanguages(main);
  linkRows(main);
  const text = writer.stringify(writer.runSync({ type: 'root', children: main.children }));
  // The writer escapes these so that they do not become links. They read better as they are.
  return `${text.replace(/\\([:@])/g, '$1').trim()}\n`;
}
