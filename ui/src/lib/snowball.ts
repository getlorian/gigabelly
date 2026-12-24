/**
 * Paints the snowball pixel by pixel: a lumpy sphere lit from the upper left.
 * The lumps turn with the ball, the light stays where it is. Lumps keep their
 * size while the ball grows, so it gains snow at the rim instead of being scaled.
 */
export interface Tint { lit: [number, number, number]; dim: [number, number, number] }

/** Half pixels per side of the surface pattern; it repeats beyond that. */
const T = 160;
const height = new Float32Array(T * T);
const du = new Float32Array(T * T);
const dv = new Float32Array(T * T);
let ready = false;

function prepare() {
  ready = true;
  const dot = (x: number, y: number, seed: number) => {
    const s = Math.sin(x * 127.1 + y * 311.7 + seed * 74.7) * 43758.5453;
    return s - Math.floor(s);
  };
  // Soft random hills, `cell` half pixels apart, without a seam.
  const hills = (x: number, y: number, cell: number) => {
    const n = T / cell;
    const [i, j] = [Math.floor(x / cell), Math.floor(y / cell)];
    const ease = (t: number) => t * t * (3 - 2 * t);
    const [a, b] = [ease(x / cell - i), ease(y / cell - j)];
    const at = (p: number, q: number) => dot(p % n, q % n, cell);
    const upper = at(i, j) + (at(i + 1, j) - at(i, j)) * a;
    const lower = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * a;
    return upper + (lower - upper) * b;
  };
  for (let y = 0; y < T; y++) for (let x = 0; x < T; x++) height[y * T + x] = hills(x, y, 16) * 0.55 + hills(x, y, 8) * 0.3 + hills(x, y, 4) * 0.15;
  for (let y = 0; y < T; y++) for (let x = 0; x < T; x++) {
    du[y * T + x] = height[y * T + ((x + 1) % T)]! - height[y * T + ((x + T - 1) % T)]!;
    dv[y * T + x] = height[((y + 1) % T) * T + x]! - height[((y + T - 1) % T) * T + x]!;
  }
}

const RIM = 256;
const rim = new Float32Array(RIM);

/** Returns the width of the picture in CSS pixels; the ball is in its middle. */
export function paintBall(c: HTMLCanvasElement, r: number, turn: number, k: number, tint: Tint): number {
  if (!ready) prepare();
  const half = Math.ceil((r * 1.12 + 2) * k);
  const w = half * 2;
  if (c.width !== w) c.width = c.height = w;
  const g = c.getContext('2d')!;
  const image = g.createImageData(w, w);
  const px = image.data;
  // Never quite round, and not the same shape at every size.
  for (let i = 0; i < RIM; i++) {
    const a = (i / RIM) * Math.PI * 2;
    rim[i] = r * (1 + 0.03 * Math.sin(2 * a + r * 0.11) + 0.022 * Math.sin(3 * a + 1.7 - r * 0.16) + 0.014 * Math.sin(5 * a + r * 0.23) + 0.009 * Math.sin(11 * a + 0.6));
  }
  const [cos, sin] = [Math.cos(turn), Math.sin(turn)];
  const { lit, dim } = tint;
  for (let j = 0; j < w; j++) for (let i = 0; i < w; i++) {
    const [x, y] = [(i + 0.5 - half) / k, (j + 0.5 - half) / k];
    const d = Math.sqrt(x * x + y * y);
    if (d > r * 1.1 + 1) continue;
    const [u, v] = [x * cos + y * sin, y * cos - x * sin];
    const edge = rim[Math.floor((Math.atan2(v, u) / (Math.PI * 2) + 1) * RIM) % RIM]!;
    const p = ((Math.floor(v * 2) + T * 4) % T) * T + ((Math.floor(u * 2) + T * 4) % T);
    const h = height[p]!;
    // Loose snow has no sharp outline.
    const alpha = Math.min(1, (edge - d + (h - 0.5) * 1.6) * 0.9 + 0.5);
    if (alpha <= 0) continue;
    const q = Math.min(1, d / edge);
    const nz = Math.sqrt(1 - q * q);
    const [bu, bv] = [du[p]! * 2.1, dv[p]! * 2.1];
    const nx = x / edge - (bu * cos - bv * sin);
    const ny = y / edge - (bu * sin + bv * cos);
    const light = (nx * -0.42 + ny * -0.68 + nz * 0.6) / Math.sqrt(nx * nx + ny * ny + nz * nz + 0.001);
    let s = Math.max(0, Math.min(1, (light + 0.55) / 1.3));
    s = s * s * (3 - 2 * s) * (0.84 + 0.3 * h) + 0.1 * Math.max(0, ny) * (1 - nz);
    s = Math.min(1, s) * (1 - 0.28 * q ** 8);
    const o = (j * w + i) * 4;
    px[o] = dim[0] + (lit[0] - dim[0]) * s;
    px[o + 1] = dim[1] + (lit[1] - dim[1]) * s;
    px[o + 2] = dim[2] + (lit[2] - dim[2]) * s;
    px[o + 3] = alpha * 255;
  }
  g.putImageData(image, 0, 0);
  return w / k;
}
