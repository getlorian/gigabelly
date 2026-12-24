/**
 * Belly in the water. He floats like a cork: sinks in when he lands, comes up, and
 * the current takes him round while he sways. Once the drain opens he turns soft and
 * runs down it like honey: his feet go first, along the way the water itself takes,
 * and whatever is closer to the hole is faster, which draws him out long and thin.
 */
import { see } from './solid';
import type { Water } from './water';

const STEP = 1 / 240;
/** In the mascot's drawing: middle, feet, top of the head, and its full width. */
export const FIGURE = { x: 620, feet: 1125, head: 318, w: 1260 };
/** The piece of that drawing the body's picture shows. */
export const PIECE = { x: -60, y: 240, w: 1380, h: 910 };
/** Height on screen of one unit straight up. */
const UP = -see(0, 0, 1)[1];
const ROWS = 44, COLS = 20;
/** Share of him that is under water when he floats. */
const DEEP = 0.36;

const smooth = (t: number) => { const c = Math.min(1, Math.max(0, t)); return c * c * (3 - 2 * c); };
interface Spot { x: number; y: number; /** Unit vector towards his head, on screen. */ tx: number; ty: number; above: number }

export class Slime {
  /** Seconds since the drain opened. */
  open = 0;
  gone = false;
  /** Where he is in the water: angle and distance from the middle, height of his feet. */
  #angle: number;
  #out: number;
  #z: number;
  #vz: number;
  #turning = 0;
  #sway = 0;
  #vsway = 0;
  #k: number;
  #tall: number;
  /** For each row, how far along his way it is: up his body from 0, down the drain below 0. */
  #way: Float64Array;
  #left = 0;
  /** The way itself, on screen, from the bottom of the pipe to above his head. */
  #path: { s: number; x: number; y: number; above: number }[] = [];

  /** `a` and `b` are shares of the surface, `width` and `fall` in units of the water. */
  constructor(a: number, b: number, z: number, width: number, fall: number) {
    this.#k = width / FIGURE.w;
    this.#tall = ((FIGURE.feet - FIGURE.head) * this.#k) / UP;
    this.#angle = Math.atan2(b, a);
    this.#out = Math.hypot(a, b);
    this.#z = z;
    this.#vz = -fall;
    this.#way = Float64Array.from({ length: ROWS + 1 }, (_, j) => this.#share(j) * this.#tall);
  }
  /** Height of a row of the picture as a share of his body: 0 feet, 1 top of the head. */
  #share(j: number) { return (FIGURE.feet - PIECE.y - (PIECE.h * j) / ROWS) / (FIGURE.feet - FIGURE.head); }
  get #melt() { return smooth(this.open / 0.7); }
  /** Is his head about to go under? */
  get sinking() { return this.open > 0 && this.#height(1) < this.#tall * (DEEP + 0.3); }
  /** Middle of him, in units of the surface. */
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
  /** The surface under him, without the small ripples he is too heavy to follow. */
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
    // Weight against buoyancy, and water is hard to push aside.
    this.#vz += ((surface - DEEP * this.#tall - this.#z) * 62 - this.#vz * 5.2) * dt;
    this.#z += this.#vz * dt;
    water.press(a, b, Math.max(-160, Math.min(160, -this.#vz)) * dt * 1.6, 0.26);

    const { ux, uy } = water.current(a, b);
    const round = (-Math.sin(this.#angle) * ux + Math.cos(this.#angle) * uy) / (this.#out * 74);
    const before = this.#turning;
    this.#turning += (round * 0.62 - this.#turning) * 2.4 * dt;
    this.#angle += this.#turning * dt;
    this.#out += ((this.open ? 0.12 : 0.46) - this.#out) * (this.open ? 1.5 : 1.2) * dt;
    // His top half comes a little later than his bottom half.
    const push = -Math.sin(this.#angle) * this.#turning * 5 + ((this.#turning - before) / dt) * 1.6 + this.#vz * 0.02;
    this.#vsway += ((push - this.#sway) * 46 - this.#vsway * 4.5) * dt;
    this.#sway += this.#vsway * dt;

    if (this.open) {
      const reach = this.#tall * 0.95;
      for (let j = 0; j <= ROWS; j++) {
        // Honey: slow above, ever faster towards the hole.
        const near = Math.max(0, reach - this.#way[j]!);
        this.#way[j]! -= (14 + near * 2.7 + (near / reach) ** 2 * 34) * this.#melt * dt;
      }
      if (this.#way[0]! < -this.#length() + 6 || this.open > 3) this.gone = true;
    }
  }
  /** From where he stands to the bottom of the pipe. */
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
        // With the water: round towards the hole, then straight down.
        const p = Math.min(1, -s / along);
        const [turn, r] = [this.#angle + p * 1.5, this.#out * (1 - p)];
        [a, b] = [Math.cos(turn) * r, Math.sin(turn) * r];
        // Always a little under the surface, and murkier the further it is.
        const lies = z + Math.max(-30, water.height(a, b)) - 9;
        up = Math.min(lies, this.#z + (lies - this.#z) * smooth(p * 2.5)) - Math.max(0, -s - along);
      }
      let [x, y] = see(a * w, middle + b * l, up);
      if (s < 0) {
        // As long as he is firm there is no bend at his feet.
        const o = this.place;
        const [sx, sy] = see(o.a * w, middle + o.b * l, this.#z + s);
        x = sx + (x - sx) * this.#melt; y = sy + (y - sy) * this.#melt;
      }
      const here = s >= 0 ? surface : z + Math.max(-30, water.height(a, b));
      raw.push({ s, x: x + dx, y, above: up - here });
    }
    // Slime has no corners.
    const wide = 14;
    this.#path = raw.map((p, i) => {
      let x = 0, y = 0, above = 0, sum = 0;
      for (let k = Math.max(0, i - wide); k <= Math.min(raw.length - 1, i + wide); k++) {
        // Ends stay where they are; standing he is as straight as before.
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
  /** Is the drain behind him? Then what already runs there is hidden by him. */
  get before() { const { a, b } = this.place; return see(a * 66, b * 86, 0)[1] > 0; }
  /** How far along a place on his body (0 feet, 1 head) has come. */
  #height(q: number) {
    const f = Math.min(ROWS - 0.001, Math.max(0, ((FIGURE.feet - q * (FIGURE.feet - FIGURE.head) - PIECE.y) / PIECE.h) * ROWS));
    const j = Math.floor(f);
    return this.#way[j]! + (this.#way[j + 1]! - this.#way[j]!) * (f - j);
  }
  /** The same amount of him, only longer; and he has to fit through his own neck. */
  #thin(j: number) {
    const [a, b] = [Math.max(0, j - 2), Math.min(ROWS, j + 2)];
    const stretched = (this.#way[a]! - this.#way[b]!) / ((this.#share(a) - this.#share(b)) * this.#tall);
    const neck = 0.13 + 0.87 * smooth((this.#way[j]! + 8) / (this.#tall * 0.72));
    return Math.min(1 / Math.sqrt(Math.max(1, stretched)), 1 + (neck - 1) * this.#melt);
  }

  /** Where something he wears is now: its middle in the drawing goes in, screen and tilt come out. */
  carry(x: number, y: number) {
    const p = this.#on(this.#height(1));
    const side = (x - FIGURE.x) * this.#k, up = (FIGURE.head - y) * this.#k;
    return { x: p.x - p.ty * side + p.tx * up, y: p.y + p.tx * side + p.ty * up, tilt: (Math.atan2(p.tx, -p.ty) * 180) / Math.PI, k: this.#k };
  }

  /** Triangles: place on screen, place in the picture, height above the water. */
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
        // He is round: in the middle he bulges towards you, so the water meets him lower there.
        out[k++] = p.above + ((1 - round * round) * 12 - 4) * thin;
      }
    }
    return out;
  }
}
/** Twice: head first, then feet first. What is drawn later lies in front. */
export const TRIANGLES = Uint16Array.from({ length: ROWS * COLS * 12 }, (_, n) => {
  const c = Math.floor(n / 6) % (ROWS * COLS), row = Math.floor(c / COLS), i = c % COLS;
  const j = n < ROWS * COLS * 6 ? row : ROWS - 1 - row;
  const a = j * (COLS + 1) + i;
  return [a, a + 1, a + COLS + 1, a + 1, a + COLS + 2, a + COLS + 1][n % 6]!;
});
