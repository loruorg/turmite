// The real pages that are closest to a path that does not exist.

export interface PageEntry {
  path: string;
  title: string;
  description: string;
}

/** Words that say nothing about the subject of a page. */
const NOISE = new Set(['docs', 'doc', 'documentation', 'guide', 'guides', 'en', 'latest', 'index', 'html', 'php', 'md', 'mdx', 'txt', 'the', 'a', 'to', 'and', 'of', 'for', 'your']);

const words = (text: string): string[] =>
  text
    .toLowerCase()
    .split(/[^a-z0-9]+/)
    .filter((w) => w.length > 1 && !NOISE.has(w));

const pairs = (word: string): Set<string> => {
  const padded = `^${word}$`;
  return new Set(Array.from({ length: padded.length - 1 }, (_, i) => padded.slice(i, i + 2)));
};

/** 1 for the same word, less for words that share fewer pairs of letters (Dice coefficient). */
function likeness(a: string, b: string): number {
  if (a === b) return 1;
  const [x, y] = [pairs(a), pairs(b)];
  const shared = [...x].filter((p) => y.has(p)).length;
  return (2 * shared) / (x.size + y.size);
}

const best = (word: string, among: string[]): number => among.reduce((top, w) => Math.max(top, likeness(word, w)), 0);

/** At most `limit` pages, the closest first. A page with nothing in common is not in the list. */
export function closest(path: string, pages: PageEntry[], limit = 10): PageEntry[] {
  const asked = words(path);
  if (asked.length === 0) return [];
  return pages
    .map((page) => {
      const slug = words(page.path);
      const text = words(`${page.title} ${page.description}`);
      const score = asked.reduce((sum, w) => {
        const inSlug = best(w, slug);
        const inText = best(w, text);
        return sum + Math.max(inSlug >= 0.5 ? inSlug : 0, inText >= 0.8 ? inText * 0.6 : 0);
      }, 0);
      // Of two pages with the same words, the one with fewer other words is closer.
      return { page, score: score / asked.length - slug.length * 0.01 };
    })
    .filter((r) => r.score > 0.2)
    .sort((a, b) => b.score - a.score)
    .slice(0, limit)
    .map((r) => r.page);
}
