// The checkout theme on the website: the same colour rules as crates/turmite/src/theme.rs.
// scripts/check-theme.ts compares both.
import presetFile from '../../../crates/turmite/assets/themes.json' with { type: 'json' };

export interface Palette {
  page: string;
  card: string;
  text: string;
  accent: string;
}

export interface Theme {
  mode: string;
  light: Palette;
  dark: Palette;
  radius: number;
  button: string;
  card: string;
  background: string;
  font: string;
  logo: string;
  logo_size: string;
  align: string;
  qr_accent: boolean;
  credit: boolean;
}

export interface Preset {
  id: string;
  name: string;
  theme: Theme;
}

export const presets: Preset[] = presetFile;

type Rgb = [number, number, number];

const BLACK: Rgb = [10, 10, 10];
const WHITE: Rgb = [255, 255, 255];
const rgb = (hex: string): Rgb => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16)) as Rgb;
const hex = (c: Rgb) => `#${c.map((v) => v.toString(16).padStart(2, '0')).join('')}`;

function luminance(c: Rgb) {
  const [r, g, b] = c.map((v) => {
    const s = v / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: Rgb, b: Rgb) {
  const [x, y] = [luminance(a), luminance(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

const mix = (a: Rgb, b: Rgb, t: number) => a.map((v, i) => Math.round(v + (b[i] - v) * t)) as Rgb;

/** The nearest step from `c` toward `goal` that has the contrast `min` on `ground`. */
function until(c: Rgb, goal: Rgb, ground: Rgb, min: number) {
  for (let i = 0; i <= 20; i++) {
    const step = mix(c, goal, i * 0.05);
    if (contrast(step, ground) >= min) return step;
  }
  return goal;
}

const isDark = (c: Rgb) => luminance(c) < 0.18;

/** Every colour of the checkout style sheet for a palette. */
export function tokens(p: Palette): Record<string, string> {
  const [page, card, text] = [rgb(p.page), rgb(p.card), rgb(p.text)];
  const shade = (t: number) => mix(card, text, t);
  const accent = until(rgb(p.accent), text, card, 1.3);
  const [ok, bad]: Rgb[] = isDark(card)
    ? [
        [0x3f, 0xc7, 0x7a],
        [0xff, 0x6a, 0x5c],
      ]
    : [
        [0x0b, 0x7a, 0x36],
        [0xc4, 0x2b, 0x1c],
      ];
  const all: Record<string, Rgb> = {
    bg: page,
    card,
    fg: text,
    'fg-2': shade(0.8),
    muted: until(until(shade(0.62), text, card, 4.5), text, page, 4.5),
    faint: shade(0.48),
    line: shade(0.09),
    'line-2': shade(0.15),
    cell: shade(0.1),
    well: shade(0.03),
    'well-2': shade(0.065),
    ok: until(ok, text, card, 4.5),
    'ok-bg': mix(card, ok, 0.1),
    bad: until(bad, text, card, 4.5),
    'bad-bg': mix(card, bad, 0.1),
    accent,
    'accent-fg': contrast(accent, WHITE) >= contrast(accent, BLACK) ? WHITE : BLACK,
    mark: until(accent, text, card, 3),
  };
  return Object.fromEntries(Object.entries(all).map(([k, v]) => [k, hex(v)]));
}

/** Where the text of a palette is too hard to read, or an empty string. The dashboard refuses such a theme. */
export function problem(p: Palette): '' | 'card' | 'page' {
  if (contrast(rgb(p.text), rgb(p.card)) < 4.5) return 'card';
  return contrast(rgb(p.text), rgb(p.page)) < 4.5 ? 'page' : '';
}

/** The custom properties of a theme with one of its palettes. */
export function properties(t: Theme, scheme: 'light' | 'dark'): Record<string, string> {
  const palette = t[scheme];
  const square = t.radius < 8;
  return {
    ...tokens(palette),
    radius: `${t.radius}px`,
    'r-btn': t.button === 'pill' ? '999px' : `${(t.radius * 2) / 3}px`,
    'r-chip': square ? `${t.radius}px` : '999px',
    'r-coin': square ? `${t.radius}px` : '50%',
    qr: t.qr_accent ? hex(until(rgb(t.light.accent), BLACK, WHITE, 7)) : '#0a0a0a',
  };
}

/** The attributes of the checkout page, as in Theme::attributes. */
export const attributes = (t: Theme): Record<string, string> => ({
  'data-card': t.card,
  'data-bg': t.background,
  'data-font': t.font,
  'data-logo': t.logo,
  'data-logo-size': t.logo_size,
  'data-align': t.align,
});
