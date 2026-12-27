// Plays the scenes of lib/scenes, only while they are on the screen.
import { ASPECT, AXES, INK, PALE, scenes, type SceneName } from '../lib/scenes';
import { CUBE_VERTICES, attribute, cubeMesh, link } from './gl';

const VERT = `#version 300 es
precision highp float;
in vec3 corner;
in vec3 normal;
in vec4 place;  // centre x, base y, centre z, tone
in vec3 size;
uniform vec3 right;
uniform vec3 up;
uniform vec3 toCamera;
uniform vec3 centre;
uniform vec2 scale;
uniform vec3 ink;
uniform vec3 pale;
flat out float shade;
void main() {
  vec3 w = place.xyz + vec3(corner.x, corner.y + 0.5, corner.z) * size - centre;
  gl_Position = vec4(dot(w, right) * scale.x, dot(w, up) * scale.y, -dot(w, toCamera) * 0.01, 1.0);
  int face = normal.y > 0.5 ? 0 : normal.x > 0.5 ? 1 : 2;
  shade = mix(ink[face], pale[face], place.w);
}`;
const FRAG = `#version 300 es
precision mediump float;
flat in float shade;
out vec4 color;
void main() { color = vec4(vec3(shade), 1.0); }`;
const MAX = 1200;
const STRIDE = 7;

/** Starts a scene in its figure. Returns the switch that plays and pauses it. */
export function playScene(figure: HTMLElement): (on: boolean) => void {
  const canvas = figure.querySelector('canvas');
  const scene = scenes[figure.dataset.scene as SceneName];
  const gl = canvas?.getContext('webgl2', { antialias: true, alpha: true, powerPreference: 'low-power' });
  const program = gl && link(gl, VERT, FRAG);
  if (!canvas || !gl || !program || !scene) return () => {};

  cubeMesh(gl, program);
  const data = new Float32Array(MAX * STRIDE);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, data.byteLength, gl.DYNAMIC_DRAW);
  attribute(gl, program, 'place', 4, STRIDE, 0, 1);
  attribute(gl, program, 'size', 3, STRIDE, 4, 1);
  const set = (name: string, v: readonly number[]) => gl.uniform3fv(gl.getUniformLocation(program, name), v);
  set('right', AXES.right);
  set('up', AXES.up);
  set('toCamera', AXES.toCamera);
  set('centre', scene.centre);
  set('ink', INK);
  set('pale', PALE);
  gl.uniform2f(gl.getUniformLocation(program, 'scale'), 2 / scene.span, (2 * ASPECT) / scene.span);
  gl.enable(gl.DEPTH_TEST);

  let raf = 0;
  let last = 0;
  let time = 0;
  const draw = () => {
    const boxes = scene.at(time);
    const count = Math.min(boxes.length, MAX);
    for (let i = 0; i < count; i++) {
      const b = boxes[i];
      data.set([b.x, b.y, b.z, b.tone, b.w, b.h, b.d], i * STRIDE);
    }
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, data, 0, count * STRIDE);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.drawArraysInstanced(gl.TRIANGLES, 0, CUBE_VERTICES, count);
  };
  figure.classList.add('is-live');
  new ResizeObserver(([entry]) => {
    const dpr = Math.min(devicePixelRatio || 1, 2);
    canvas.width = Math.round(entry.contentRect.width * dpr);
    canvas.height = Math.round(canvas.width / ASPECT);
    gl.viewport(0, 0, canvas.width, canvas.height);
    draw();
  }).observe(canvas);

  const tick = (now: number) => {
    raf = requestAnimationFrame(tick);
    time = (time + Math.min(0.05, (now - last) / 1000)) % scene.loop;
    last = now;
    draw();
  };
  return (on) => {
    if (on && !raf) {
      last = performance.now();
      raf = requestAnimationFrame(tick);
    } else if (!on && raf) {
      cancelAnimationFrame(raf);
      raf = 0;
    }
  };
}
