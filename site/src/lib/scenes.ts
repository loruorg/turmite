// Pictures of what the server does, in the same cube world as the story. Each scene is a function
// of time that returns boxes. The page plays them with WebGL, and the build draws one moment as SVG.

export interface Box {
  /** Centre on the ground, and the height of the base. */
  x: number;
  z: number;
  y: number;
  w: number;
  h: number;
  d: number;
  /** 0 is black, 1 is pale. */
  tone: number;
  /** Faces that another cell of the same body covers. Only the SVG uses it, to stay small. */
  covered?: { top: boolean; x: boolean; z: boolean };
}
export interface Scene {
  /** Length of the loop in seconds. */
  loop: number;
  /** Time of the still picture. */
  still: number;
  /** World units across the picture, and the point in its centre. */
  span: number;
  centre: [number, number, number];
  at(t: number): Box[];
}

const deg = Math.PI / 180;
const AZIMUTH = 32 * deg;
const TILT = 58 * deg;
export const ASPECT = 2;
const [CA, SA, CT, ST] = [Math.cos(AZIMUTH), Math.sin(AZIMUTH), Math.cos(TILT), Math.sin(TILT)];
export const AXES = { right: [CA, 0, -SA], up: [-CT * SA, ST, -CT * CA], toCamera: [ST * SA, CT, ST * CA] } as const;

const clamp = (n: number) => Math.min(1, Math.max(0, n));
const ease = (t: number) => {
  const c = clamp(t);
  return c * c * c * (c * (c * 6 - 15) + 10);
};
/** Eased progress between two times. */
const span = (t: number, from: number, to: number) => ease((t - from) / (to - from));
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;

/** A body of n x m x n cells. `size` below 1 makes every cell smaller: bodies come and go that way. */
function body(out: Box[], x: number, y: number, z: number, n: number, m: number, tone = 0, size = 1) {
  if (size <= 0.02) return;
  const s = 0.9 * size;
  for (let i = 0; i < n; i++)
    for (let k = 0; k < n; k++)
      for (let j = 0; j < m; j++) {
        // The inside of a body is never seen.
        if (size === 1 && i < n - 1 && k < n - 1 && j < m - 1) continue;
        out.push({ x: x + i - (n - 1) / 2, y: y + j, z: z + k - (n - 1) / 2, w: s, h: s, d: s, tone, covered: size === 1 ? { top: j < m - 1, x: i < n - 1, z: k < n - 1 } : undefined });
      }
}

// Nodes: three lanes bring blocks. The first lane stops, and the gate goes to the second.
const LANES = [-8, 0, 8];
const nodes: Scene = {
  loop: 13,
  still: 7,
  span: 53,
  centre: [0, 1.5, 0],
  at(t) {
    const out: Box[] = [];
    const move = span(t, 4.2, 5.2) - span(t, 11, 12);
    const gateZ = lerp(LANES[0], LANES[1], move);
    const speed = 4.5;
    const pitch = 6.5;
    // The first lane stands still from 2.6 s to 10 s.
    const flow = [t < 2.6 ? t : t < 10 ? 2.6 : t - 7.4, t, t];
    const wrap = [(13 - 7.4) * speed, 13 * speed, 13 * speed];
    LANES.forEach((z, lane) => {
      const failed = lane === 0 ? span(t, 2.6, 3) - span(t, 9.8, 10.2) : 0;
      const read = 1 - clamp(Math.abs(gateZ - z) / 4);
      // Whole blocks per loop, so that the last frame meets the first.
      const rate = (Math.round(wrap[lane] / pitch) * pitch) / wrap[lane];
      const shift = (flow[lane] * speed * rate) % pitch;
      for (let k = -1; k < 6; k++) {
        const x = -27 + shift + k * pitch;
        const passed = x > 9 ? 1 - clamp((x - 9) / 6) : 1;
        if (x > 9 && read < 0.9) continue;
        body(out, x, 0, z, 3, 3, Math.max(failed, 0.62 * (1 - read)), Math.min(passed, clamp((x + 30) / 4)));
      }
    });
    // The gate, and the mark of Turmite behind it.
    for (const side of [-1, 1]) out.push({ x: 9, y: 0, z: gateZ + side * 2.9, w: 1.2, h: 6, d: 1.2, tone: 0 });
    out.push({ x: 9, y: 6, z: gateZ, w: 1.2, h: 1.2, d: 7, tone: 0 });
    for (const [i, j] of [[0, 2], [1, 2], [2, 2], [1, 1], [1, 0]])
      out.push({ x: 23, y: j * 3, z: lerp(-1, 3, 0.5) + (1 - i) * 3, w: 2.7, h: 2.7, d: 2.7, tone: 0 });
    return out;
  },
};

// Payouts: small ones pass. A large one stops at two walls, and two codes lift them.
export const WALLS = [3, 8];
const payouts: Scene = {
  loop: 12,
  still: 4.4,
  span: 50,
  centre: [2, 2.4, 0],
  at(t) {
    const out: Box[] = [];
    // Start time, size and lane. None is at the walls while they are down.
    const small: [number, number, number][] = [[-1.2, 1, 2], [-0.6, 2, -2], [0, 1, -0.5], [0.5, 2, 2], [8.4, 2, -2], [8.9, 1, 1], [9.6, 1, -1], [10.2, 2, 2]];
    for (const [start, n, z] of small) {
      const p = (((t - start) % 12) + 12) % 12 / 2.6;
      if (p <= 0 || p >= 1) continue;
      const x = lerp(-26, 30, p);
      body(out, x, 0, z, n, n, 0, Math.min(1, clamp((x + 26) / 4), clamp((30 - x) / 4)));
    }
    const x = lerp(-26, -4.5, span(t, 1.8, 3.6)) + span(t, 7.6, 9.8) * 34;
    if (t > 1.8 && t < 9.8) body(out, x, 0, 0, 5, 5, 0, Math.min(1, clamp((x + 26) / 5), clamp((29 - x) / 5)));
    const down = span(t, 2.6, 3.4);
    const open = [span(t, 5, 5.8), span(t, 6.4, 7.2)];
    WALLS.forEach((wx, i) => {
      const drop = down - open[i];
      if (drop > 0.01) out.push({ x: wx, y: lerp(12, 0, drop), z: 0, w: 1.1, h: 8.5 * Math.min(1, drop * 3), d: 9, tone: 0 });
      const lit = span(t, 4.6 + i * 1.4, 4.9 + i * 1.4) - span(t, 10.4, 11);
      out.push({ x: wx, y: 0, z: 8, w: 2.4, h: 0.6 + lit * 0.8, d: 2.4, tone: 1 - lit });
    });
    return out;
  },
};

// Exchange: coins with different patterns go in, one kind comes out and builds the wallet cube.
const PATTERNS = ['101010101', '111101111', '010111010', '110011110', '100111001'];
const swap: Scene = {
  loop: 12,
  still: 6.3,
  span: 54,
  centre: [1, 2, 0],
  at(t) {
    const out: Box[] = [];
    for (let i = 0; i < 16; i++) {
      const start = i * 0.5;
      const lane = [-8, 5, -3, 9, 1, -6][i % 6];
      const p = span(t, start, start + 1.9);
      if (t > start && p < 0.985) {
        const x = lerp(-28, 0, p);
        const z = lerp(lane, 0, span(t, start + 0.5, start + 1.6));
        const size = clamp((x + 28) / 4);
        [...PATTERNS[i % PATTERNS.length]].forEach((c, k) => {
          if (c === '1' && size > 0.02)
            out.push({ x: x + (k % 3) * 1.1 - 1.1, y: 0, z: z + Math.floor(k / 3) * 1.1 - 1.1, w: size, h: size, d: size, tone: 0 });
        });
      }
      const q = t - start - 2;
      if (q > 0) {
        const gone = 1 - span(t, 11.2, 11.9);
        const layer = Math.floor(i / 4);
        const tx = 20 + (i % 2) * 2;
        const tz = -1 + (Math.floor(i / 2) % 2) * 2;
        const lift = span(q, 0.3, 0.8) * (1 - span(q, 0.9, 1.4));
        const y = Math.max(layer * span(q, 0.5, 1), layer + lift * 2.5 * (q > 0.9 ? 1 : 0), lift * (layer + 2.5));
        body(out, lerp(2, tx, span(q, 0, 1)), q > 1.4 ? layer : y, lerp(0, tz, span(q, 0.4, 1)), 2, 1, 0, gone);
      }
    }
    out.push({ x: 0, y: 0, z: 0, w: 4, h: 8, d: 8, tone: 0 });
    return out;
  },
};

// Shops: three shops share one server, and the coins of each go to its own wallet.
const shops: Scene = {
  loop: 12,
  still: 7.4,
  span: 56,
  centre: [0, 1.5, 0],
  at(t) {
    const out: Box[] = [];
    const tones = [0, 0.5, 1];
    LANES.forEach((z, lane) => {
      const tone = tones[lane];
      // The shop: a house with a roof slab.
      out.push({ x: -21, y: 0, z, w: 4.4, h: 3.4, d: 4.4, tone });
      out.push({ x: -21, y: 3.6, z, w: 5.4, h: 0.9, d: 5.4, tone });
      const every = [0.8, 1.2, 1.6][lane];
      const count = [12, 8, 6][lane];
      for (let i = 0; i < count; i++) {
        const age = t - i * every;
        if (age <= 0) continue;
        const p = clamp(age / 2.6);
        const slot: [number, number, number] = [18 + (i % 2) * 2.1, Math.floor(i / 4) * 2.1, z - 1 + (Math.floor(i / 2) % 2) * 2.1];
        const gone = 1 - span(t, 11.3, 11.9);
        const size = 1.9 * gone;
        if (size < 0.05) continue;
        // Straight through the server, then to the place in the stack.
        const x = lerp(-18, 14, p);
        const settle = span(age, 2.6, 3.2);
        const hop = Math.sin(Math.PI * settle) * 1.6;
        out.push({ x: lerp(x, slot[0], settle), y: lerp(0, slot[1], span(age, 2.6, 2.95)) + hop, z: lerp(z, slot[2], settle), w: size, h: size, d: size, tone });
      }
    });
    out.push({ x: -2, y: 0, z: 0, w: 4, h: 7, d: 22, tone: 0 });
    return out;
  },
};

export const scenes = { nodes, payouts, swap, shops };
export type SceneName = keyof typeof scenes;

/** Shades of the faces: top, +x, +z. Black, then pale. */
export const INK = [0.04, 0.24, 0.42];
export const PALE = [0.86, 0.76, 0.69];

const dot = (a: readonly number[], x: number, y: number, z: number) => a[0] * x + a[1] * y + a[2] * z;

/** Position in the picture, in percent from the left and the top. */
export function project(scene: Scene, x: number, y: number, z: number): [number, number] {
  const [cx, cy, cz] = scene.centre;
  const u = dot(AXES.right, x - cx, y - cy, z - cz) / scene.span;
  const v = (dot(AXES.up, x - cx, y - cy, z - cz) / scene.span) * ASPECT;
  return [50 + u * 100, 50 - v * 100];
}

/** One moment as SVG paths, far to near, in a box of 2000 x 1000. */
export function paths(scene: Scene, t: number): { d: string; fill: string }[] {
  const boxes = scene
    .at(t)
    .map((b) => ({ b, depth: dot(AXES.toCamera, b.x, b.y + b.h / 2, b.z) }))
    .sort((a, b) => a.depth - b.depth);
  const out: { d: string; fill: string }[] = [];
  const quad = (tone: number, face: number, points: [number, number, number][]) => {
    const c = Math.round(lerp(INK[face], PALE[face], tone) * 255)
      .toString(16)
      .padStart(2, '0');
    const at = points.map(([x, y, z]) => {
      const [left, top] = project(scene, x, y, z);
      return [Math.round(left * 20), Math.round(top * 10)];
    });
    const d = `M${at[0].join(' ')}${at.slice(1).map((p, i) => `l${p[0] - at[i][0]} ${p[1] - at[i][1]}`).join('')}z`;
    const fill = `#${c}${c}${c}`;
    const last = out.at(-1);
    if (last?.fill === fill) last.d += d;
    else out.push({ d, fill });
  };
  // Boxes at the same depth do not hide each other: draw their faces shade by shade.
  for (let i = 0; i < boxes.length; ) {
    let j = i;
    while (j < boxes.length && boxes[j].depth - boxes[i].depth < 1e-6) j++;
    const group = boxes.slice(i, j).map(({ b }) => b);
    i = j;
    for (const face of ['x', 'z', 'top'] as const) {
      for (const b of group) {
        if (b.covered?.[face]) continue;
        const [x0, x1, y0, y1, z0, z1] = [b.x - b.w / 2, b.x + b.w / 2, b.y, b.y + b.h, b.z - b.d / 2, b.z + b.d / 2];
        if (face === 'x') quad(b.tone, 1, [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]]);
        else if (face === 'z') quad(b.tone, 2, [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]]);
        else quad(b.tone, 0, [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]]);
      }
    }
  }
  return out;
}
