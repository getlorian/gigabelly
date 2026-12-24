/**
 * Belly between your fingers. He sticks to the floor and stretches like slime,
 * comes loose when you pull hard enough and then hangs from the spot you hold
 * him by, swinging. Let go and he is a soft, bottom-heavy body: edges of the
 * window press him flat before they throw him back, and he rocks until he stands.
 * He gets home the way he came down: in jumps.
 * Works in pixels and knows nothing about drawing.
 */
export interface Spot { x: number; y: number }
export interface Box extends Spot { w: number }
export type Phase = 'rest' | 'stuck' | 'held' | 'flying' | 'dazed' | 'home';

const GRAVITY = 2700;
const FASTEST = 2600;
/** How far he stretches before he comes loose, in widths of his box. */
const HOLD = 0.5;
const DAZED = 1.7;
/** Middle of his body inside his box, and how far it reaches, in widths. */
export const MIDDLE = { x: 0.505, y: 0.56 };
const REACH = { side: 0.44, down: 0.34, up: 0.46 };
/** Pressed flat for about a tenth of a second, and gives back a good half of the speed. */
const SOFT = 30 ** 2;
const LOSS = 2 * 0.17 * 30;
const RUB = 0.13;
/** Further over than this he never goes, or the hat would be under him. */
const OVER = 1;
const CROUCH = 0.26;
/** One jump along the floor. */
const HOP = 270;
const clamp = (v: number, most: number) => Math.max(-most, Math.min(most, v));
const turned = (p: Spot, a: number): Spot => ({ x: p.x * Math.cos(a) - p.y * Math.sin(a), y: p.x * Math.sin(a) + p.y * Math.cos(a) });

export class Fling {
  phase: Phase = 'rest';
  /** Middle of his body, and its speed. */
  at: Spot = { x: 0, y: 0 };
  v: Spot = { x: 0, y: 0 };
  /** Radians, clockwise. */
  tilt = 0;
  spin = 0;
  /** How far he is stretched while his feet stick, in widths. */
  pull: Spot = { x: 0, y: 0 };
  /** Longer (above 0) or flatter (below) than usual. */
  stretch = 0;
  /** Speed of the last bump, in widths per second. `n` counts them. */
  jolt = { x: 0, y: 0, n: 0 };
  /** What the edges push into him: the drawing stays outside by as much. */
  #dent: Spot = { x: 0, y: 0 };
  #touch = { x: false, y: false };
  #hand: Spot = { x: 0, y: 0 };
  /** The spot he is held by, seen from his middle, and where that is now. */
  #grip: Spot = { x: 0, y: 0 };
  #hook: Spot = { x: 0, y: 0 };
  #hookV: Spot = { x: 0, y: 0 };
  #c = 0;
  #air = 0;

  static middle = (b: Box): Spot => ({ x: b.x + b.w * MIDDLE.x, y: b.y + b.w * MIDDLE.y });

  grab(hand: Spot, home: Box) {
    const fresh = this.phase === 'rest';
    if (fresh) this.at = Fling.middle(home);
    this.#hand = hand;
    this.#hook = { ...hand };
    this.#hookV = fresh ? { x: 0, y: 0 } : { ...this.v };
    this.#grip = turned({ x: hand.x - this.at.x, y: hand.y - this.at.y }, -this.tilt);
    this.#dent = { x: 0, y: 0 };
    this.#go(fresh ? 'stuck' : 'held');
  }
  /** Jumps at something himself, and a little too far. */
  pounce(prey: Spot, home: Box) {
    if (this.phase !== 'rest') return;
    this.at = Fling.middle(home);
    const x = prey.x + Math.sign(prey.x - this.at.x) * home.w * 0.75 - this.at.x;
    const time = 0.42 + Math.abs(x) / 1600;
    this.v = { x: clamp(x / time, FASTEST), y: clamp((prey.y - this.at.y) / time - (GRAVITY * time) / 2, 1900) };
    this.#dent = { x: 0, y: 0 };
    this.#go('flying');
  }
  move(hand: Spot) { this.#hand = hand; }
  drop() {
    if (this.phase === 'stuck') this.#go('rest');
    else if (this.phase === 'held') {
      // What the hand did counts, not where he hung at that moment.
      const fast = Math.hypot(this.#hookV.x, this.#hookV.y);
      const k = fast > FASTEST ? FASTEST / fast : 1;
      this.v = { x: this.#hookV.x * k, y: this.#hookV.y * k };
      this.#go('flying');
    }
    this.pull = { x: 0, y: 0 };
  }
  /** Something else needs him: straight home. */
  recall() {
    if (this.phase === 'stuck') this.drop();
    else if (this.phase !== 'rest' && this.phase !== 'home') this.#go('home');
  }
  /** Where to draw the middle of his body. */
  get spot(): Spot { return { x: this.at.x - this.#dent.x, y: this.at.y - this.#dent.y }; }

  #go(p: Phase) { this.phase = p; this.#c = 0; this.#air = 0; }
  #bump(x: number, y: number, w: number) { this.jolt = { x: x / w, y: y / w, n: this.jolt.n + 1 }; }

  step(dt: number, home: Box, room: { w: number; h: number }) {
    this.#c += dt;
    if (this.phase === 'rest') return;
    if (this.phase === 'stuck') this.#stuck(home);
    else if (this.phase === 'held') this.#hang(dt, home.w, room);
    else if (this.phase === 'home') this.#leap(dt, home, room);
    else this.#fly(dt, home.w, room);
    if (Math.abs(this.tilt) > OVER && this.phase !== 'stuck') this.spin -= ((this.tilt - clamp(this.tilt, OVER)) * 700 + this.spin * 9) * dt;
    this.spin = clamp(this.spin, 13);
    this.tilt += this.spin * dt;
  }

  #stuck(home: Box) {
    const w = home.w;
    this.at = Fling.middle(home);
    this.v = { x: 0, y: 0 };
    this.tilt = this.spin = 0;
    this.pull = { x: (this.#hand.x - this.#hook.x) / w, y: (this.#hand.y - this.#hook.y) / w };
    if (Math.hypot(this.pull.x, this.pull.y) < HOLD) return;
    this.pull = { x: 0, y: 0 };
    this.#go('held');
  }

  #hang(dt: number, w: number, room: { w: number; h: number }) {
    // The hand may leave the window, he can't.
    const hand = { x: Math.max(0, Math.min(room.w, this.#hand.x)), y: Math.max(0, Math.min(room.h, this.#hand.y)) };
    const [h, hv] = [this.#hook, this.#hookV];
    const ax = (hand.x - h.x) * 1600 - hv.x * 80;
    hv.x += ax * dt;
    hv.y += ((hand.y - h.y) * 1600 - hv.y * 80) * dt;
    h.x += hv.x * dt;
    h.y += hv.y * dt;
    // A pendulum. Held at the side he hangs crooked, but never upside down: the hat.
    const g = this.#grip;
    const long = Math.max(0.3 * w, Math.hypot(g.x, g.y));
    const hangs = clamp(-Math.atan2(g.x, Math.max(0.25 * w, -g.y)), 0.6);
    this.spin += ((-GRAVITY * Math.sin(this.tilt - hangs) + clamp(ax, 9000) * Math.cos(this.tilt)) / long - 3.6 * this.spin) * dt;
    const r = turned(g, this.tilt);
    const to = { x: h.x - r.x, y: h.y - r.y };
    this.v = { x: clamp((to.x - this.at.x) / dt, FASTEST), y: clamp((to.y - this.at.y) / dt, FASTEST) };
    this.at = to;
    this.stretch = 0.12 + Math.min(0.2, this.spin ** 2 * 0.004 + Math.abs(hv.y) / 9000);
  }

  #fly(dt: number, w: number, room: { w: number; h: number }) {
    const { at, v } = this;
    const [sin, cos] = [Math.sin(this.tilt), Math.cos(this.tilt)];
    // Lying on his side he is as wide as he is usually tall.
    const side = w * Math.hypot(REACH.side * cos, REACH.down * sin);
    const down = w * Math.hypot(REACH.side * sin, REACH.down * cos);
    const over = {
      x: at.x < side ? at.x - side : Math.max(0, at.x - (room.w - side)),
      y: at.y < REACH.up * w ? at.y - REACH.up * w : Math.max(0, at.y - (room.h - down)),
    };
    // Let go half outside: pushed back in, not shot across the room.
    const most = 0.32 * w;
    for (const a of ['x', 'y'] as const) if (Math.abs(over[a]) > most) {
      at[a] -= over[a] - clamp(over[a], most);
      over[a] = clamp(over[a], most);
    }
    let twist = 0;
    let ground = 0;
    for (const a of ['x', 'y'] as const) {
      const d = over[a];
      if (d && !this.#touch[a] && v[a] * d > 0 && Math.abs(v[a]) > 150) this.#bump(a === 'x' ? v.x : 0, a === 'y' ? v.y : 0, w);
      this.#touch[a] = !!d;
      if (!d) continue;
      // The flatter, the harder it gets.
      const force = SOFT * d * (1 + 3 * (d / (0.2 * w)) ** 2) + LOSS * v[a];
      if (force * d <= 0) continue;
      v[a] -= force * dt;
      if (a === 'x') twist -= (force / w) * 0.22;
      else if (d > 0) ground = force;
    }
    v.y += GRAVITY * dt;
    v.x -= v.x * 0.15 * dt;
    if (ground) {
      // The floor holds his feet back while the rest of him goes on.
      const rub = Math.min(Math.abs(v.x), RUB * ground * dt) * Math.sign(v.x);
      v.x -= rub;
      twist += (rub / dt / w) * 1.1;
    }
    this.spin += (twist - this.tilt * (over.y > 0 ? 95 : 20) - this.spin * (over.y > 0 ? 4 : 1)) * dt;
    at.x += v.x * dt;
    at.y += v.y * dt;
    this.#dent = { x: clamp(over.x, most), y: clamp(over.y, most) };
    const pressed = this.#dent.y / (0.72 * w);
    // Falling makes him long, the floor makes him flat, a wall squeezes him upwards.
    this.stretch = over.y ? -Math.abs(pressed) : Math.abs(this.#dent.x) / w * 0.9 + clamp((Math.abs(v.y) - Math.abs(v.x) * 0.6) / 8000, 0.2);
    const quiet = over.y > 0 && Math.hypot(v.x, v.y) < 45 && Math.abs(this.tilt) < 0.14 && Math.abs(this.spin) < 0.9;
    if (this.phase === 'flying' && (quiet || this.#c > 7)) this.#go('dazed');
    else if (this.phase === 'dazed' && this.#c > DAZED) this.#go('home');
  }

  /** Crouch, jump, land; as often as it takes. The last one ends exactly at home. */
  #leap(dt: number, home: Box, room: { w: number; h: number }) {
    const { at, v } = this;
    const goal = Fling.middle(home);
    const floor = room.h - REACH.down * home.w;
    this.spin += (-this.tilt * 130 - this.spin * 17) * dt;
    if (this.#air <= 0) {
      this.#dent = { x: 0, y: 0 };
      const ready = Math.min(1, this.#c / CROUCH);
      this.stretch = -0.2 * Math.sin((ready * Math.PI) / 2);
      if (ready < 1) return;
      const far = goal.x - at.x;
      const last = Math.abs(far) <= HOP * 1.25 || goal.y < floor - home.w;
      this.#to = last ? null : { x: at.x + (Math.sign(far) * Math.abs(far)) / Math.ceil(Math.abs(far) / HOP), y: floor };
      const to = this.#to ?? goal;
      const rise = Math.max(0, at.y - to.y) + home.w * 0.55;
      this.#air = Math.sqrt((2 * rise) / GRAVITY) + Math.sqrt((2 * (rise + to.y - at.y)) / GRAVITY);
    }
    // Home may move under him (scrolling), so he keeps aiming; standing still it is one plain arc.
    const to = this.#to ?? goal;
    const left = this.#air;
    v.x = (to.x - at.x) / left;
    v.y = (to.y - at.y) / left - (GRAVITY * left) / 2;
    const part = Math.min(dt, left);
    at.x += v.x * part;
    at.y += v.y * part + (GRAVITY * part * part) / 2;
    this.#air = left - dt;
    this.stretch = Math.min(0.2, Math.abs(v.y) / 7000);
    if (this.#air > 0) return;
    this.#bump(0, v.y + GRAVITY * part, home.w);
    this.at = { ...to };
    this.v = { x: 0, y: 0 };
    this.#c = 0;
    if (this.#to) return;
    this.tilt = this.spin = this.stretch = 0;
    this.#go('rest');
  }
  #to: Spot | null = null;
}
