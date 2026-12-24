/**
 * Water simulation for the bowl. The surface is a height field that behaves like water
 * waves: long waves outrun short ones (Boussinesq equation), small ripples decay first
 * (viscosity), and waves that get too steep break. Water only moves between neighboring
 * cells, so volume is conserved, and the wall reflects everything. The surface therefore
 * always comes to rest. Flushing adds the shape and currents of a whirlpool. Lengths are
 * drawing units (one is about a quarter of a centimeter), time is in seconds.
 */
import { see } from './solid';
import { TRIANGLES, type Slime } from './slime';

const N = 44;
/** Half width of the square field. It is slightly larger than the round surface, which has radius 1. */
const EDGE = 1.08;
const CELL = (2 * EDGE) / (N - 1);
const GRAVITY = 3600;
/** Wave speed in cells per second: square root of gravity times depth. */
const PACE = Math.sqrt(GRAVITY * 34) / (CELL * 74);
/** Dispersion that slows short waves relative to long ones. In cells squared. */
const SPREAD = 6;
/** Damping per second: ripples (per cell squared) and overall motion. */
const THICK = 5, CALM = 0.75;
/** A wave breaks when the height difference between adjacent cells exceeds this, in drawing units. */
const BREAK = 1.7;
const STEP = 1 / 120;
export const MIDDLE = 6;
/** Radius of the whirlpool core, as a share of the surface radius. */
const CORE = 0.2;

export interface Floater { /** Picture it is drawn with, and that picture's size in the drawing. */ art: number; w: number; h: number; x: number; y: number; z: number; vx: number; vy: number; vz: number; turn: number; spin: number; size: number; big: number; fill?: string; sunk: boolean }
export interface Drop { x: number; y: number; z: number; vx: number; vy: number; vz: number; r: number }

const between = (a: number, b: number) => a + Math.random() * (b - a);
const smooth = (a: number, b: number, v: number) => { const t = Math.min(1, Math.max(0, (v - a) / (b - a))); return t * t * (3 - 2 * t); };

const inside: number[] = [];
/** Cells outside the round wall mirror the nearest one inside. Used for sampling only, not for the simulation. */
const copies: [to: number, from: number][] = [];
for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) {
  const [a, b] = [i * CELL - EDGE, j * CELL - EDGE];
  const r = Math.hypot(a, b);
  if (r <= 1 && i && j && i < N - 1 && j < N - 1) inside.push(j * N + i);
  else {
    const at = (v: number) => Math.round(((v / r) * 0.965 + EDGE) / CELL);
    copies.push([j * N + i, at(b) * N + at(a)]);
  }
}
/** All pairs of adjacent cells. Flow is antisymmetric within a pair. */
const wet = new Set(inside);
const pairs = Int32Array.from(inside.flatMap((k) => [k + 1, k + N].filter((o) => wet.has(o)).flatMap((o) => [k, o])));
const touching = new Float64Array(N * N);
for (const k of pairs) touching[k]!++;
/** Computes the net flow into each cell as `from` levels out. */
function flow(from: Float64Array, into: Float64Array) {
  into.fill(0);
  for (let i = 0; i < pairs.length; i += 2) {
    const [a, b] = [pairs[i]!, pairs[i + 1]!];
    const d = from[b]! - from[a]!;
    into[a]! += d;
    into[b]! -= d;
  }
}

export class Water {
  /** 0 = low, 1 = brim full, below 0 = draining. */
  level: number;
  /** Strength of the whirlpool, 0 to 1. */
  swirl = 0;
  /** Whirlpool rotation in radians. */
  phase = 0;
  time = 0;
  floaters: Floater[] = [];
  drops: Drop[] = [];
  /** Seconds since the lever was pulled, or -1. */
  flush = -1;
  /** The water only swirls until the drain is opened. */
  open = false;
  /** Seconds since the water started running out. */
  #out = 0;
  /** Height, velocity, acceleration. */
  #h = new Float64Array(N * N);
  #v = new Float64Array(N * N);
  #a = new Float64Array(N * N);
  #f = new Float64Array(N * N);
  #g = new Float64Array(N * N);
  #left = 0;
  #next = 1;

  constructor(level: number) { this.level = level; }

  get draining() { return this.flush >= 0 && this.open && this.#out > 0; }
  /** Cancels the flush. The whirlpool dies down. */
  stop() { this.flush = -1; this.open = false; this.#out = 0; }
  /** Returns the water velocity and the centripetal pull that keeps floating things on their circle. */
  current(a: number, b: number, extra = 0) {
    const s = this.swirl;
    const r = Math.hypot(a, b) || 0.001;
    // Fastest at the edge of the core, with a slow inward drift everywhere.
    const round = s * 330 * ((2 * r * CORE) / (r * r + CORE * CORE)) ** 0.6;
    const inwards = s * s * (this.draining ? 60 : 7) + extra;
    return { ux: (-b / r) * round - (a / r) * inwards, uy: (a / r) * round - (b / r) * inwards, bound: (round * round) / Math.max(12, r * 70) };
  }

  get size() { return { w: Math.max(5, 42 + 24 * this.level), l: Math.max(7, 56 + 30 * this.level), y: MIDDLE, z: 128 + 36 * this.level }; }

  /** Returns the height above the resting level at a surface position (-1 to 1 per axis). */
  height(a: number, b: number) {
    const i = Math.min(N - 1.001, Math.max(0, (a + EDGE) / CELL)), j = Math.min(N - 1.001, Math.max(0, (b + EDGE) / CELL));
    const [x, y] = [i | 0, j | 0];
    const [fx, fy, k, h] = [i - x, j - y, y * N + x, this.#h];
    let z = (h[k]! * (1 - fx) + h[k + 1]! * fx) * (1 - fy) + (h[k + N]! * (1 - fx) + h[k + N + 1]! * fx) * fy;
    if (this.swirl > 0.001) {
      const r2 = a * a + b * b, s = this.swirl;
      // Swirling water climbs the wall and dips in the middle.
      z += s * 11 * (r2 - 0.5) - (s * s * 46) / (1 + r2 / (CORE * CORE));
      z += s * 1.7 * Math.min(1, r2 * 6) * Math.cos(2 * Math.atan2(b, a) + 2.6 * Math.log(r2 + 0.01) - this.phase);
    }
    return z;
  }

  /** Pushes the surface down (or up, for negative force) around a position. */
  press(a: number, b: number, force: number, wide = 0.15) {
    const cell = (v: number) => Math.round((v + EDGE) / CELL), far = Math.ceil((wide * 2.5) / CELL);
    const [x, y] = [cell(a), cell(b)];
    let given = 0;
    for (let j = Math.max(1, y - far); j <= Math.min(N - 2, y + far); j++) for (let i = Math.max(1, x - far); i <= Math.min(N - 2, x + far); i++) {
      const k = j * N + i;
      if (!wet.has(k)) continue;
      const dx = i * CELL - EDGE - a, dy = j * CELL - EDGE - b;
      const by = force * Math.exp(-(dx * dx + dy * dy) / (wide * wide));
      this.#v[k]! -= by;
      given += by;
    }
    // Volume pushed down here rises evenly elsewhere.
    given /= inside.length;
    for (const k of inside) this.#v[k]! += given;
  }
  splash(a: number, b: number, force: number, drops: number) {
    // Less force where the surface is already strongly displaced.
    this.press(a, b, force * Math.max(0, 1 - Math.abs(this.height(a, b)) / 16), 0.2);
    // Caps the number of airborne drops under rapid clicking.
    drops = Math.min(drops, 36 - this.drops.length);
    const { w, l, y, z } = this.size;
    for (let i = 0; i < drops; i++) {
      const t = between(0, 7);
      const out = between(20, 85);
      this.drops.push({ x: a * w + Math.cos(t) * 12, y: y + b * l + Math.sin(t) * 12, z, vx: Math.cos(t) * out, vy: Math.sin(t) * out, vz: between(180, 430), r: between(1.5, 4.2) });
    }
  }

  /** `level` is the resting level outside a flush. */
  run(seconds: number, level: number) {
    this.#left += Math.min(0.034, seconds);
    while (this.#left >= STEP) {
      this.#left -= STEP;
      this.#step(STEP, level);
    }
  }

  #step(dt: number, level: number) {
    this.time += dt;
    const h = this.#h, v = this.#v, a = this.#a, f = this.#f, g = this.#g;
    // Net height flow into each cell, the gravity term.
    flow(h, f);
    // Dispersion slows short waves: a - SPREAD * flow(a) = pull.
    // Solved from zero every step. Warm starting from the previous solution lags and amplifies waves.
    a.fill(0);
    for (let round = 0; round < 8; round++) {
      flow(a, g);
      for (const k of inside) a[k] = (f[k]! * PACE * PACE + SPREAD * (g[k]! + touching[k]! * a[k]!)) / (1 + SPREAD * touching[k]!);
    }
    // Removes net acceleration to conserve volume.
    let sum = 0;
    for (const k of inside) sum += a[k]!;
    for (const k of inside) a[k]! -= sum / inside.length;
    flow(v, g);
    const calm = Math.exp(-(CALM + this.swirl) * dt);
    for (const k of inside) v[k] = (v[k]! + (a[k]! + THICK * g[k]!) * dt) * calm;
    for (const k of inside) h[k]! += v[k]! * dt;
    // Breaking: a crest spills into the adjacent trough and their velocity difference is damped.
    for (let i = 0; i < pairs.length; i += 2) {
      const [p, q] = [pairs[i]!, pairs[i + 1]!];
      const d = h[p]! - h[q]!;
      const over = Math.abs(d) - BREAK;
      if (over <= 0) continue;
      const move = Math.sign(d) * over * 0.25;
      h[p]! -= move;
      h[q]! += move;
      const level = (v[p]! - v[q]!) * 0.25;
      v[p]! -= level;
      v[q]! += level;
    }
    for (const [to, from] of copies) h[to] = h[from]!;

    if (this.flush >= 0) this.#pull(dt, level);
    else {
      this.level += (level - this.level) * 2.2 * dt;
      this.swirl *= 1 - 1.5 * dt;
      // Random small disturbances keep the idle surface alive.
      if (this.time > this.#next) {
        this.#next = this.time + between(0.7, 2.2);
        this.press(between(-0.6, 0.6), between(-0.6, 0.6), between(8, 20), 0.2);
      }
    }
    this.phase += this.swirl * 11 * dt;
    this.#float(dt);
    for (const d of this.drops) {
      d.vz -= GRAVITY * 0.32 * dt;
      d.x += d.vx * dt; d.y += d.vy * dt; d.z += d.vz * dt;
    }
    if (this.drops.length) {
      const { w, l, y, z } = this.size;
      this.drops = this.drops.filter((d) => {
        if (d.vz > 0 || d.z > z) return true;
        const [a, b] = [d.x / w, (d.y - y) / l];
        if (a * a + b * b < 1) this.press(a, b, d.r * 9, 0.09);
        return false;
      });
    }
  }

  /** Flush sequence: water jets in under the rim and swirls, drains once the drain is open, then refills. */
  #pull(dt: number, level: number) {
    const before = this.flush;
    const f = (this.flush += dt);
    const every = (s: number) => Math.floor(f / s) !== Math.floor(before / s);
    if (!this.#out) {
      this.swirl += (1 - this.swirl) * 1.9 * smooth(0.1, 0.7, f) * dt;
      this.level += (Math.max(0.92, level + 0.05) - this.level) * 2.4 * dt;
      if (every(0.035)) {
        const a = f * 9 + (Math.floor(f / 0.035) % 5) * 1.257;
        // Strong jet at first, then just enough to sustain the swirl.
        const hard = 1 - 0.75 * smooth(1.2, 2, f);
        this.press(Math.cos(a) * 0.86, Math.sin(a) * 0.86, between(-70, 130) * hard, 0.11);
      }
      if (this.open && f > 2) this.#out = dt;
      return;
    }
    const out = (this.#out += dt);
    if (out < 3.3) {
      this.swirl += (1 - this.swirl) * 2 * dt;
      // The drain rate falls as the level drops.
      this.level = Math.max(-1, this.level - 2.1 * Math.sqrt(Math.max(0.02, this.level + 1.05)) * smooth(1.5, 2.4, out) * dt);
    } else {
      this.swirl *= 1 - 5 * dt;
      this.level += (level - this.level) * 2.6 * smooth(3.3, 3.8, out) * dt;
      if (out < 4.3 && every(0.06)) this.press(between(-0.4, 0.4), between(-0.9, -0.5), between(10, 60), 0.13);
      if (out > 5.1) {
        this.stop();
        this.swirl = 0;
      }
    }
  }

  #float(dt: number) {
    const { w, l, z } = this.size;
    const s = this.swirl;
    for (const f of this.floaters) {
      if (f.sunk) {
        // Drains down the hole. Hidden only once below the water, to avoid shrinking in view.
        f.z -= 150 * dt; f.x *= 1 - 4 * dt; f.y *= 1 - 4 * dt; f.turn += f.spin * dt;
        if (f.z < z - 60) f.size = 0;
        continue;
      }
      if (this.flush < 0 && f.size < f.big) f.size = Math.min(f.big, f.size + 1.8 * dt);
      const [a, b] = [f.x / w, f.y / l];
      const e = 0.07;
      const sx = (this.height(a + e, b) - this.height(a - e, b)) / (2 * e * w);
      const sy = (this.height(a, b + e) - this.height(a, b - e)) / (2 * e * l);
      const r = Math.hypot(a, b) || 0.001;
      const { ux, uy, bound } = this.current(a, b);
      const drag = 2 + 5 * s;
      f.vx += (-sx * 420 * (1 - s) + (ux - f.vx) * drag) * dt;
      f.vy += (-sy * 420 * (1 - s) + (uy - f.vy) * drag) * dt;
      f.vx -= (a / r) * bound * dt; f.vy -= (b / r) * bound * dt;
      const wall = r - 0.76;
      if (wall > 0) { f.vx -= (a / r) * wall * 2600 * dt; f.vy -= (b / r) * wall * 2600 * dt; }
      for (const o of this.floaters) {
        if (o === f || o.sunk) continue;
        const [dx, dy] = [f.x - o.x, f.y - o.y];
        const d = Math.hypot(dx, dy) || 1;
        const near = 30 * (1 - 0.5 * s) - d;
        if (near > 0) { f.vx += (dx / d) * near * 34 * dt; f.vy += (dy / d) * near * 34 * dt; }
      }
      f.x += f.vx * dt; f.y += f.vy * dt;
      // Buoyancy. The reaction force disturbs the water.
      const push = (z + this.height(a, b) - f.z) * 210 - f.vz * 9;
      f.vz += push * dt;
      f.z += f.vz * dt;
      if (Math.abs(push) > 40) this.press(a, b, Math.max(-900, Math.min(900, push)) * dt * 0.12, 0.13);
      f.spin += (-(f.turn % 360) * 0.12 * (1 - s) + sx * 900 + s * 420 - f.spin) * 2.4 * dt;
      f.turn += f.spin * dt;
      // Items the mascot wore (art 10 and up) sink last.
      if (this.draining && (f.art >= 10 ? this.#out > 2.1 : r < 0.19 || this.#out > 1.5)) f.sunk = true;
    }
  }
}

const VERTEX = `#version 300 es
in vec2 place; in vec3 spot; in vec3 normal; in float deep;
out vec2 p; out vec3 n; out float d; out vec2 s;
void main() { p = place; n = normal; d = deep; s = spot.xy;
  gl_Position = vec4((spot.x - BOXX) / BOXW * 2. - 1., 1. - (spot.y - BOXY) / BOXH * 2., -spot.z / 500., 1.); }`;
const FRAGMENT = `#version 300 es
precision highp float;
in vec2 p; in vec3 n; in float d; in vec2 s;
uniform float swirl, phase, time; uniform vec4 inv; uniform vec4 hole;
out vec4 ink;
float hash(vec2 q) { return fract(sin(dot(q, vec2(127.1, 311.7))) * 43758.5); }
float noise(vec2 q) { vec2 i = floor(q), f = fract(q); f = f * f * (3. - 2. * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + 1.), f.x), f.y); }
void main() {
  float r = length(p);
  // Lit as a slight dome, because a flat surface would show no highlight.
  vec3 m = normalize(n + vec3(p * .16, 0.));
  float t = clamp(.5 + .22 * p.x + .42 * p.y, 0., 1.);
  vec3 c = mix(vec3(.29, .57, .89), vec3(.64, .83, .985), t);
  c = mix(c, vec3(.13, .36, .68), smoothstep(3., 42., -d) * .9);
  c += dot(normalize(n).xy, vec2(-.62, -.55)) * vec3(.55, .5, .42);
  c *= mix(.84, 1., smoothstep(-1., -.35, p.y));
  float a = atan(p.y, p.x), w = log(r + .06);
  float wob = noise(p * 5. + time * .6) * 1.6;
  float arms = pow(.5 + .5 * cos(3. * a + 6.5 * w - phase * 1.4 + wob), 7.) + .7 * pow(.5 + .5 * cos(5. * a + 9. * w - phase * 2.1 - wob), 12.);
  c = mix(c, vec3(1.), clamp(arms * swirl * .62 * smoothstep(.1, .3, r) * smoothstep(1.05, .7, r), 0., .8));
  vec3 e = normalize(vec3(.34, .48, .81));
  vec3 bounce = reflect(-e, m);
  float win = dot(bounce, normalize(vec3(-.46, -.62, .66)));
  c = mix(c, vec3(1.), smoothstep(.978, .997, win) * .5);
  c += pow(max(dot(bounce, normalize(vec3(-.62, -.35, .72))), 0.), 90.) * .5;
  c = mix(c, vec3(.93, .975, 1.), smoothstep(.9, .985, r) * .5);
  // Visible only through the opening of the seat.
  vec2 q = vec2(dot(inv.xy, s - hole.xy), dot(inv.zw, s - hole.xy)) / hole.zw;
  float o = length(q), soft = fwidth(o);
  float alpha = 1. - smoothstep(1. - soft, 1., o);
  ink = vec4(clamp(c, 0., 1.) * alpha, alpha);
}`;

/** Shaders for objects in the water: textured triangles, tinted below the surface. */
const THING_VERTEX = `#version 300 es
in vec2 spot; in vec2 uv; in float above;
out vec2 t; out float u; out vec2 s;
void main() { t = uv; u = above; s = spot;
  gl_Position = vec4((spot.x - BOXX) / BOXW * 2. - 1., 1. - (spot.y - BOXY) / BOXH * 2., 0., 1.); }`;
const THING_FRAGMENT = `#version 300 es
precision highp float;
in vec2 t; in float u; in vec2 s;
uniform sampler2D art; uniform vec4 inv; uniform vec4 hole; uniform vec2 tip; uniform float foam;
out vec4 ink;
void main() {
  vec4 c = texture(art, t);
  float wet = smoothstep(.7, -.7, u), deep = clamp(-u / 30., 0., 1.);
  c.rgb = mix(c.rgb, vec3(.2, .5, .87) * c.a, wet * (.56 + .4 * deep));
  c *= 1. - wet * smoothstep(.25, 1.25, -u / 30.);
  c.rgb = mix(c.rgb, vec3(.95, .985, 1.) * c.a, foam * .8 * (1. - smoothstep(.5, 1.9, abs(u))));
  // The front half of the seat hides what is behind it. Objects above the water cover its back half.
  vec2 q = vec2(dot(inv.xy, s - hole.xy), dot(inv.zw, s - hole.xy)) / hole.zw;
  float o = length(q), soft = fwidth(o);
  float front = step(0., (s.y - hole.y) - (s.x - hole.x) * tip.y / tip.x);
  ink = c * mix(1., 1. - smoothstep(1. - soft, 1., o), front);
}`;

/** Area of the drawing covered by the canvas. */
export const BOX = { x: -125, y: -345, w: 260, h: 262 };
const RINGS = 30, SECTORS = 84;

/** An item the mascot is still wearing. */
export interface Worn { art: number; x: number; y: number; w: number; h: number; turn: number }

/** Draws the surface with WebGL2. Returns null if it is not available. */
export function painter(canvas: HTMLCanvasElement, hole: { w: number; l: number; y: number; z: number }) {
  const gl = canvas.getContext('webgl2', { antialias: true, alpha: true, premultipliedAlpha: true });
  if (!gl) return null;
  const put = (o: string) => o.replace('BOXX', `(${BOX.x}.)`).replace('BOXY', `(${BOX.y}.)`).replace('BOXW', `${BOX.w}.`).replace('BOXH', `${BOX.h}.`);
  const make = (vertex: string, fragment: string) => {
    const p = gl.createProgram();
    for (const [type, text] of [[gl.VERTEX_SHADER, put(vertex)], [gl.FRAGMENT_SHADER, fragment]] as const) {
      const s = gl.createShader(type)!;
      gl.shaderSource(s, text);
      gl.compileShader(s);
      gl.attachShader(p, s);
    }
    gl.linkProgram(p);
    if (gl.getProgramParameter(p, gl.LINK_STATUS)) return p;
    console.warn('water:', gl.getProgramInfoLog(p));
    return null;
  };
  const program = make(VERTEX, FRAGMENT), things = make(THING_VERTEX, THING_FRAGMENT);
  if (!program || !things) return null;
  gl.useProgram(program);
  const count = (RINGS + 1) * SECTORS;
  const data = new Float32Array(count * 9);
  const order: number[] = [];
  for (let i = 0; i < RINGS; i++) for (let j = 0; j < SECTORS; j++) {
    const [a, b, c, d] = [i * SECTORS + j, i * SECTORS + ((j + 1) % SECTORS), (i + 1) * SECTORS + j, (i + 1) * SECTORS + ((j + 1) % SECTORS)];
    order.push(a, b, c, b, d, c);
  }
  const surface = gl.createVertexArray();
  gl.bindVertexArray(surface);
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(order), gl.STATIC_DRAW);
  const surfaceData = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, surfaceData);
  let from = 0;
  for (const [name, n] of [['place', 2], ['spot', 3], ['normal', 3], ['deep', 1]] as const) {
    const at = gl.getAttribLocation(program, name);
    gl.enableVertexAttribArray(at);
    gl.vertexAttribPointer(at, n, gl.FLOAT, false, 36, from * 4);
    from += n;
  }
  const u = (n: string) => gl.getUniformLocation(program, n);
  const [swirl, phase, time] = [u('swirl'), u('phase'), u('time')];
  // Inverse projection from screen to the plane of the seat.
  const [ox, oy] = see(0, hole.y, hole.z);
  const [xx, xy] = see(1, 0, 0), [yx, yy] = see(0, 1, 0);
  const det = xx * yy - yx * xy;
  gl.uniform4f(u('inv'), yy / det, -yx / det, -xy / det, xx / det);
  gl.uniform4f(u('hole'), ox, oy, hole.w, hole.l);

  gl.useProgram(things);
  const v = (n: string) => gl.getUniformLocation(things, n);
  gl.uniform4f(v('inv'), yy / det, -yx / det, -xy / det, xx / det);
  gl.uniform4f(v('hole'), ox, oy, hole.w, hole.l);
  // Vector from the center of the opening to its rightmost point on screen.
  const wide = Math.atan2(yx * hole.l, xx * hole.w);
  gl.uniform2f(v('tip'), Math.cos(wide) * hole.w * xx + Math.sin(wide) * hole.l * yx, Math.cos(wide) * hole.w * xy + Math.sin(wide) * hole.l * yy);
  const foam = v('foam');
  const loose = gl.createVertexArray();
  gl.bindVertexArray(loose);
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, TRIANGLES, gl.STATIC_DRAW);
  const looseData = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, looseData);
  from = 0;
  for (const [name, n] of [['spot', 2], ['uv', 2], ['above', 1]] as const) {
    const at = gl.getAttribLocation(things, name);
    gl.enableVertexAttribArray(at);
    gl.vertexAttribPointer(at, n, gl.FLOAT, false, 20, from * 4);
    from += n;
  }
  const art = new Map<number, WebGLTexture>();
  gl.enable(gl.BLEND);
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

  return {
    /** Uploads a texture under an ID used by `Floater.art`, or 0 for the slime. */
    load(name: number, picture: HTMLImageElement) {
      const t = art.get(name) ?? gl.createTexture();
      art.set(name, t);
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, picture);
      gl.generateMipmap(gl.TEXTURE_2D);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    },
    draw(water: Water, slime: Slime | null, worn: Worn[]) {
      const ratio = Math.min(3, devicePixelRatio);
      const [cw, ch] = [Math.round(canvas.clientWidth * ratio), Math.round(canvas.clientHeight * ratio)];
      if (canvas.width !== cw || canvas.height !== ch) [canvas.width, canvas.height] = [cw, ch];
      gl.viewport(0, 0, cw, ch);
      const { w, l, y, z } = water.size;
      const e = 0.03;
      let k = 0;
      for (let i = 0; i <= RINGS; i++) {
        // Denser rings toward the middle, where the whirlpool is steep.
        const r = (i / RINGS) ** 1.3;
        for (let j = 0; j < SECTORS; j++) {
          const t = (j / SECTORS) * 2 * Math.PI;
          const [a, b] = [Math.cos(t) * r, Math.sin(t) * r];
          const h = water.height(a, b);
          const sx = (water.height(a + e, b) - water.height(a - e, b)) / (2 * e * w);
          const sy = (water.height(a, b + e) - water.height(a, b - e)) / (2 * e * l);
          const long = Math.hypot(sx, sy, 1);
          const [px, py] = see(a * w, y + b * l, z + h);
          data[k++] = a; data[k++] = b;
          data[k++] = px; data[k++] = py; data[k++] = NEAR(a * w, b * l, h);
          data[k++] = -sx / long; data[k++] = -sy / long; data[k++] = 1 / long;
          data[k++] = h;
        }
      }
      gl.enable(gl.DEPTH_TEST);
      gl.useProgram(program);
      gl.bindVertexArray(surface);
      gl.bindBuffer(gl.ARRAY_BUFFER, surfaceData);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
      gl.uniform1f(swirl, water.swirl);
      gl.uniform1f(phase, water.phase);
      gl.uniform1f(time, water.time);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      gl.drawElements(gl.TRIANGLES, order.length, gl.UNSIGNED_SHORT, 0);

      gl.disable(gl.DEPTH_TEST);
      gl.useProgram(things);
      gl.bindVertexArray(loose);
      gl.bindBuffer(gl.ARRAY_BUFFER, looseData);
      const mesh = (name: number, points: Float32Array, count: number, from: number, white: number) => {
        const t = art.get(name);
        if (!t) return;
        gl.bindTexture(gl.TEXTURE_2D, t);
        gl.uniform1f(foam, white);
        gl.bufferData(gl.ARRAY_BUFFER, points, gl.DYNAMIC_DRAW);
        if (count) gl.drawElements(gl.TRIANGLES, count, gl.UNSIGNED_SHORT, from * 2);
        else gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      };
      /** Rigid quad around a screen point. `above` is the height of that point over the water. */
      const flat = (x: number, y: number, w: number, h: number, turn: number, above: number) => {
        const [c, s] = [Math.cos((turn * Math.PI) / 180), Math.sin((turn * Math.PI) / 180)];
        return new Float32Array([[-1, -1], [1, -1], [-1, 1], [1, 1]].flatMap(([i, j]) => {
          const [dx, dy] = [(i! * w) / 2, (j! * h) / 2];
          const [px, py] = [dx * c - dy * s, dx * s + dy * c];
          return [x + px, y + py, (i! + 1) / 2, (j! + 1) / 2, above - py * 1.2];
        }));
      };
      // Draws back to front.
      const list = water.floaters.filter((f) => f.size > 0).map((f) => ({ front: see(f.x, f.y, 0)[1], draw: () => {
        const [px, py] = see(f.x, y + f.y, f.z);
        mesh(f.art, flat(px, py, f.w * f.size, f.h * f.size, f.turn, f.z - z - water.height(f.x / w, f.y / l) + f.h * 0.14), 0, 0, f.art >= 10 ? 0 : 0.35);
      } }));
      if (slime) {
        const m = slime.place;
        list.push({ front: see(m.a * w, m.b * l, 0)[1], draw: () => {
          const half = TRIANGLES.length / 2;
          mesh(0, slime.mesh(), half, slime.before ? half : 0, 1);
          for (const o of worn) mesh(o.art, flat(o.x, o.y, o.w, o.h, o.turn, 60), 0, 0, 0);
        } });
      }
      for (const o of list.sort((a, b) => a.front - b.front)) o.draw();
    },
    free: () => gl.getExtension('WEBGL_lose_context')?.loseContext(),
  };
}
/** Depth toward the viewer. Increases to the front and upward. */
const NEAR = (x: number, y: number, z: number) => {
  const [, front] = see(x, y, 0), [, up] = see(0, 0, 1);
  return front * 1.48 - z * up * 0.67;
};
