/**
 * The hat is a loose object with weight. Nothing here knows about moves or
 * timing: it has gravity, air, and a head that touches it at both ends of the
 * brim. Whether it stays on, comes off or lands crooked follows from that.
 */
export interface Head {
  /** Both ends of the line the brim rests on. */
  a: { x: number; y: number };
  b: { x: number; y: number };
  /** Where the middle of the hat is when it sits properly. */
  x: number;
  y: number;
  /** Tilt in degrees, 0 = as drawn. */
  turn: number;
  scale: number;
}
export interface Hat { x: number; y: number; a: number; vx: number; vy: number; va: number; on: boolean }

const DEG = 180 / Math.PI;
const GRAVITY = 3400;
/** Wool is light: air slows it down, turning even more. */
const AIR = 0.9;
const AIR_SIDE = 6;
const AIR_TURN = 3;
/** Open at the bottom, so falling air turns it upright, like a parachute. */
const PARACHUTE = 0.011;
/** Resistance against turning, as the square of a length. */
const INERTIA = 205 ** 2;
const STIFF = 9000;
const DAMP = 105;
/** How hard the knit holds on before the hat comes off. */
const GRIP = 12000;
const RUB = 0.7;
/** Both ends of the brim, seen from the middle of the hat. */
const BRIM = [{ x: -250, y: 248 }, { x: 280, y: -62 }];
const STEPS = 4;

export const seated = (h: Head): Hat => ({ x: h.x, y: h.y, a: h.turn, vx: 0, vy: 0, va: 0, on: true });

/** How far the hat is above its place, in drawing units. */
export const lift = (hat: Hat, h: Head) => Math.hypot(hat.x - h.x, hat.y - h.y) * Math.sign(h.y - hat.y);

/** Moves the hat on by `dt` while the head goes from `from` to `to`. Returns how hard it hit the head. */
export function moveHat(hat: Hat, from: Head, to: Head, dt: number) {
  const step = dt / STEPS;
  const mix = (p: number, q: number, t: number) => p + (q - p) * t;
  let hit = 0;
  for (let i = 1; i <= STEPS; i++) {
    const t = i / STEPS;
    const ends = (['a', 'b'] as const).map((k) => ({
      x: mix(from[k].x, to[k].x, t), y: mix(from[k].y, to[k].y, t),
      vx: (to[k].x - from[k].x) / dt, vy: (to[k].y - from[k].y) / dt,
    }));
    const [a, b] = ends as [typeof ends[0], typeof ends[0]];
    const long = Math.hypot(b.x - a.x, b.y - a.y);
    const along = { x: (b.x - a.x) / long, y: (b.y - a.y) / long };
    const up = { x: along.y, y: -along.x };
    const scale = mix(from.scale, to.scale, t);
    let fx = -AIR_SIDE * hat.vx;
    let fy = GRAVITY - AIR * hat.vy;
    let turn = (-AIR_TURN * hat.va / DEG - PARACHUTE * Math.max(0, hat.vy) * Math.sin(hat.a / DEG)) * INERTIA;

    const [cos, sin] = [Math.cos(hat.a / DEG) * scale, Math.sin(hat.a / DEG) * scale];
    let touching = 0;
    let off = false;
    for (const end of BRIM) {
      const r = { x: end.x * cos - end.y * sin, y: end.x * sin + end.y * cos };
      const p = { x: hat.x + r.x, y: hat.y + r.y };
      const gap = (p.x - a.x) * up.x + (p.y - a.y) * up.y;
      // Speed of this end against the bit of head below it.
      const s = Math.min(1.2, Math.max(-0.2, ((p.x - a.x) * along.x + (p.y - a.y) * along.y) / long));
      const w = hat.va / DEG;
      const vx = hat.vx - w * r.y - mix(a.vx, b.vx, s);
      const vy = hat.vy + w * r.x - mix(a.vy, b.vy, s);
      const away = vx * up.x + vy * up.y;
      const slide = vx * along.x + vy * along.y;
      let press = 0;
      if (gap < 0 || hat.on) {
        press = -STIFF * gap - DAMP * away;
        if (gap < 0) touching++;
        if (!hat.on) press = Math.max(0, press);
        else if (press < -GRIP) off = true;
        if (!hat.on && away < -200) hit = Math.max(hit, -away);
      }
      const rub = Math.max(-1, Math.min(1, slide / 60)) * -RUB * Math.max(0, press);
      const px = up.x * press + along.x * rub;
      const py = up.y * press + along.y * rub;
      fx += px;
      fy += py;
      turn += r.x * py - r.y * px;
    }
    if (off) hat.on = false;
    // The head is inside the hat, so it can't slip off sideways once it is down.
    const home = { x: mix(from.x, to.x, t), y: mix(from.y, to.y, t) };
    const above = (hat.x - home.x) * up.x + (hat.y - home.y) * up.y;
    const inside = Math.max(0, 1 - Math.max(0, above) / (190 * scale));
    if (inside) {
      const drift = hat.vx - (to.x - from.x) / dt;
      fx += (-900 * (hat.x - home.x) - 130 * drift) * inside;
    }
    hat.vx += fx * step;
    hat.vy += fy * step;
    hat.va += (turn / INERTIA) * step * DEG;
    hat.x += hat.vx * step;
    hat.y += hat.vy * step;
    hat.a += hat.va * step;
    // Both ends down and quiet: the knit holds again.
    if (!hat.on && touching === 2 && Math.abs(hat.va) < 60) hat.on = true;
  }
  return hit;
}
