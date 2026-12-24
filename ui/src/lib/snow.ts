/**
 * Snow lying on an edge, and the ball you can make of it. Sizes in pixels.
 * Knows nothing about the page: Snow.svelte tells it where the edge is.
 */
export const STEP = 4;
const DEEPEST = 19;
/** Without anybody touching it, it lies about this many seconds after it began. */
const FULL_AFTER = 25;
export const BIGGEST = 30;
const GRAVITY = 1500;
/** Faster than this it does not survive the landing. */
const BREAKS = 540;
/** Seconds a ball stays a ball when nobody touches it, and how long it takes to spread. */
const KEEPS = 12;
const SPREADS = 5;

/** The same bumps every time: layered waves, no two of the same length. */
const bump = (x: number) => Math.sin(x * 0.021 + 1.3) * 0.5 + Math.sin(x * 0.057 + 4.1) * 0.3 + Math.sin(x * 0.13 + 0.4) * 0.2;

export class Drift {
  h = new Float32Array(0);
  /** How deep it may get at each place. */
  #most = new Float32Array(0);
  width = 0;
  /** `deep`: 1 for a proper winter, less where only a little of it lies. */
  constructor(readonly deep = 1) {}
  /** Radius of the corners it lies on. */
  round = 0;

  /** How far the edge itself has dropped here: it follows the rounded corners. */
  base(x: number) {
    const r = this.round;
    const d = r - Math.min(x, this.width - x);
    return d <= 0 ? 0 : r - Math.sqrt(Math.max(0, r * r - Math.min(d, r) ** 2));
  }
  /** Height of the snow's surface above the straight part of the edge. */
  top(x: number) { return this.at(x) - this.base(x); }
  resize(width: number, round = 0) {
    if (Math.abs(width - this.width) < 1 && round === this.round) return;
    this.round = round;
    const n = Math.max(2, Math.ceil(width / STEP) + 1);
    const old = this.h;
    this.h = Float32Array.from({ length: n }, (_, i) => (old.length ? old[Math.round((i / (n - 1)) * (old.length - 1))]! : 0));
    this.#most = Float32Array.from({ length: n }, (_, i) => {
      const x = i * STEP;
      // Thins out where the corner gets too steep to hold it.
      const end = Math.min(1, Math.max(0, Math.min(x, width - x) - round * 0.24) / 42);
      return DEEPEST * this.deep * (0.72 + 0.28 * bump(x)) * Math.sqrt(Math.max(0, end * (2 - end)));
    });
    this.width = width;
  }
  /** Nobody watched for so many seconds, but it went on snowing. */
  pass(seconds: number) {
    const part = seconds / FULL_AFTER;
    for (let i = 0; i < this.h.length; i++) {
      const [h, most] = [this.h[i]!, this.#most[i]!];
      this.h[i] = h < most ? Math.min(most, h + most * part) : most + (h - most) * Math.exp(-0.035 * seconds);
    }
  }
  /** As it looks after a long quiet night. */
  settle() { this.h = Float32Array.from(this.#most); }
  at(x: number) {
    const p = Math.max(0, Math.min(this.h.length - 1.001, x / STEP));
    const i = Math.floor(p);
    return this.h[i]! + ((this.h[i + 1] ?? 0) - this.h[i]!) * (p - i);
  }
  /** `falling`: how hard it snows, 0 to 1. */
  step(dt: number, falling = 1) {
    const { h } = this;
    const most = this.#most;
    for (let i = 0; i < h.length; i++) if (h[i]! < most[i]!) h[i] = Math.min(most[i]!, h[i]! + (most[i]! / FULL_AFTER) * falling * dt);
    for (let i = 0; i < h.length; i++) if (!most[i]) h[i] = h[i]! * Math.max(0, 1 - 4 * dt);
    // What is too steep slides down; the rest keeps its shape, so tracks stay for a while.
    for (let pass = 0; pass < 2; pass++) for (let i = 1; i < h.length; i++) {
      const d = h[i]! - h[i - 1]!;
      const over = Math.abs(d) - STEP * 0.62;
      if (over <= 0) continue;
      const by = Math.sign(d) * over * Math.min(0.5, 9 * dt);
      h[i] = h[i]! - by;
      h[i - 1] = h[i - 1]! + by;
    }
    // Snow has no points: whatever is sharp is rounded off, gentle waves are left alone.
    let last = h[0]!;
    for (let i = 1; i < h.length - 1; i++) {
      const here = h[i]!;
      const bent = (last + h[i + 1]!) / 2 - here;
      const sharp = Math.abs(bent) - 0.22;
      if (sharp > 0) h[i] = here + Math.sign(bent) * sharp * Math.min(0.5, 14 * dt);
      last = here;
    }
    // A pile that is higher than snow lies here sinks in slowly.
    for (let i = 0; i < h.length; i++) if (h[i]! > most[i]!) h[i] = h[i]! - (h[i]! - most[i]!) * 0.035 * dt;
  }
  /** One flake more. */
  land(x: number, size: number) {
    const i = Math.round(x / STEP);
    if (i > 0 && i < this.h.length - 1 && this.h[i]! < this.#most[i]! * 1.15) this.h[i] = this.h[i]! + size * 0.35;
  }
  /** Presses a round hollow down to `floor` above the edge. Returns how much snow that moved, in square pixels. */
  carve(x: number, floor: number, radius: number, keep: number) {
    let taken = 0;
    const [from, to] = [Math.max(0, Math.ceil((x - radius) / STEP)), Math.min(this.h.length - 1, Math.floor((x + radius) / STEP))];
    for (let i = from; i <= to; i++) {
      const d = (i * STEP - x) / radius;
      const round = floor + radius * 0.75 * (1 - Math.sqrt(Math.max(0, 1 - d * d)));
      const cut = this.h[i]! - Math.max(0, round);
      if (cut <= 0) continue;
      this.h[i] = this.h[i]! - cut;
      taken += cut * STEP;
    }
    // The rest is pushed up at both sides of the track.
    if (keep && taken) for (const side of [-1, 1]) this.#heap(x + side * (radius + 10), (taken * keep) / 2, 17);
    return taken;
  }
  mound(x: number, mass: number, wide = 20 + Math.sqrt(mass) * 0.95) { this.#heap(x, mass, wide); }
  /** Gone in a second or two. */
  melt(dt: number) { for (let i = 0; i < this.h.length; i++) this.h[i] = this.h[i]! * Math.max(0, 1 - 2.6 * dt); }
  #heap(x: number, mass: number, wide: number) {
    let sum = 0;
    const part = (i: number) => Math.exp(-(((i * STEP - x) / wide) ** 2) * 1.6);
    const [from, to] = [Math.max(1, Math.floor((x - wide * 2) / STEP)), Math.min(this.h.length - 2, Math.ceil((x + wide * 2) / STEP))];
    for (let i = from; i <= to; i++) sum += part(i);
    if (sum) for (let i = from; i <= to; i++) this.h[i] = this.h[i]! + (mass / STEP) * (part(i) / sum);
  }
}

export interface Crumb { x: number; y: number; vx: number; vy: number; r: number; age: number; life: number; fine: boolean }
export interface Edge { x: number; y: number; w: number; r?: number }

export class Ball {
  mass = 0;
  vx = 0;
  vy = 0;
  turn = 0;
  /** 'rolled': pushed along the snow by the pointer. */
  state: 'held' | 'rolled' | 'flying' | 'lying' = 'held';
  /** Seconds since somebody touched it. */
  age = 0;
  #wide = 30;
  constructor(public x: number, public y: number) {}
  /** Loose snow becomes dense: the ball is smaller than the hole it leaves. */
  get r() { return Math.min(BIGGEST, Math.sqrt((this.mass * 0.6) / Math.PI)); }

  /** What is seen of it: follows `r`, so it swells instead of jumping. */
  size = 0;
  /** It is above the box, which carries it. Otherwise it is in front of it. */
  over = true;
  /** Touches the snow. */
  low = false;
  #grow(dt: number) { this.size += (this.r - this.size) * Math.min(1, 12 * dt); }
  /** Where its middle is when it lies here: pressed into the snow a little, never into the box. */
  seat(drift: Drift, edge: Edge) {
    const x = this.x - edge.x;
    return edge.y - drift.top(x) - this.size + Math.min(this.size * 0.3, drift.at(x) * 0.75);
  }
  follow(x: number, y: number, dt: number, drift: Drift, edge: Edge | null) {
    this.#grow(dt);
    const before = this.x;
    this.vx += ((x - this.x) * 900 - this.vx * 60) * dt;
    this.x += this.vx * dt;
    const above = !!edge && this.x > edge.x && this.x < edge.x + edge.w;
    if (!above) this.over = !!edge && this.y < edge.y;
    else if (this.y < edge.y - this.size - 20) this.over = true;
    const seat = above && this.over ? this.seat(drift, edge) : Infinity;
    if (seat < Infinity) {
      // Rolls on while the hand only wobbles; pulled up further it comes along.
      const up = Math.max(0, seat - y);
      const t = Math.min(1, Math.max(0, (up - 16) / 44));
      y = seat - up * t * t * (3 - 2 * t);
    }
    this.vy += ((y - this.y) * 900 - this.vy * 60) * dt;
    this.y += this.vy * dt;
    if (this.y > seat) {
      // Eased when it has to come up from below, as right after it was picked up.
      this.y += (seat - this.y) * Math.min(1, 30 * dt);
      this.vy = Math.min(0, this.vy);
    }
    this.low = this.y > seat - 2.5;
    // In the air it only keeps a little of its spin.
    this.turn += ((this.x - before) / Math.max(6, this.size)) * (this.low ? 1 : 0.25);
  }
  /** Stays on the box, whatever the pointer does. */
  roll(to: number, dt: number, drift: Drift, edge: Edge) {
    this.vx += ((to - this.x) * 500 - this.vx * 42) * dt;
    this.rest(dt, drift, edge);
  }
  rest(dt: number, drift: Drift, edge: Edge) {
    this.#grow(dt);
    const before = this.x;
    const side = drift.round * 0.6 + this.size * 0.5;
    this.x = Math.max(edge.x + side, Math.min(edge.x + edge.w - side, this.x + this.vx * dt));
    if (this.x === edge.x + side || this.x === edge.x + edge.w - side) this.vx = 0;
    this.turn += (this.x - before) / Math.max(6, this.size);
    this.y += (this.seat(drift, edge) - this.y) * Math.min(1, 22 * dt);
    this.over = this.low = true;
    this.age += dt;
    if (this.age < KEEPS) {
      this.#wide = Math.max(30, this.mass / 21);
      return;
    }
    // Sinks into itself: what it loses lies around it.
    const part = Math.min(this.mass, Math.max(this.mass, 300) * (dt / SPREADS) * 2.2);
    drift.mound(this.x - edge.x, part, this.#wide);
    this.mass -= part;
  }
  /** Returns 'snow' or 'floor' when it falls apart there. */
  step(dt: number, drift: Drift, edge: Edge | null, room: { w: number; h: number }): 'snow' | 'floor' | null {
    const over = !!edge && this.x > edge.x && this.x < edge.x + edge.w;
    if (this.state === 'lying') {
      // Rolls out.
      this.vx *= Math.max(0, 1 - 3.4 * dt);
      if (edge) this.rest(dt, drift, edge);
      else this.state = 'flying';
      return null;
    }
    this.#grow(dt);
    this.low = false;
    const was = this.y;
    this.vy += GRAVITY * dt;
    this.x += this.vx * dt;
    this.y += this.vy * dt;
    this.turn += (this.vx * dt) / Math.max(6, this.r);
    if ((this.x < this.r && this.vx < 0) || (this.x > room.w - this.r && this.vx > 0)) this.vx *= -0.35;
    if (over && this.vy > 0) {
      const top = this.seat(drift, edge);
      // Only from above: what flies past in front of the box does not land on it.
      if (this.y >= top && was <= top + 6) {
        if (Math.hypot(this.vx * 0.6, this.vy) > BREAKS) return 'snow';
        this.y = top;
        this.vy = this.age = 0;
        this.state = 'lying';
        return null;
      }
    }
    return this.y > room.h - this.r * 0.6 ? 'floor' : null;
  }
}

/** Falls apart: lumps, and a cloud of fine snow around them. */
export function burst(x: number, y: number, r: number, vx: number): Crumb[] {
  const lumps = Math.round(5 + r * 0.45);
  return Array.from({ length: lumps + Math.round(14 + r * 1.3) }, (_, i) => {
    const a = -Math.PI * Math.random();
    const fine = i >= lumps;
    const v = (fine ? 30 : 50) + Math.random() * (fine ? 230 : 180);
    return { x: x + Math.cos(a) * r * 0.6, y: y + Math.sin(a) * r * 0.5, vx: Math.cos(a) * v + vx * 0.25, vy: Math.sin(a) * v, r: fine ? 0.4 + Math.random() * 0.9 : 1.2 + Math.random() * (1 + r * 0.08), age: 0, life: fine ? 0.5 + Math.random() * 0.7 : 0.9, fine };
  });
}
/** Fine snow thrown up behind a rolling ball. `way` is where it goes. */
export function powder(x: number, y: number, r: number, way: number, count: number): Crumb[] {
  return Array.from({ length: count }, () => ({
    x: x - way * r * (0.2 + Math.random() * 0.6), y: y - Math.random() * 3,
    vx: -way * (10 + Math.random() * 80), vy: -25 - Math.random() * 95,
    r: 0.35 + Math.random() * 0.85, age: 0, life: 0.35 + Math.random() * 0.5, fine: true,
  }));
}
export function moveCrumbs(list: Crumb[], dt: number) {
  for (const c of list) {
    // Fine snow is slowed by the air and floats down.
    const drag = c.fine ? Math.max(0, 1 - 3.2 * dt) : 1;
    c.vx *= drag;
    c.vy = c.vy * drag + (c.fine ? 330 : 900) * dt;
    c.x += c.vx * dt;
    c.y += c.vy * dt;
    c.age += dt;
  }
  return list.filter((c) => c.age < c.life);
}
