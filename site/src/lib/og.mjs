// The brand drawing shared by scripts/brand.mjs and the social image of each page (src/pages/og).
import fs from 'node:fs';
import path from 'node:path';
import * as fontkit from 'fontkit';
import wawoff2 from 'wawoff2';
import { Resvg } from '@resvg/resvg-js';

// The mark: a 3 x 3 grid, cell 4, gap 1. Black cells form a T. The last cell is the turmite head.
const CELL = 4;
const GAP = 1;
const P = CELL + GAP;
export const MARK_SIZE = 3 * CELL + 2 * GAP; // 14

export function n(v) {
  return Number(v.toFixed(3)).toString();
}

export function markPath(ox = 0, oy = 0, s = 1) {
  const sq = (cx, cy) => {
    const c = CELL * s;
    return `M${n(ox + cx * P * s)} ${n(oy + cy * P * s)}h${n(c)}v${n(c)}h${n(-c)}z`;
  };
  const c = CELL * s;
  const r = c / 2;
  const head = `M${n(ox + P * s)} ${n(oy + 2 * P * s)}h${n(c)}v${n(r)}a${n(r)} ${n(r)} 0 0 1 ${n(-c)} 0z`;
  return sq(0, 0) + sq(1, 0) + sq(2, 0) + sq(1, 1) + head;
}

const font = async (name) =>
  fontkit.create(Buffer.from(await wawoff2.decompress(fs.readFileSync(path.resolve(process.cwd(), 'scripts/fonts', name)))));
const inter = await font('inter-latin-wght-normal.woff2');
/** Inter with its optical size axis, for large text. */
const interDisplay = await font('inter-latin-opsz-normal.woff2');

/** Text as an outline, with its width and heights. */
export function textPath(str, { weight = 600, size = 100, x = 0, y = 0, tracking = 0, display = false } = {}) {
  const f = display ? interDisplay.getVariation({ wght: weight, opsz: 32 }) : inter.getVariation({ wght: weight });
  const scale = size / f.unitsPerEm;
  const run = f.layout(str);
  let cx = 0;
  let d = '';
  run.glyphs.forEach((g, i) => {
    const pos = run.positions[i];
    d += g.path.scale(scale, -scale).translate(x + (cx + pos.xOffset) * scale, y).toSVG();
    cx += pos.xAdvance + tracking * f.unitsPerEm;
  });
  return { d, width: (cx - tracking * f.unitsPerEm) * scale, capHeight: f.capHeight * scale };
}

export function png(svg, width, background) {
  // All text is outlines, so the renderer does not need to scan the system fonts.
  return new Resvg(svg, { fitTo: { mode: 'width', value: width }, background, font: { loadSystemFonts: false } }).render().asPng();
}

function wrap(text, options, max) {
  const lines = [];
  for (const word of text.split(' ')) {
    const next = lines.length ? `${lines.at(-1)} ${word}` : word;
    if (lines.length && textPath(next, options).width <= max) lines[lines.length - 1] = next;
    else lines.push(word);
  }
  return lines;
}

/** 1200 x 630: the wordmark, the title of the page and the domain. */
export function titleImage(title) {
  const W = 1200, H = 630, M = 80;
  const cap = 44 * (1490 / 2048);
  const wordmark = textPath('turmite', { size: 44, x: M + cap * 1.34, y: M + cap, tracking: -0.025 });
  const size = title.length > 48 ? 72 : 88;
  const lines = wrap(title, { size, weight: 640, display: true }, W - 2 * M);
  const leading = size * 1.14;
  const first = H - M - 72 - leading * (lines.length - 1);
  const text = lines.map((line, i) => textPath(line, { size, weight: 640, display: true, x: M, y: first + i * leading }).d).join('');
  const url = textPath('turmite.com', { size: 28, weight: 500, x: M, y: H - M + 8 });
  return png(
    `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}"><rect width="${W}" height="${H}" fill="#fff"/><path d="${markPath(M, M, cap / MARK_SIZE)}${wordmark.d}${text}"/><path fill="#595959" d="${url.d}"/></svg>`,
    W,
    '#fff',
  );
}
