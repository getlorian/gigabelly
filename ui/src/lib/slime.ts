/**
 * The mascot in the water. It floats: sinks on landing, resurfaces, and sways while the
 * current carries it around. Once the drain opens it turns soft and flows down like honey:
 * the feet go first, along the path of the water, and parts closer to the hole move
 * faster, which stretches it long and thin.
 */
import { see } from './solid';
import type { Water } from './water';

const STEP = 1 / 240;
/** Coordinates in the mascot drawing: center x, feet y, head top y, full width. */
export const FIGURE = { x: 620, feet: 1125, head: 318, w: 1260 };
/** Region of the drawing captured in the body texture. */
export const PIECE = { x: -60, y: 240, w: 1380, h: 910 };
/** Screen height of one vertical unit. */
const UP = -see(0, 0, 1)[1];
const ROWS = 44, COLS = 20;
/** Share of the body below water while floating. */
const DEEP = 0.36;

const smooth = (t: number) => { const c = Math.min(1, Math.max(0, t)); return c * c * (3 - 2 * c); };
interface Spot { x: number; y: number; /** Unit vector toward the head, in screen space. */ tx: number; ty: number; above: number }

export class Slime {
  /** Seconds since the drain opened. */
  open = 0;
  gone = false;
  /** Position in the water: angle and distance from the center, height of the feet. */
  #angle: number;
  #out: number;
  #z: number;
  #vz: number;
  #turning = 0;
  #sway = 0;
  #vsway = 0;
  #k: number;
  #tall: number;
  /** Position of each row along the path: up the body from 0, down the drain below 0. */
  #way: Float64Array;
  #left = 0;
  /** The path in screen space, from the bottom of the pipe to above the head. */
  #path: { s: number; x: number; y: number; above: number }[] = [];

  /** `a` and `b` are shares of the surface. `width` and `fall` are in water units. */
  constructor(a: number, b: number, z: number, width: number, fall: number) {
    this.#k = width / FIGURE.w;
    this.#tall = ((FIGURE.feet - FIGURE.head) * this.#k) / UP;
    this.#angle = Math.atan2(b, a);
    this.#out = Math.hypot(a, b);
    this.#z = z;
    this.#vz = -fall;
    this.#way = Float64Array.from({ length: ROWS + 1 }, (_, j) => this.#share(j) * this.#tall);
  }
  /** Returns the height of a texture row as a share of the body: 0 = feet, 1 = top of the head. */
  #share(j: number) { return (FIGURE.feet - PIECE.y - (PIECE.h * j) / ROWS) / (FIGURE.feet - FIGURE.head); }
  get #melt() { return smooth(this.open / 0.7); }
  /** True when the head is about to go under. */
  get sinking() { return this.open > 0 && this.#height(1) < this.#tall * (DEEP + 0.3); }
  /** Center of the mascot, in surface shares. */
  get place() { return { a: Math.cos(this.#angle) * this.#out, b: Math.sin(this.#angle) * this.#out }; }
  get feet() { return this.#z; }

  run(seconds: number, water: Water, middle: number) {
    this.#left += Math.min(0.034, seconds);
    while (this.#left >= STEP) {
      this.#left -= STEP;
      this.#step(STEP, water);
    }
    this.#lay(water, middle);
  }
  /** Smoothed surface height below the mascot. Ignores small ripples. */
  #surface(water: Water) {
    const { a, b } = this.place;
    let h = 0;
    for (const [i, j] of [[0, 0], [0.22, 0], [-0.22, 0], [0, 0.22], [0, -0.22]] as const) h += water.height(a + i, b + j) / 5;
    return water.size.z + Math.max(-16, h);
  }
  #step(dt: number, water: Water) {
    if (water.draining) this.open += dt;
    const { a, b } = this.place;
    const surface = this.#surface(water);
    // Weight against buoyancy, with water drag.
    this.#vz += ((surface - DEEP * this.#tall - this.#z) * 62 - this.#vz * 5.2) * dt;
    this.#z += this.#vz * dt;
    water.press(a, b, Math.max(-160, Math.min(160, -this.#vz)) * dt * 1.6, 0.26);

    const { ux, uy } = water.current(a, b);
    const round = (-Math.sin(this.#angle) * ux + Math.cos(this.#angle) * uy) / (this.#out * 74);
    const before = this.#turning;
    this.#turning += (round * 0.62 - this.#turning) * 2.4 * dt;
    this.#angle += this.#turning * dt;
    this.#out += ((this.open ? 0.12 : 0.46) - this.#out) * (this.open ? 1.5 : 1.2) * dt;
    // The upper body lags behind the lower body.
    const push = -Math.sin(this.#angle) * this.#turning * 5 + ((this.#turning - before) / dt) * 1.6 + this.#vz * 0.02;
    this.#vsway += ((push - this.#sway) * 46 - this.#vsway * 4.5) * dt;
    this.#sway += this.#vsway * dt;

    if (this.open) {
      const reach = this.#tall * 0.95;
      for (let j = 0; j <= ROWS; j++) {
        // Viscous flow: slow above, faster toward the hole.
        const near = Math.max(0, reach - this.#way[j]!);
        this.#way[j]! -= (14 + near * 2.7 + (near / reach) ** 2 * 34) * this.#melt * dt;
      }
      if (this.#way[0]! < -this.#length() + 6 || this.open > 3) this.gone = true;
    }
  }
  /** Path length from the mascot to the bottom of the pipe. */
  #length() { return this.#out * 90 + 70; }
  #lay(water: Water, middle: number) {
    const { w, l, z } = water.size;
    const surface = this.#surface(water);
    const raw: { s: number; x: number; y: number; above: number }[] = [];
    const along = this.#out * 90;
    for (let s = -this.#length() - 30; s <= this.#tall * 1.25; s += 2.5) {
      let a: number, b: number, up: number, dx = 0;
      if (s >= 0) {
        ({ a, b } = this.place);
        up = this.#z + s;
        dx = this.#sway * (s / this.#tall) ** 1.6;
      } else {
        // Follows the water: spirals toward the hole, then goes straight down.
        const p = Math.min(1, -s / along);
        const [turn, r] = [this.#angle + p * 1.5, this.#out * (1 - p)];
        [a, b] = [Math.cos(turn) * r, Math.sin(turn) * r];
        // Stays slightly under the surface and gets murkier with distance.
        const lies = z + Math.max(-30, water.height(a, b)) - 9;
        up = Math.min(lies, this.#z + (lies - this.#z) * smooth(p * 2.5)) - Math.max(0, -s - along);
      }
      let [x, y] = see(a * w, middle + b * l, up);
      if (s < 0) {
        // No bend at the feet while the body is still firm.
        const o = this.place;
        const [sx, sy] = see(o.a * w, middle + o.b * l, this.#z + s);
        x = sx + (x - sx) * this.#melt; y = sy + (y - sy) * this.#melt;
      }
      const here = s >= 0 ? surface : z + Math.max(-30, water.height(a, b));
      raw.push({ s, x: x + dx, y, above: up - here });
    }
    // Smooths the path so that it has no corners.
    const wide = 14;
    this.#path = raw.map((p, i) => {
      let x = 0, y = 0, above = 0, sum = 0;
      for (let k = Math.max(0, i - wide); k <= Math.min(raw.length - 1, i + wide); k++) {
        // Keeps the ends fixed. Before melting the body stays straight.
        const g = Math.exp(-(((k - i) / 6) ** 2) * (1 + 30 * (1 - this.#melt))) * (Math.abs(k - i) <= Math.min(i, raw.length - 1 - i) ? 1 : 0);
        x += raw[k]!.x * g; y += raw[k]!.y * g; above += raw[k]!.above * g; sum += g;
      }
      return { s: p.s, x: x / sum, y: y / sum, above: above / sum };
    });
  }
  #on(s: number): Spot {
    const p = this.#path;
    const f = Math.min(p.length - 2.001, Math.max(1, (s - p[0]!.s) / 2.5));
    const i = Math.floor(f), t = f - i;
    const [a, b] = [p[i]!, p[i + 1]!];
    const [c, d] = [p[Math.max(0, i - 2)]!, p[Math.min(p.length - 1, i + 3)]!];
    const [dx, dy] = [d.x - c.x, d.y - c.y];
    const long = Math.hypot(dx, dy) || 1;
    return { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t, tx: dx / long, ty: dy / long, above: a.above + (b.above - a.above) * t };
  }
  /** True if the drain is behind the mascot, so the body hides the part already flowing there. */
  get before() { const { a, b } = this.place; return see(a * 66, b * 86, 0)[1] > 0; }
  /** Returns the path position of a body point (0 = feet, 1 = head). */
  #height(q: number) {
    const f = Math.min(ROWS - 0.001, Math.max(0, ((FIGURE.feet - q * (FIGURE.feet - FIGURE.head) - PIECE.y) / PIECE.h) * ROWS));
    const j = Math.floor(f);
    return this.#way[j]! + (this.#way[j + 1]! - this.#way[j]!) * (f - j);
  }
  /** Width factor of a row: preserves volume when stretched and narrows to fit the drain. */
  #thin(j: number) {
    const [a, b] = [Math.max(0, j - 2), Math.min(ROWS, j + 2)];
    const stretched = (this.#way[a]! - this.#way[b]!) / ((this.#share(a) - this.#share(b)) * this.#tall);
    const neck = 0.13 + 0.87 * smooth((this.#way[j]! + 8) / (this.#tall * 0.72));
    return Math.min(1 / Math.sqrt(Math.max(1, stretched)), 1 + (neck - 1) * this.#melt);
  }

  /** Takes the center of a worn item in the drawing and returns its screen position, tilt and scale. */
  carry(x: number, y: number) {
    const p = this.#on(this.#height(1));
    const side = (x - FIGURE.x) * this.#k, up = (FIGURE.head - y) * this.#k;
    return { x: p.x - p.ty * side + p.tx * up, y: p.y + p.tx * side + p.ty * up, tilt: (Math.atan2(p.tx, -p.ty) * 180) / Math.PI, k: this.#k };
  }

  /** Returns vertex data: screen position, texture coordinates, height above the water. */
  mesh() {
    const out = new Float32Array((ROWS + 1) * (COLS + 1) * 5);
    let k = 0;
    for (let j = 0; j <= ROWS; j++) {
      const p = this.#on(this.#way[j]!);
      const thin = this.#thin(j);
      for (let i = 0; i <= COLS; i++) {
        const u = i / COLS;
        const side = (PIECE.x + PIECE.w * u - FIGURE.x) * this.#k * thin;
        const round = Math.min(1, Math.abs(side) / (560 * this.#k * thin));
        out[k++] = p.x - p.ty * side;
        out[k++] = p.y + p.tx * side;
        out[k++] = u;
        out[k++] = j / ROWS;
        // The body is round and bulges toward the viewer, so the waterline sits lower in the middle.
        out[k++] = p.above + ((1 - round * round) * 12 - 4) * thin;
      }
    }
    return out;
  }
}
/** Triangle indices in two sets: head first, then feet first. Later triangles draw in front. */
export const TRIANGLES = Uint16Array.from({ length: ROWS * COLS * 12 }, (_, n) => {
  const c = Math.floor(n / 6) % (ROWS * COLS), row = Math.floor(c / COLS), i = c % COLS;
  const j = n < ROWS * COLS * 6 ? row : ROWS - 1 - row;
  const a = j * (COLS + 1) + i;
  return [a, a + 1, a + COLS + 1, a + 1, a + COLS + 2, a + COLS + 1][n % 6]!;
});
