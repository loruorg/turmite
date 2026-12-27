// Repaints a section cell by cell: cells in the next colours grow over the section, the page changes under
// them, and they leave in the same order.
import type { Palette } from '../lib/theme';

const CELL = 44;
const GROW = 190;
const SPREAD = 420;

let stop: (() => void) | undefined;

export function wipe(canvas: HTMLCanvasElement, next: Palette, from: { x: number; y: number } | undefined, swap: () => void) {
  stop?.();
  const box = canvas.getBoundingClientRect();
  const ctx = canvas.getContext('2d')!;
  canvas.width = box.width;
  canvas.height = box.height;
  const at = from ?? { x: box.width * 0.72, y: Math.min(box.height, -box.top + innerHeight * 0.4) };
  // Only the rows on the screen.
  const top = Math.max(0, Math.floor(-box.top / CELL) - 1);
  const bottom = Math.min(Math.ceil(box.height / CELL), Math.ceil((innerHeight - box.top) / CELL) + 1);
  const cells: { x: number; y: number; delay: number; edge: boolean }[] = [];
  let far = 1;
  for (let j = top; j < bottom; j++)
    for (let i = 0; i * CELL < box.width; i++) {
      const [x, y] = [i * CELL, j * CELL];
      const d = Math.hypot(x + CELL / 2 - at.x, y + CELL / 2 - at.y);
      far = Math.max(far, d);
      cells.push({ x, y, delay: d, edge: Math.random() < 0.16 });
    }
  for (const c of cells) c.delay = (c.delay / far) * SPREAD * (0.82 + Math.random() * 0.18);

  let frame = 0;
  let swapped = false;
  const start = performance.now();
  const half = SPREAD + GROW;
  const change = () => {
    if (!swapped) swap();
    swapped = true;
  };
  const ease = (t: number) => 1 - (1 - t) ** 3;
  const draw = (now: number) => {
    const t = now - start;
    if (t >= half) change();
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    for (const c of cells) {
      const grow = Math.min(1, Math.max(0, (t - c.delay) / GROW));
      const leave = Math.min(1, Math.max(0, (t - half - c.delay) / GROW));
      const size = CELL * (leave ? 1 - ease(leave) : ease(grow));
      if (size < 0.5) continue;
      ctx.fillStyle = c.edge && (grow < 1 || leave) ? next.accent : next.page;
      const inset = (CELL - size) / 2;
      ctx.fillRect(c.x + inset, c.y + inset, size + 0.5, size + 0.5);
    }
    if (t < half * 2) frame = requestAnimationFrame(draw);
    else canvas.width = canvas.height = 0;
  };
  frame = requestAnimationFrame(draw);
  // A second change during the first one: finish the first at once.
  stop = () => {
    cancelAnimationFrame(frame);
    canvas.width = canvas.height = 0;
    change();
  };
}
