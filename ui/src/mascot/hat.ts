/**
 * Rigid-body simulation of the hat. Forces are gravity, air resistance and contact
 * with the head at both ends of the brim. Whether the hat stays on, comes off or
 * lands crooked results from these forces only.
 */
export interface Head {
  /** Both ends of the line the brim rests on. */
  a: { x: number; y: number };
  b: { x: number; y: number };
  /** Center of the hat when seated. */
  x: number;
  y: number;
  /** Tilt in degrees, 0 = as drawn. */
  turn: number;
  scale: number;
}
export interface Hat { x: number; y: number; a: number; vx: number; vy: number; va: number; on: boolean }

const DEG = 180 / Math.PI;
const GRAVITY = 3400;
/** Air resistance: vertical, sideways and against turning, per second. */
const AIR = 0.9;
const AIR_SIDE = 6;
const AIR_TURN = 3;
/** Falling turns the hat upright, because it is open at the bottom. */
const PARACHUTE = 0.011;
/** Moment of inertia per unit of mass, as a squared length. */
const INERTIA = 205 ** 2;
const STIFF = 9000;
const DAMP = 105;
/** Pull at which the hat comes off. */
const GRIP = 12000;
const RUB = 0.7;
/** Pulls the hat back to the angle of the head, per radian. */
const RIGHTING = 55;
/** Beyond this angle, in radians, a much stiffer pull applies: the hat never turns over. */
const TILT_LIMIT = 0.5;
const RIGHTING_HARD = 3000;
/** Largest angle to the head, in radians, at which the hat counts as seated again. */
const SEATED_WITHIN = 0.45;
/** Both ends of the brim, relative to the center of the hat. */
const BRIM = [{ x: -250, y: 248 }, { x: 280, y: -62 }];
/** Largest speed relative to the head, in drawing units per second, and largest turn, in degrees per second. */
const MAX_SPEED = 1450;
const MAX_TURN = 420;
const STEPS = 4;

export const seated = (h: Head): Hat => ({ x: h.x, y: h.y, a: h.turn, vx: 0, vy: 0, va: 0, on: true });

/** Distance from the hat to its seat, in drawing units. Negative if it is below. */
export const lift = (hat: Hat, h: Head) => Math.hypot(hat.x - h.x, hat.y - h.y) * Math.sign(h.y - hat.y);

/** Maps an angle in radians to -PI..PI. */
const wrap = (a: number) => a - 2 * Math.PI * Math.round(a / (2 * Math.PI));

/** Limits the speed of the hat relative to the head, so that it stays close however fast the head moves. */
export function limitHat(hat: Hat, from: Head, to: Head, dt: number) {
  const head = { x: (to.x - from.x) / dt, y: (to.y - from.y) / dt };
  const fast = Math.hypot(hat.vx - head.x, hat.vy - head.y);
  if (fast > MAX_SPEED) {
    hat.vx = head.x + ((hat.vx - head.x) / fast) * MAX_SPEED;
    hat.vy = head.y + ((hat.vy - head.y) / fast) * MAX_SPEED;
  }
  hat.va = Math.max(-MAX_TURN, Math.min(MAX_TURN, hat.va));
}

/**
 * Advances the hat by `dt` while the head moves from `from` to `to`. `grip` scales how
 * firmly it is held, 1 = normal. Returns the impact speed on the head, 0 if none.
 */
export function moveHat(hat: Hat, from: Head, to: Head, dt: number, grip = 1) {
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
      // Velocity of this end relative to the point of the head below it.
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
        else if (press < -GRIP * grip) off = true;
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
    const angle = wrap((hat.a - mix(from.turn, to.turn, t)) / DEG);
    const beyond = angle - Math.max(-TILT_LIMIT, Math.min(TILT_LIMIT, angle));
    turn -= (RIGHTING * angle + RIGHTING_HARD * beyond + (beyond ? 70 * hat.va / DEG : 0)) * INERTIA;
    // The head is inside the hat, which prevents it from slipping off sideways.
    const home = { x: mix(from.x, to.x, t), y: mix(from.y, to.y, t) };
    const above = (hat.x - home.x) * up.x + (hat.y - home.y) * up.y;
    // With a firmer grip the pull also acts from further away.
    const inside = Math.max(grip > 1 ? 0.5 : 0, 1 - Math.max(0, above) / (190 * scale));
    if (inside) {
      const drift = hat.vx - (to.x - from.x) / dt;
      fx += (-900 * grip * (hat.x - home.x) - 130 * Math.sqrt(grip) * drift) * inside;
    }
    hat.vx += fx * step;
    hat.vy += fy * step;
    hat.va += (turn / INERTIA) * step * DEG;
    hat.x += hat.vx * step;
    hat.y += hat.vy * step;
    hat.a += hat.va * step;
    // The contact points are symmetric, so contact alone would also accept an upside-down hat.
    if (!hat.on && touching === 2 && Math.abs(angle) < SEATED_WITHIN && Math.abs(hat.va) < 60) hat.on = true;
  }
  return hit;
}
