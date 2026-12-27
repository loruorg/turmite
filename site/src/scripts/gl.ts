// What the WebGL2 pictures share: program setup, and the three faces of a cube that the camera can see.

export function link(gl: WebGL2RenderingContext, vertex: string, fragment: string): WebGLProgram | null {
  const program = gl.createProgram()!;
  for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
    const shader = gl.createShader(type)!;
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return null;
  gl.useProgram(program);
  return program;
}

export function attribute(gl: WebGL2RenderingContext, program: WebGLProgram, name: string, size: number, stride: number, offset: number, divisor = 0) {
  const at = gl.getAttribLocation(program, name);
  gl.enableVertexAttribArray(at);
  gl.vertexAttribPointer(at, size, gl.FLOAT, false, stride * 4, offset * 4);
  gl.vertexAttribDivisor(at, divisor);
}

/** Top, +x and +z faces of a unit cube around the origin: position and normal, 18 vertices. */
export function cubeMesh(gl: WebGL2RenderingContext, program: WebGLProgram) {
  const h = 0.5;
  const faces: [number[], number[][]][] = [
    [[0, 1, 0], [[-h, h, -h], [-h, h, h], [h, h, h], [h, h, -h]]],
    [[1, 0, 0], [[h, -h, -h], [h, h, -h], [h, h, h], [h, -h, h]]],
    [[0, 0, 1], [[-h, -h, h], [h, -h, h], [h, h, h], [-h, h, h]]],
  ];
  const mesh: number[] = [];
  for (const [normal, quad] of faces) for (const i of [0, 1, 2, 0, 2, 3]) mesh.push(...quad[i], ...normal);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(mesh), gl.STATIC_DRAW);
  attribute(gl, program, 'corner', 3, 6, 0);
  attribute(gl, program, 'normal', 3, 6, 3);
}
export const CUBE_VERTICES = 18;
