// The 512 cells of the home page story. One set of cells makes every picture: a QR code, eight
// blocks and one cube. The WebGL stage and the static SVG frames both read this file.

export const COUNT = 512;

/** QR code (version 4, level Q) for https://turmite.com/#2j. It has exactly 512 dark modules. */
const QR_ROWS =
  '1fc939e7f 104a0ac41 17550265d 174f4d95d 17550715d 10511e441 1fd55557f 000b28e00 09548bdb4 062c7528f 1e4379fcb ' +
  '1aa26fb41 044925328 0128524c4 144d968d2 01186f9f8 0064f9b5e 129665a0f 17e725228 10910d4a0 1bcb144cb 10a38f97a ' +
  '0143553ae 040634e07 194643df5 0014b4317 1fc151d58 10499f911 1759291fa 174412775 17493e4f0 105803ac8 1fcc25e8d';
export const QR_SIZE = 33;

export type Vec3 = [number, number, number];

export interface Cells {
  qr: Vec3[];
  blocks: Vec3[];
  cube: Vec3[];
  /** Order in which a fee takes cells from the cube. 0 is the corner nearest to the viewer. */
  feeRank: number[];
  /** Where a taken cell lands, by fee rank. */
  fee: Vec3[];
}

const BLOCK = 4;
export const BLOCKS = 8;
const BLOCK_PITCH = 5.4;

export function makeCells(): Cells {
  const dark: Vec3[] = [];
  QR_ROWS.split(' ').forEach((hex, row) => {
    const bits = BigInt(`0x${hex}`);
    for (let col = 0; col < QR_SIZE; col++) {
      if ((bits >> BigInt(QR_SIZE - 1 - col)) & 1n) dark.push([col - 16, 0, row - 16]);
    }
  });
  if (dark.length !== COUNT) throw new Error(`QR code has ${dark.length} dark cells`);
  // The code is taken apart from left to right, so each group of 64 makes one block.
  dark.sort((a, b) => a[0] - b[0] || a[2] - b[2]);

  const blocks: Vec3[] = [];
  const cube: Vec3[] = [];
  for (let i = 0; i < COUNT; i++) {
    const b = Math.floor(i / 64);
    const k = i % 64;
    const lx = (k % BLOCK) - 1.5;
    const lz = (Math.floor(k / BLOCK) % BLOCK) - 1.5;
    const ly = Math.floor(k / 16);
    blocks.push([(b - (BLOCKS - 1) / 2) * BLOCK_PITCH + lx, ly, lz]);
    cube.push([((b & 1) * 2 - 1) * 2 + lx, (b >> 2) * BLOCK + ly, (((b >> 1) & 1) * 2 - 1) * 2 + lz]);
  }

  const near = cube.map((p, i) => ({ i, d: Math.hypot(3.5 - p[0], 7 - p[1], 3.5 - p[2]) + i * 1e-6 }));
  near.sort((a, b) => a.d - b.d);
  const feeRank = new Array<number>(COUNT);
  const fee = new Array<Vec3>(COUNT);
  near.forEach(({ i }, rank) => {
    feeRank[i] = rank;
    fee[i] = [8.5 + (rank % 2), Math.floor(rank / 4), -8.5 + (Math.floor(rank / 2) % 2)];
  });
  return { qr: dark, blocks, cube, feeRank, fee };
}

/** Orthographic camera. `tilt` 0 looks straight down. Angles in radians. */
export interface View {
  azimuth: number;
  tilt: number;
  /** World units that fit in the smaller side of the stage. */
  span: number;
  /** Height of the point in the center of the stage. */
  center: number;
  /** Shift of the picture on the stage, in stage halves: right and up are positive. */
  shift: [number, number];
  /** Edge length of a cell. 1 closes the gaps. */
  cell: number;
}

const deg = Math.PI / 180;
/** One view per step of the story: hero, checkout, confirmations, webhook, wallet, fee. */
export const VIEWS: View[] = [
  { azimuth: 45 * deg, tilt: 56 * deg, span: 45, center: 0, shift: [0.02, 0], cell: 0.88 },
  { azimuth: 0, tilt: 0, span: 43, center: 0, shift: [0, 0], cell: 0.96 },
  { azimuth: 33 * deg, tilt: 60 * deg, span: 43, center: 2, shift: [0, 0], cell: 0.9 },
  { azimuth: 33 * deg, tilt: 60 * deg, span: 43, center: 2, shift: [0, 0.34], cell: 0.9 },
  { azimuth: 45 * deg, tilt: 60 * deg, span: 19, center: 4, shift: [0, 0], cell: 1 },
  { azimuth: 45 * deg, tilt: 60 * deg, span: 25, center: 4, shift: [-0.2, 0], cell: 0.92 },
];

export const SHADE = { top: '#0a0a0a', x: '#3d3d3d', z: '#6b6b6b' };
export const SHADE_FEE = { top: '#d2d2d2', x: '#b4b4b4', z: '#a0a0a0' };

export interface Faces {
  top: string;
  x: string;
  z: string;
}

const r2 = (n: number) => String(Math.round(n * 100) / 100).replace(/^(-?)0\./, '$1.');

/**
 * Visible faces of `cells` as SVG paths in ground units. A point at height y looks the same as a point
 * on the ground moved along the view, so one matrix (see `groundMatrix`) puts every path on screen.
 * The cells must not hide each other except through shared faces: draw separate bodies separately.
 */
export function faces(cells: Vec3[], view: View): Faces {
  const s = view.cell;
  const h = s / 2;
  const t = Math.tan(view.tilt);
  const ux = t * Math.sin(view.azimuth);
  const uz = t * Math.cos(view.azimuth);
  const key = (p: Vec3) => p.map((n) => n.toFixed(1)).join();
  const taken = new Set(cells.map(key));
  const has = (p: Vec3, dx: number, dy: number, dz: number) => taken.has(key([p[0] + dx, p[1] + dy, p[2] + dz]));
  const out: Faces = { top: '', x: '', z: '' };
  const up = `${r2(-s * ux)} ${r2(-s * uz)}`;
  const down = `${r2(s * ux)} ${r2(s * uz)}`;
  for (const p of cells) {
    const X = p[0] - p[1] * ux;
    const Z = p[2] - p[1] * uz;
    if (!has(p, 0, 1, 0)) out.top += `M${r2(X - h - s * ux)} ${r2(Z - h - s * uz)}h${r2(s)}v${r2(s)}h${r2(-s)}z`;
    if (view.tilt === 0) continue;
    if (!has(p, 1, 0, 0)) out.x += `M${r2(X + h)} ${r2(Z - h)}v${r2(s)}l${up}v${r2(-s)}z`;
    if (!has(p, 0, 0, 1)) out.z += `M${r2(X - h)} ${r2(Z + h)}h${r2(s)}l${up}h${r2(-s)}l${down}z`;
  }
  return out;
}

/** SVG matrix from ground units to screen units (y down), with the view's center at 0,0. */
export function groundMatrix(view: View): string {
  const c = Math.cos(view.azimuth);
  const s = Math.sin(view.azimuth);
  const k = Math.cos(view.tilt);
  const m = [c, k * s, -s, k * c, 0, view.center * Math.sin(view.tilt)];
  return `matrix(${m.map((n) => +n.toFixed(4)).join(' ')})`;
}

/** Bodies in drawing order (far to near) for the static frame of a step. */
export function frameBodies(step: number, cells: Cells, feeCells = 5): { cells: Vec3[]; fee?: boolean }[] {
  if (step < 2) return [{ cells: cells.qr }];
  if (step < 4) return Array.from({ length: BLOCKS }, (_, b) => ({ cells: cells.blocks.slice(b * 64, b * 64 + 64) }));
  if (step === 4) return [{ cells: cells.cube }];
  const kept = cells.cube.filter((_, i) => cells.feeRank[i] >= feeCells);
  const gone = cells.fee.filter((_, i) => cells.feeRank[i] < feeCells);
  return [{ cells: gone, fee: true }, { cells: kept }];
}
