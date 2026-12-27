// The 3D stage of the home page: 512 instanced cells in plain WebGL2. All motion runs in the vertex
// shader. The page only sets a position in the story (0 to 5), the fee and the pointer.
import { COUNT, SHADE, SHADE_FEE, VIEWS, makeCells, type View } from '../lib/cells';
import { CUBE_VERTICES, attribute, cubeMesh, link } from './gl';

const VERT = `#version 300 es
precision highp float;
in vec3 corner;
in vec3 normal;
in vec4 qr;      // xyz, order of the first move
in vec4 block;   // xyz, block index / 8
in vec4 cube;    // xyz, fee rank
in vec3 fee;
uniform float build;   // QR code -> blocks
uniform float close;   // blocks -> cube
uniform float taken;   // cells that the fee takes
uniform float ripple;
uniform float time;
uniform vec3 pointer;  // ground x, z, strength
uniform float cell;
uniform vec3 right;
uniform vec3 up;
uniform vec3 toCamera;
uniform vec4 frame;    // scale x, y, shift x, y
uniform float centre;
flat out vec3 shade;
uniform vec3 shades[6];

float ease(float t) { t = clamp(t, 0.0, 1.0); return t * t * t * (t * (t * 6.0 - 15.0) + 10.0); }

// Cells move as on a grid: up, along x, along z, down.
vec3 walk(vec3 a, vec3 b, float t, float lift) {
  float top = max(a.y, b.y) + lift;
  float y = mix(a.y, top, ease(t / 0.3));
  y = mix(y, b.y, ease((t - 0.68) / 0.32));
  return vec3(mix(a.x, b.x, ease((t - 0.12) / 0.46)), y, mix(a.z, b.z, ease((t - 0.34) / 0.46)));
}

void main() {
  float t1 = clamp((build * 1.42 - qr.w) / 0.42, 0.0, 1.0);
  vec3 p = walk(qr.xyz, block.xyz, t1, 3.0 + 6.0 * fract(qr.w * 37.0));

  float t2 = clamp((close * 1.5 - block.w) / 0.62, 0.0, 1.0);
  p = mix(p, walk(block.xyz, cube.xyz, t2, 1.2 + 3.0 * block.w), step(0.0001, t2));

  float t3 = clamp(taken - cube.w, 0.0, 1.0);
  p = mix(p, walk(cube.xyz, fee, t3, 2.0), step(0.0001, t3));

  float still = (1.0 - t1) * ripple;
  p.y += still * (0.75 * sin((p.x + p.z) * 0.2 - time * 1.1) + 0.35 * sin(p.x * 0.31 - p.z * 0.17 + time * 0.7));
  float d = distance(p.xz, pointer.xy);
  p.y += (1.0 - t1) * pointer.z * 3.2 * exp(-d * d / 26.0);

  vec3 w = p + vec3(corner.x, corner.y + 0.5, corner.z) * cell;
  w.y -= centre;
  gl_Position = vec4(dot(w, right) * frame.x + frame.z, dot(w, up) * frame.y + frame.w, -dot(w, toCamera) * 0.008, 1.0);

  int face = normal.y > 0.5 ? 0 : normal.x > 0.5 ? 1 : 2;
  shade = mix(shades[face], shades[face + 3], smoothstep(0.0, 0.5, t3));
}`;

const FRAG = `#version 300 es
precision mediump float;
flat in vec3 shade;
out vec4 color;
void main() { color = vec4(shade, 1.0); }`;

const clamp = (n: number, a: number, b: number) => Math.min(b, Math.max(a, n));
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
const rgb = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);

export interface Stage {
  /** Position in the story: 0 hero, 1 checkout, 2 confirmations, 3 webhook, 4 wallet, 5 fee. */
  seek(position: number): void;
  setFee(cells: number): void;
  setActive(on: boolean): void;
}

/** Confirmed blocks at a position of the story. */
export function blocksAt(position: number): number {
  const build = clamp(position - 1, 0, 1);
  return clamp(Math.floor((build * 1.42 - 0.42) * 8 + 0.02), 0, 8);
}

export function createStage(canvas: HTMLCanvasElement, onFrame: (position: number) => void): Stage | null {
  const gl = canvas.getContext('webgl2', { antialias: true, alpha: true, powerPreference: 'low-power' });
  if (!gl) return null;

  const program = link(gl, VERT, FRAG);
  if (!program) return null;
  cubeMesh(gl, program);

  const cells = makeCells();
  const data = new Float32Array(COUNT * 15);
  for (let i = 0; i < COUNT; i++) {
    data.set([...cells.qr[i], i / COUNT, ...cells.blocks[i], Math.floor(i / 64) / 8, ...cells.cube[i], cells.feeRank[i], ...cells.fee[i]], i * 15);
  }

  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
  attribute(gl, program, 'qr', 4, 15, 0, 1);
  attribute(gl, program, 'block', 4, 15, 4, 1);
  attribute(gl, program, 'cube', 4, 15, 8, 1);
  attribute(gl, program, 'fee', 3, 15, 12, 1);

  const u = (name: string) => gl.getUniformLocation(program, name);
  const at = {
    build: u('build'), close: u('close'), taken: u('taken'), ripple: u('ripple'), time: u('time'), pointer: u('pointer'),
    cell: u('cell'), right: u('right'), up: u('up'), toCamera: u('toCamera'), frame: u('frame'), centre: u('centre'),
  };
  gl.uniform3fv(u('shades'), [SHADE.top, SHADE.x, SHADE.z, SHADE_FEE.top, SHADE_FEE.x, SHADE_FEE.z].flatMap(rgb));
  gl.enable(gl.DEPTH_TEST);
  gl.clearColor(0, 0, 0, 0);

  let target = 0;
  let position = 0;
  let feeTarget = 0;
  let feeNow = 0;
  let active = false;
  let raf = 0;
  let last = 0;
  let time = 0;
  let ripple = 0;
  let width = 0;
  let height = 0;
  let view: View = VIEWS[0];
  const pointer = { x: 0, z: 0, on: 0, strength: 0 };

  const viewAt = (p: number): View => {
    const i = clamp(Math.floor(p), 0, VIEWS.length - 2);
    const f = clamp(p - i, 0, 1);
    const a = VIEWS[i];
    const b = VIEWS[i + 1];
    // Zoom by ratio, so that it looks even.
    return {
      azimuth: lerp(a.azimuth, b.azimuth, f),
      tilt: lerp(a.tilt, b.tilt, f),
      span: a.span * Math.pow(b.span / a.span, f),
      centre: lerp(a.centre, b.centre, f),
      shift: [lerp(a.shift[0], b.shift[0], f), lerp(a.shift[1], b.shift[1], f)],
      cell: lerp(a.cell, b.cell, f * f * f),
    };
  };

  const draw = () => {
    view = viewAt(position);
    // The cube turns a little while it stands, so that it reads as a solid body.
    const turn = Math.sin(time * 0.35) * 0.16 * clamp(position - 3.6, 0, 1) * clamp(5.2 - position, 0, 1);
    const az = view.azimuth + turn;
    const [ca, sa, ct, st] = [Math.cos(az), Math.sin(az), Math.cos(view.tilt), Math.sin(view.tilt)];
    const unit = (2 * Math.min(width, height)) / view.span;
    gl.uniform1f(at.build, clamp(position - 1, 0, 1));
    gl.uniform1f(at.close, clamp(position - 3, 0, 1));
    gl.uniform1f(at.taken, feeNow);
    gl.uniform1f(at.ripple, ripple * clamp(1 - position * 1.6, 0, 1));
    gl.uniform1f(at.time, time);
    gl.uniform3f(at.pointer, pointer.x, pointer.z, pointer.strength * clamp(1 - position * 1.6, 0, 1));
    gl.uniform1f(at.cell, view.cell);
    gl.uniform3f(at.right, ca, 0, -sa);
    gl.uniform3f(at.up, -ct * sa, st, -ct * ca);
    gl.uniform3f(at.toCamera, st * sa, ct, st * ca);
    // On a low stage the webhook text needs more room below the blocks.
    const lift = height < 500 ? view.shift[1] * 0.55 : 0;
    gl.uniform4f(at.frame, unit / width, unit / height, view.shift[0], view.shift[1] + lift);
    gl.uniform1f(at.centre, view.centre);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.drawArraysInstanced(gl.TRIANGLES, 0, CUBE_VERTICES, COUNT);
    onFrame(position);
  };

  const tick = (now: number) => {
    raf = 0;
    const dt = Math.min(0.05, (now - last) / 1000 || 0.016);
    last = now;
    const follow = (rate: number) => 1 - Math.exp(-rate * dt);
    position = lerp(position, target, follow(7));
    if (Math.abs(target - position) < 0.0005) position = target;
    feeNow = lerp(feeNow, position > 4.4 ? feeTarget : 0, follow(5));
    if (Math.abs(feeNow - feeTarget) < 0.002) feeNow = feeTarget;
    pointer.strength = lerp(pointer.strength, pointer.on, follow(6));
    ripple = lerp(ripple, 1, follow(1.2));
    time += dt;
    draw();
    // The hero and the wallet move by themselves. The other steps rest when nothing changes.
    const alive = position < 0.7 || (position > 3.6 && position < 5) || position !== target || Math.abs(feeNow - feeTarget) > 0.002;
    if (active && alive) raf = requestAnimationFrame(tick);
  };
  const wake = () => {
    if (active && !raf) {
      last = performance.now();
      raf = requestAnimationFrame(tick);
    }
  };

  new ResizeObserver(([entry]) => {
    width = entry.contentRect.width;
    height = entry.contentRect.height;
    if (!width || !height) return;
    const dpr = Math.min(devicePixelRatio || 1, 2);
    canvas.width = Math.round(width * dpr);
    canvas.height = Math.round(height * dpr);
    gl.viewport(0, 0, canvas.width, canvas.height);
    draw();
    wake();
  }).observe(canvas);

  addEventListener('pointermove', (e) => {
    if (e.pointerType !== 'mouse' || position > 0.7) return;
    const box = canvas.getBoundingClientRect();
    const perPixel = view.span / Math.min(box.width, box.height);
    const sx = (e.clientX - box.left - (box.width * (1 + view.shift[0])) / 2) * perPixel;
    const sy = (box.top + (box.height * (1 - view.shift[1])) / 2 - e.clientY) * perPixel;
    const q = -sy / Math.cos(view.tilt);
    const [c, s] = [Math.cos(view.azimuth), Math.sin(view.azimuth)];
    pointer.x = sx * c + q * s;
    pointer.z = -sx * s + q * c;
    pointer.on = Math.abs(pointer.x) < 24 && Math.abs(pointer.z) < 24 ? 1 : 0;
    wake();
  }, { passive: true });

  return {
    seek(p) {
      target = clamp(p, 0, VIEWS.length - 1);
      wake();
    },
    setFee(n) {
      feeTarget = n;
      wake();
    },
    setActive(on) {
      active = on;
      if (on) wake();
      else if (raf) {
        cancelAnimationFrame(raf);
        raf = 0;
      }
    },
  };
}
