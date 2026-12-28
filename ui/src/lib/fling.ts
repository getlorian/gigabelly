/**
 * Physics of picking up and throwing the mascot. While the feet stick to the floor it
 * stretches; pulled far enough it comes loose and swings from the held point. When
 * released it is a soft, bottom-heavy body that bounces off the edges of the window,
 * comes to rest and returns home in jumps. Units are pixels, independent of the drawing.
 */
export interface Spot { x: number; y: number }
export interface Box extends Spot { w: number }
export type Phase = 'rest' | 'stuck' | 'held' | 'flying' | 'dazed' | 'home';

const GRAVITY = 2700;
const FASTEST = 2600;
/** Stretch at which the feet come loose, in widths of the box. */
const HOLD = 0.5;
/** Seconds spent dazed before returning home. */
const DAZED = 1.7;
/** Center of the body inside its box, and its extents from there, in widths. */
export const MIDDLE = { x: 0.505, y: 0.56 };
const REACH = { side: 0.44, down: 0.34, up: 0.46 };
/** Edge contact: lasts about 0.1 s and returns slightly more than half of the speed. */
const SOFT = 30 ** 2;
const LOSS = 2 * 0.17 * 30;
const RUB = 0.13;
/** Largest tilt in radians. Beyond it the hat would end up below the body. */
const OVER = 1;
/** Seconds of crouching before a jump. */
const CROUCH = 0.26;
/**
 * Soft-body bending. `mid` is driven by the acceleration of the held point, `tip`
 * follows `mid`, so a shake travels through the body as a wave.
 */
const FLEX = { drive: 0.34, k: 150, c: 9, tipK: 210, tipC: 12, most: 0.24 };
/** Spring of `stretch` while held. */
const LENGTH = { k: 190, c: 10, rest: 0.14 };
/** Length of one jump along the floor. */
const HOP = 270;
const clamp = (v: number, most: number) => Math.max(-most, Math.min(most, v));
const turned = (p: Spot, a: number): Spot => ({ x: p.x * Math.cos(a) - p.y * Math.sin(a), y: p.x * Math.sin(a) + p.y * Math.cos(a) });

export class Fling {
  phase: Phase = 'rest';
  /** Center of the body, and its velocity. */
  at: Spot = { x: 0, y: 0 };
  v: Spot = { x: 0, y: 0 };
  /** Radians, clockwise. */
  tilt = 0;
  spin = 0;
  /** Stretch while the feet stick to the floor, in widths. */
  pull: Spot = { x: 0, y: 0 };
  /** Relative change in height: above 0 is longer, below 0 is flatter. */
  stretch = 0;
  /**
   * Sideways displacement of the body relative to `pivot`, in widths, in the
   * body's own frame. `pivot` is the height of the fixed point, measured from the
   * middle of the body in widths (positive is down).
   */
  flex = { mid: 0, tip: 0, pivot: 0 };
  #flexV = { mid: 0, tip: 0 };
  #stretchV = 0;
  /** Speed of the last bump, in widths per second. `n` counts them. */
  jolt = { x: 0, y: 0, n: 0 };
  /** Penetration into the edges. The drawing is moved back by this amount. */
  #dent: Spot = { x: 0, y: 0 };
  #touch = { x: false, y: false };
  #hand: Spot = { x: 0, y: 0 };
  /** The held point relative to the center of the body, and its current position and velocity. */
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
    this.#stretchV = 0;
    this.#grip = turned({ x: hand.x - this.at.x, y: hand.y - this.at.y }, -this.tilt);
    this.#dent = { x: 0, y: 0 };
    this.#go(fresh ? 'stuck' : 'held');
  }
  /** Jumps at `prey`, slightly overshooting. */
  pounce(prey: Spot, home: Box) {
    if (this.phase !== 'rest') return;
    this.at = Fling.middle(home);
    const x = prey.x + Math.sign(prey.x - this.at.x) * home.w * 0.75 - this.at.x;
    const time = 0.42 + Math.abs(x) / 1600;
    this.v = { x: clamp(x / time, FASTEST), y: clamp((prey.y - this.at.y) / time - (GRAVITY * time) / 2, 1900) };
    this.#dent = { x: 0, y: 0 };
    this.#go('flying');
  }
  /** Falls from above the window and comes to rest at home. Stays out of view for `wait` seconds. */
  enter(home: Box, wait = 0) {
    const to = Fling.middle(home);
    this.at = { x: to.x, y: -home.w * 0.7 };
    this.v = { x: 0, y: (-GRAVITY * wait) / 2 };
    this.#go('flying');
    this.#enters = true;
  }
  #enters = false;
  move(hand: Spot) { this.#hand = hand; }
  drop() {
    if (this.phase === 'stuck') this.#go('rest');
    else if (this.phase === 'held') {
      // The throw uses the velocity of the hand, not that of the swinging body.
      const fast = Math.hypot(this.#hookV.x, this.#hookV.y);
      const k = fast > FASTEST ? FASTEST / fast : 1;
      this.v = { x: this.#hookV.x * k, y: this.#hookV.y * k };
      this.#go('flying');
    }
    this.pull = { x: 0, y: 0 };
  }
  /** Ends any interaction and returns home. */
  recall() {
    if (this.phase === 'stuck') this.drop();
    else if (this.phase !== 'rest' && this.phase !== 'home') this.#go('home');
  }
  /** Where to draw the center of the body. */
  get spot(): Spot { return { x: this.at.x - this.#dent.x, y: this.at.y - this.#dent.y }; }

  #go(p: Phase) { this.#enters = false; this.phase = p; this.#c = 0; this.#air = 0; }
  #bump(x: number, y: number, w: number) { this.jolt = { x: x / w, y: y / w, n: this.jolt.n + 1 }; }

  step(dt: number, home: Box, room: { w: number; h: number }) {
    this.#c += dt;
    if (this.phase === 'rest') return;
    if (this.phase === 'stuck') this.#stuck(home);
    else if (this.phase === 'held') this.#hang(dt, home.w, room);
    else if (this.phase === 'home') this.#leap(dt, home, room);
    // The floor is at home, and there is no ceiling yet.
    else if (this.#enters) this.#fly(dt, home.w, { w: room.w, h: Fling.middle(home).y + REACH.down * home.w });
    else this.#fly(dt, home.w, room);
    if (Math.abs(this.tilt) > OVER && this.phase !== 'stuck') this.spin -= ((this.tilt - clamp(this.tilt, OVER)) * 700 + this.spin * 9) * dt;
    this.spin = clamp(this.spin, 13);
    this.tilt += this.spin * dt;
    this.#bend(dt, home.w);
  }

  /** Acceleration felt by the body in this step, in pixels per second squared, without gravity. */
  #felt: Spot = { x: 0, y: 0 };
  #bend(dt: number, w: number) {
    const { flex, tilt } = this;
    const v = this.#flexV;
    const side = this.#felt.x * Math.cos(tilt) + this.#felt.y * Math.sin(tilt);
    this.#felt = { x: 0, y: 0 };
    // Bounded, so that very fast shaking saturates instead of tearing the shape apart.
    const goal = -FLEX.most * Math.tanh((side / w) * (FLEX.drive / FLEX.k) / FLEX.most);
    v.mid += ((goal - flex.mid) * FLEX.k - v.mid * FLEX.c) * dt;
    v.tip += ((flex.mid * 1.25 - flex.tip) * FLEX.tipK - v.tip * FLEX.tipC) * dt;
    flex.mid = clamp(flex.mid + v.mid * dt, 0.3);
    flex.tip = clamp(flex.tip + v.tip * dt, 0.38);
    // Held: fixed at the hand. Standing: fixed at the feet.
    const pivot = this.phase === 'held' ? this.#grip.y / w : this.phase === 'flying' ? 0 : REACH.down;
    flex.pivot += (pivot - flex.pivot) * Math.min(1, dt * 9);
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
    // The pointer may leave the window, the body may not.
    const hand = { x: Math.max(0, Math.min(room.w, this.#hand.x)), y: Math.max(0, Math.min(room.h, this.#hand.y)) };
    const [h, hv] = [this.#hook, this.#hookV];
    const ax = (hand.x - h.x) * 1600 - hv.x * 80;
    const ay = (hand.y - h.y) * 1600 - hv.y * 80;
    hv.x += ax * dt;
    hv.y += ay * dt;
    this.#felt = { x: ax, y: ay };
    h.x += hv.x * dt;
    h.y += hv.y * dt;
    // Pendulum. The rest angle depends on the held point and is limited, so that the body never hangs upside down.
    const g = this.#grip;
    const long = Math.max(0.3 * w, Math.hypot(g.x, g.y));
    const hangs = clamp(-Math.atan2(g.x, Math.max(0.25 * w, -g.y)), 0.6);
    this.spin += ((-GRAVITY * Math.sin(this.tilt - hangs) + clamp(ax, 6500) * Math.cos(this.tilt)) / long - 3.6 * this.spin) * dt;
    const r = turned(g, this.tilt);
    const to = { x: h.x - r.x, y: h.y - r.y };
    this.v = { x: clamp((to.x - this.at.x) / dt, FASTEST), y: clamp((to.y - this.at.y) / dt, FASTEST) };
    this.at = to;
    // The body hangs from the hand: pulling up makes it longer, pushing down shorter.
    const along = ax * Math.sin(this.tilt) - ay * Math.cos(this.tilt);
    const goal = LENGTH.rest + 0.24 * Math.tanh(along / w / 90) + Math.min(0.1, this.spin ** 2 * 0.002);
    this.#stretchV += ((goal - this.stretch) * LENGTH.k - this.#stretchV * LENGTH.c) * dt;
    this.stretch = Math.max(-0.2, Math.min(0.46, this.stretch + this.#stretchV * dt));
  }

  #fly(dt: number, w: number, room: { w: number; h: number }) {
    const { at, v } = this;
    const [sin, cos] = [Math.sin(this.tilt), Math.cos(this.tilt)];
    // Extents of the tilted body.
    const side = w * Math.hypot(REACH.side * cos, REACH.down * sin);
    const down = w * Math.hypot(REACH.side * sin, REACH.down * cos);
    const over = {
      x: at.x < side ? at.x - side : Math.max(0, at.x - (room.w - side)),
      y: !this.#enters && at.y < REACH.up * w ? at.y - REACH.up * w : Math.max(0, at.y - (room.h - down)),
    };
    // Released partly outside the window: move back in without gaining speed.
    const most = 0.32 * w;
    for (const a of ['x', 'y'] as const) if (Math.abs(over[a]) > most) {
      at[a] -= over[a] - clamp(over[a], most);
      over[a] = clamp(over[a], most);
    }
    let twist = 0;
    const before = { ...v };
    let ground = 0;
    for (const a of ['x', 'y'] as const) {
      const d = over[a];
      if (d && !this.#touch[a] && v[a] * d > 0 && Math.abs(v[a]) > 150) this.#bump(a === 'x' ? v.x : 0, a === 'y' ? v.y : 0, w);
      this.#touch[a] = !!d;
      if (!d) continue;
      // Resistance grows with compression.
      const force = SOFT * d * (1 + 3 * (d / (0.2 * w)) ** 2) + LOSS * v[a];
      if (force * d <= 0) continue;
      v[a] -= force * dt;
      if (a === 'x') twist -= (force / w) * 0.22;
      else if (d > 0) ground = force;
    }
    this.#felt = { x: (v.x - before.x) / dt, y: (v.y - before.y) / dt };
    v.y += GRAVITY * dt;
    v.x -= v.x * 0.15 * dt;
    if (ground) {
      // Floor friction acts on the feet and tips the body forward.
      const rub = Math.min(Math.abs(v.x), RUB * ground * dt) * Math.sign(v.x);
      v.x -= rub;
      twist += (rub / dt / w) * 1.1;
    }
    this.spin += (twist - this.tilt * (over.y > 0 ? 95 : 20) - this.spin * (over.y > 0 ? 4 : 1)) * dt;
    at.x += v.x * dt;
    at.y += v.y * dt;
    this.#dent = { x: clamp(over.x, most), y: clamp(over.y, most) };
    const pressed = this.#dent.y / (0.72 * w);
    // Falling lengthens the body, the floor flattens it, walls squeeze it upwards.
    this.stretch = over.y ? -Math.abs(pressed) : Math.abs(this.#dent.x) / w * 0.9 + clamp((Math.abs(v.y) - Math.abs(v.x) * 0.6) / 8000, 0.2);
    const quiet = over.y > 0 && Math.hypot(v.x, v.y) < 45 && Math.abs(this.tilt) < 0.14 && Math.abs(this.spin) < 0.9;
    if (this.#enters && quiet) this.#settle();
    else if (this.phase === 'flying' && (quiet || this.#c > 7)) this.#go('dazed');
    else if (this.phase === 'dazed' && this.#c > DAZED) this.#go('home');
  }

  /** Repeats crouch, jump and landing. The last jump ends exactly at home. */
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
    // Re-aimed every step, because home may move while scrolling.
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
    if (!this.#to) this.#settle();
  }
  #settle() {
    this.at = this.spot;
    this.v = { x: 0, y: 0 };
    this.#dent = { x: 0, y: 0 };
    this.tilt = this.spin = this.stretch = 0;
    this.flex = { mid: 0, tip: 0, pivot: 0 };
    this.#flexV = { mid: 0, tip: 0 };
    this.#go('rest');
  }
  #to: Spot | null = null;
}
