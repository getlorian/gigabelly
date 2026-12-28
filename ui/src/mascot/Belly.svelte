<script lang="ts">
  /**
   * Belly, the default mascot: a clay body with a pixel bite, a black beanie and one
   * floating block. Vector drawing in the coordinates of the original artwork.
   *
   * Design constraints:
   * - The eyes are always the same black pills. They only move, narrow and blink.
   * - No mouth, brows, tears or other additions. The color never changes.
   * - The block stays at its place next to the bite.
   * - Only the body is soft. Hat, eyes and block move, turn and scale evenly, but are
   *   never squashed or slanted.
   *
   * All movement comes from a spring simulation. Scenes (moves.ts) only set targets and
   * apply impulses; position and speed are never reset. The hat, the block and the
   * crumbs are separate bodies with their own velocity.
   */
  import { onMount, untrack } from 'svelte';
  import { prefersReducedMotion } from 'svelte/motion';
  import { tone } from '../brand';
  import { animate } from '../frames';
  import type { MascotProps, Mood } from './index';
  import { lift, limitHat, moveHat, seated, type Hat, type Head } from './hat';
  import { BLOCK, DUET, FLIGHT, reactionsFor, SCENES, shuffled, type Look, type Scene, type Stage } from './moves';

  let { fullness, mood, pokes = 0, drift, bait = 0, pull, press, flex, jolt, watch, cue, tilt = 0, bare = false, rehearse, tiny = false }: MascotProps & {
    /** Omits the knit texture and stitches, which are unreadable in the smallest app icons. */
    tiny?: boolean;
    /** Plays this scene instead of a random reaction. For previews and tests. */
    rehearse?: Scene;
  } = $props();
  const id = $props.id();
  const url = (n: string) => `url(#${id}-${n})`;
  const part = (v: number) => Math.min(1, Math.max(0, v));

  /** Spring per animated value: stiffness `k`, damping `c`. */
  const SPRINGS = {
    full: { k: 60, c: 7 },
    tall: { k: 170, c: 11 },
    lean: { k: 90, c: 11 },
    hop: { k: 260, c: 17 },
    eyeX: { k: 420, c: 34 },
    eyeY: { k: 420, c: 34 },
    lidL: { k: 900, c: 50 },
    lidR: { k: 900, c: 50 },
    jelly: { k: 130, c: 5.5 },
    /** Stretch from outside forces, added to `tall`. */
    slime: { k: 230, c: 8 },
  };
  type Part = keyof typeof SPRINGS;
  const parts = Object.keys(SPRINGS) as Part[];
  const rest = (full: number): Record<Part, number> => ({ full: part(full), tall: 1, lean: 0, hop: 0, eyeX: 0, eyeY: 0, lidL: 1, lidR: 1, jelly: 0, slime: 0 });
  let v = $state.raw(untrack(() => rest(mood === 'swallowing' ? fullness - 0.28 : fullness)));
  // The animation loop can run briefly after the component is destroyed, so it reads a copy of the props.
  let now = untrack(() => ({ fullness, mood, drift, bait, pull, press, flex, watch, tilt }));
  $effect.pre(() => { now = { fullness, mood, drift, bait, pull, press, flex, watch, tilt }; });
  let cued = 0;
  $effect.pre(() => {
    if (!cue || cue.n === cued) return;
    cued = cue.n;
    doing = { mood: 'duet', scene: DUET[cue.act], c: 0, poked: true };
  });
  let bumps = untrack(() => jolt?.n ?? 0);
  $effect.pre(() => {
    if (!jolt || jolt.n === bumps) return;
    bumps = jolt.n;
    const { x, y } = jolt;
    untrack(() => bump(x, y));
  });
  $effect.pre(() => {
    const n = pokes;
    const wish = rehearse;
    if (n > 0) untrack(() => react(n, wish));
  });
  let time = $state.raw(0);
  const speed = Object.fromEntries(parts.map((p) => [p, 0])) as Record<Part, number>;

  let svg: SVGSVGElement;
  const mouse = { x: 0, y: 0, near: 0, at: -99 };
  const onpointermove = (e: PointerEvent) => { if (!now.watch) follow(e.clientX, e.clientY); };
  function follow(x: number, y: number) {
    const b = svg.getBoundingClientRect();
    // The box of a turned drawing is larger, but has the same center.
    const unit = (now.tilt ? svg.clientWidth : b.width) / SHEET.w;
    const [cos, sin] = [Math.cos(now.tilt), Math.sin(now.tilt)];
    const [ox, oy] = [x - b.left - b.width / 2, y - b.top - b.height / 2];
    const dx = ox * cos + oy * sin - (655 - SHEET.x - SHEET.w / 2) * unit;
    const dy = oy * cos - ox * sin - (485 - SHEET.y - SHEET.h / 2) * unit;
    const d = Math.hypot(dx, dy) || 1;
    const far = Math.min(1, d / 150);
    Object.assign(mouse, { x: (dx / d) * far, y: (dy / d) * far, near: part(1.6 - d / (PAGE.w * unit)), at: time });
  }

  // Idle behavior: gaze direction without a pointer nearby, and blinking.
  let glance = { x: 0, y: 0, until: 0 };
  let blink = { at: 1.5, twice: false };
  const between = (a: number, b: number) => a + Math.random() * (b - a);
  /** Pending impulses. They are applied over a few frames instead of all at once. */
  const push = Object.fromEntries(parts.map((p) => [p, 0])) as Record<Part, number>;
  const kick = (p: Part, by: number) => (push[p] += by * 1.25);

  /** Current scene. The scene of the mood resumes after a reaction. */
  let doing: { mood: Mood; scene: Scene | null; c: number; poked: boolean } = { mood: 'scanning', scene: null, c: 0, poked: false };
  let waiting: Scene | null = null;
  /** Scale of the block carried above the head, 0 when it is at its usual place. */
  let carried = 0;
  /** How far the hat has slid down, and the target, 0 to 1. */
  let slid = 0;
  let slips = 0;
  const nextScene = shuffled();
  const nextReaction = shuffled();
  let side = 1;
  function react(count: number, wish?: Scene) {
    side = time - mouse.at < 5 && mouse.x < 0 ? -1 : 1;
    // Every poke adds an impulse to the current motion.
    kick('tall', -1.5);
    kick('lean', -38 * side);
    kick('jelly', 320);
    // The reaction scene waits until the previous one has played long enough to be seen.
    waiting = wish ?? nextReaction(reactionsFor(count, doing.mood));
    answer();
  }
  function answer() {
    if (!waiting || (doing.poked && doing.c < Math.min(0.9, doing.scene!.for * 0.6))) return;
    doing = { ...doing, scene: waiting, c: 0, poked: true };
    waiting = null;
  }
  const within = (v: number, most: number) => Math.max(-most, Math.min(most, v));
  /** Collision, in widths per second. Body and hat keep their momentum. */
  function bump(x: number, y: number) {
    kick('tall', y ? -within(Math.abs(y) * 0.45, 4.2) : within(Math.abs(x) * 0.25, 2.4));
    kick('lean', within(x * 14, 110));
    kick('jelly', within(Math.hypot(x, y) * 130, 1200));
    if (!loose) return;
    const hat = { ...loose, vx: loose.vx + within(x * 260, 1100), vy: loose.vy + within(y * 200, 1200) };
    // A wall hit lifts the hat off the head. After a ceiling hit it keeps moving up.
    if (Math.abs(x) > 3) hat.vy -= within(Math.abs(x) * 170, 1100);
    if (hat.vy < -400) hat.on = false;
    loose = hat;
  }
  let phase = 0;
  let depth = 0.012;
  let told = false;
  /** How far the block is pulled towards the bite, 0 to 1. */
  let lured = 0;
  /** Current rise of the body. Rate-limited, otherwise the hat would be left behind. */
  let stood = 0;

  /** State of the hat after being launched off screen: rising, or waiting above. */
  let gone: '' | 'rises' | 'waits' = untrack(() => (mood === 'arriving' ? 'waits' : ''));
  function doff() {
    if (!loose) return;
    loose = { ...loose, vx: -170, vy: -3700, va: -95, on: false };
    gone = 'rises';
  }
  function don(n: Values, high = SKY) {
    if (!gone) return;
    loose = { x: seat(shape(n)).x, y: -high, a: -14, vx: 0, vy: 1100, va: 25, on: false };
    gone = '';
  }

  function act(n: Values, dt: number): Values {
    const { fullness, mood } = now;
    // 'poked' does not replace the current mood: the reaction plays on top of it.
    if (mood !== 'poked' && mood !== doing.mood) {
      doing = { mood, scene: null, c: 0, poked: false };
      kick('tall', -1.4);
    }
    answer();
    // The swallowing scene plays once, then 'stuffed' takes over.
    const tells = doing.mood === 'swallowing' && told ? 'stuffed' : doing.mood;
    if (doing.mood !== 'swallowing') told = false;
    const scenes = SCENES[tells as keyof typeof SCENES] as Scene[] | undefined;
    if (doing.scene && doing.c >= doing.scene.for) doing = { ...doing, scene: null, c: 0, poked: false };
    if (!doing.scene && scenes) {
      doing.scene = nextScene(scenes);
      told = doing.mood === 'swallowing';
    }
    lured = carried = slips = 0;
    doing.c += dt;
    const { c, scene } = doing;
    const to = rest(fullness);

    if (time > glance.until) {
      glance = Math.random() < 0.3 ? { ...BLOCK, until: time + between(0.7, 1.5) } : { x: between(-1, 1), y: between(-0.7, 0.7), until: time + between(0.6, 2.6) };
    }
    const idle: Look = time - mouse.at < 2.5 ? mouse : glance;
    let breath = { depth: 0.012, pace: 1.7 };
    const stage: Stage = {
      c, to, kick, side, idle,
      once: (at) => c - dt < at && c >= at,
      you: time - mouse.at < 6 ? mouse : { x: -0.1, y: 0.35 * Math.cos(now.tilt) },
      near: mouse.near,
      breathe: (depth, pace) => (breath = { depth, pace }),
      bait: now.bait,
      lure: (much) => (lured = much),
      feed: () => feed(n),
      doff,
      don: (high) => don(n, high),
      slip: (much) => (slips = much),
      carry: (big) => (carried = big),
    };
    let look = idle;
    if (scene) {
      look = scene.play(stage);
      // The body leans slightly in the direction of the gaze.
      to.lean += look.x * 2.5;
    } else if (doing.mood === 'scanning') {
      look = c % 0.9 < 0.6 ? BLOCK : { x: 0.7, y: -0.1 };
      if (c % 0.9 >= 0.62 && (c % 0.9) - dt < 0.62) kick('tall', -1.3);
    } else if (doing.mood === 'spitting') {
      look = BLOCK;
      if (c < 1.3 && c % 0.2 >= 0.05 && (c % 0.2) - dt < 0.05) {
        kick('tall', 0.9);
        spit(n);
      }
    }
    if (doing.mood === 'jumping') {
      look = { x: -0.5, y: 0.7 };
      to.lidL = to.lidR = 1.15;
    }
    // A smaller body has to rise further to look over the same edge.
    if (doing.mood === 'peeking') to.hop += Math.max(0, 1 - shape(n).size) * 600;
    stood += Math.max(-1600 * dt, Math.min(750 * dt, to.hop - stood));
    to.hop = stood;
    // Look at the hat while it is in the air.
    if (loose && !loose.on && up > 45 && doing.mood !== 'newyear') {
      const f = shape(n).put(643, 518);
      const [dx, dy] = [loose.x - f.x, loose.y - f.y];
      const d = Math.hypot(dx, dy) || 1;
      look = { x: (dx / d) * 1.2, y: (dy / d) * 1.2 };
      to.lidL = to.lidR = 1.12;
      // Move the head under the hat.
      to.lean += Math.max(-9, Math.min(9, (loose.x - seat(shape(n)).x) * 0.09));
    }
    if (doing.mood === 'held') {
      const p = now.pull;
      if (p && (p.x || p.y)) {
        // The feet stay on the floor while the head follows the pointer.
        to.lean = within(Math.atan2(p.x, 0.62) * DEG * 1.1, 40);
        to.slime = Math.max(-0.3, Math.min(0.6, -p.y * 1.4 + Math.abs(p.x) * 0.35));
      }
    }
    if (now.press !== undefined) to.slime = now.press;
    // While sliding, the top lags behind the bottom and the eyes look ahead.
    if (now.drift && (now.drift.x || now.drift.y)) {
      const { x, y } = now.drift;
      const going = Math.min(1, Math.hypot(x, y) * 1.6);
      to.lean -= 26 * x;
      to.tall -= 0.12 * y;
      look = { x: look.x + (Math.sign(x) - look.x) * going, y: look.y + (y - look.y) * going };
    }
    to.eyeX = look.x * 40;
    to.eyeY = look.y * 30;
    // Accumulated, so that a change of pace does not make the breathing jump.
    phase += breath.pace * dt;
    depth += (breath.depth - depth) * Math.min(1, dt * 4);
    to.tall += depth * Math.sin(phase);

    if (time > blink.at + 0.11) {
      blink = { at: time + (blink.twice ? 0.12 : between(1.6, 5)), twice: !blink.twice && Math.random() < 0.25 };
    }
    if (time > blink.at) to.lidL = to.lidR = 0.1;
    // Soft tissue lags behind the body.
    to.jelly = -speed.tall * 14 - speed.hop * 0.05 + speed.full * 90;
    if (now.flex) to.jelly += (now.flex.tip - now.flex.mid) * 420;
    return to;
  }

  onMount(() => {
    if (prefersReducedMotion.current) return;
    let before = 0;
    const STEP = 1 / 120;
    const run = (ms: number) => {
      let left = Math.min(0.05, (ms - (before || ms)) / 1000);
      before = ms;
      if (now.watch) follow(now.watch.x, now.watch.y);
      const next = { ...v };
      while (left > 0) {
        const dt = Math.min(STEP, left);
        left -= dt;
        time += dt;
        const to = act(next, dt);
        for (const p of parts) {
          const force = push[p] * Math.min(1, dt * 20);
          push[p] -= force;
          speed[p] += force;
          speed[p] += ((to[p] - next[p]) * SPRINGS[p].k - speed[p] * SPRINGS[p].c) * dt;
          next[p] += speed[p] * dt;
        }
        // External pressure acts faster than the spring, but the spring keeps the resulting speed.
        if (now.press !== undefined) {
          const by = within((now.press - next.slime) * Math.min(1, dt * 45), 4 * dt);
          next.slime += by;
          speed.slime = Math.max(-5, Math.min(5, by / dt));
        }
        // The feet never go below the floor.
        if (next.hop < 0) {
          next.hop = 0;
          if (speed.hop < -60) kick('tall', speed.hop / 260);
          speed.hop = 0;
        }
        // Limits the speed that many quick pokes can add up to.
        for (const [p, most] of [['tall', 3.5], ['hop', 1900], ['lean', 150]] as const) speed[p] = Math.min(most, Math.max(-most, speed[p]));
        next.jelly = Math.min(110, Math.max(-45, next.jelly));
        wearHat(next, dt);
        moveBlock(next, dt);
        moveCrumbs(dt);
        moveBites(dt);
      }
      v = next;
    };
    const calm = () => now.press === undefined && !now.flex && !now.pull?.x && !now.pull?.y && !now.drift?.x && !now.drift?.y
      && Math.abs(speed.hop) < 30 && Math.abs(speed.lean) < 12 && Math.abs(speed.tall) < 0.4;
    return animate(run, calm);
  });
  $effect(() => {
    // With reduced motion the size still follows the disk usage, without animation.
    if (prefersReducedMotion.current) v = rest(fullness);
  });

  type Values = Record<Part, number>;
  /**
   * Bends the soft body sideways: x of a drawing point after bending. The shift is
   * zero at the pivot and grows towards both ends; the tip lags behind the middle.
   */
  function bent(x: number, y: number) {
    const f = flex;
    if (!f) return x;
    // 695 is the middle of the body, as in `MIDDLE` of fling.ts.
    const s = Math.min(1.15, Math.abs(y - 695 - f.pivot * PAGE.w) / 700);
    return x + PAGE.w * (f.mid * s ** 2 + (f.tip - f.mid) * s ** 3);
  }
  /** Bends every point of a path. Works for absolute commands that take x y pairs. */
  const bend = (path: string) => path.replace(/(-?[\d.]+)\s+(-?[\d.]+)/g, (_, x: string, y: string) => `${n(bent(+x, +y))} ${n(+y)}`);
  /** Shape of the soft body for a set of values, and where the solid things sit on it. */
  function shape(n: Values) {
    /** Exaggeration for an empty (`thin`) and a full (`fat`) disk, 0 to 1. */
    const thin = part((0.5 - n.full) / 0.5);
    const fat = 0.7 * part((n.full - 0.78) / 0.22);
    const g = 155 * (Math.max(0.42, Math.min(n.full, 0.8)) - 0.8) + 215 * fat ** 1.2;
    const size = 1 - 0.3 * thin + 0.12 * fat;
    // Soft limit: resistance grows with the amount of squash or stretch.
    const bend = n.tall < 1 ? 0.23 : 0.19;
    const tall = 1 + bend * Math.tanh((n.tall - 1) / bend) + n.slime;
    const slant = Math.tan((n.lean * Math.PI) / 180);
    /** Maps a drawing point to its position on the deformed body. */
    const put = (x: number, y: number) => ({
      x: 620 + ((bent(x, y) - 620) * size) / Math.sqrt(tall) - (y - 1125) * size * tall * slant,
      y: 1125 - n.hop + (y - 1125) * size * tall,
    });
    return { fat, g, size, tall, put };
  }
  /** Seat of the hat. Two points on the head define its position and tilt. `low` slides it down, 0 to 1. */
  function seat({ size, put }: ReturnType<typeof shape>, low = 0): Head {
    // At `low` = 1 the brim ends just below the eyes.
    const [a, b] = [put(150 + 185 * low, 598 + 62 * low), put(680 + 268 * low, 288 + 334 * low)];
    const turn = (Math.atan2(b.y - a.y, b.x - a.x) - Math.atan2(-310, 530)) * DEG;
    // Halfway to the exact width: covers the head without visibly growing.
    const wide = Math.hypot(b.x - a.x, b.y - a.y) / 614;
    const scale = size + (wide - size) * 0.5;
    // Offset from the brim to the center of mass of the hat.
    const [cos, sin] = [Math.cos(turn / DEG) * scale, Math.sin(turn / DEG) * scale];
    return { a, b, x: (a.x + b.x) / 2 - 15 * cos + 93 * sin, y: (a.y + b.y) / 2 - 15 * sin - 93 * cos, turn, scale };
  }
  const DEG = 180 / Math.PI;
  const GRAVITY = 3100;

  /** The part of the drawing that takes up space in the layout. */
  const PAGE = { x: 0, y: -10, w: 1260, h: 1180 };
  /**
   * The SVG itself is much larger, to leave room for the hat and crumbs in flight. WebKit
   * only repaints inside the box of a moving SVG, regardless of `overflow`.
   */
  const SKY = 3300;
  const AIR = $derived({ left: 450, top: mood === 'newyear' || mood === 'arriving' || mood === 'feasting' ? SKY + 300 : 900, right: 650, bottom: 140 });
  const SHEET = $derived({ x: PAGE.x - AIR.left, y: PAGE.y - AIR.top, w: PAGE.w + AIR.left + AIR.right, h: PAGE.h + AIR.top + AIR.bottom });
  const wide = (v: number) => `${(v / PAGE.w) * 100}%`;
  // Negative margins cancel the extra size, so the layout only sees PAGE.
  const fit = $derived(`width:${wide(SHEET.w)};margin:${[AIR.top, AIR.right, AIR.bottom, AIR.left].map((v) => wide(-v)).join(' ')}`);

  // Far out of view if the hat arrives later.
  let loose = $state.raw<Hat | null>(untrack(() => (gone ? { x: 600, y: -9 * SKY, a: 0, vx: 0, vy: 0, va: 0, on: false } : null)));
  let head: Head | null = null;
  /** The hat holds on more firmly while the body is carried or thrown. */
  const HELD_GRIP = 6;
  /** Height of the hat above its place. */
  let up = 0;
  function wearHat(n: Values, dt: number) {
    // The hat returns whenever the show ends, even if interrupted.
    if (gone && now.mood !== 'newyear' && now.mood !== 'arriving') don(n);
    if (gone && loose) {
      head = seat(shape(n));
      up = 0;
      if (gone === 'waits') return;
      const { x, y, a, vx, vy, va } = loose;
      loose = { ...loose, x: x + vx * dt, y: y + vy * dt, a: a + va * dt, vy: vy + 900 * dt };
      if (y < -SKY) gone = 'waits';
      return;
    }
    // Only the seat moves down. The hat follows through its own physics.
    slid += within(slips - slid, (slips > slid ? 1.8 : 5) * dt);
    const to = seat(shape(n), slid);
    const next = { ...(loose ?? seated(to)) };
    const hit = moveHat(next, head ?? to, to, dt, now.press === undefined ? 1 : HELD_GRIP);
    // Recovers from a numerical failure instead of losing the hat.
    if (Number.isFinite(next.x + next.y + next.a + next.vx + next.vy + next.va)) limitHat(next, head ?? to, to, dt);
    else Object.assign(next, seated(to));
    // The landing hat pushes the body.
    if (hit) {
      kick('tall', -hit / 3200);
      kick('jelly', hit * 0.08);
    }
    up = lift(next, to);
    head = to;
    loose = next;
  }

  /** The block, relative to its place next to the bite. */
  let block = $state.raw({ x: 0, y: 0, a: 0, scale: 1, vx: 0, vy: 0, vs: 0 });
  function moveBlock(n: Values, dt: number) {
    const b = { ...block };
    if (carried) {
      // Follows the top of the hat.
      const s = shape(n);
      const [on, home] = [seat(s), s.put(980, 304)];
      const to = { x: (on.x + 60 * on.scale - home.x) / s.size, y: (on.y - 150 * on.scale - home.y) / s.size - 42 * b.scale };
      b.vx += ((to.x - b.x) * 240 - b.vx * 25) * dt;
      b.vy += ((to.y - b.y) * 240 - b.vy * 25) * dt;
      b.vs += ((carried - b.scale) * 90 - b.vs * 13) * dt;
      b.x += b.vx * dt;
      b.y += b.vy * dt;
      b.scale += b.vs * dt;
      block = b;
      return;
    }
    const c = doing.c % 0.9;
    const scanning = doing.mood === 'scanning' && !doing.poked;
    const goes = scanning && c > 0.28;
    const drawn = scanning ? 0 : lured;
    const eaten = scanning && c > 0.6;
    // After being swallowed, a new block grows at the usual place.
    if (b.scale < 0.05 && !eaten) Object.assign(b, { x: 30, y: -26, vx: 0, vy: 0 });
    const k = goes ? 260 : 70;
    b.vx += (((goes ? -58 : -58 * drawn) - b.x) * k - b.vx * (goes ? 22 : 11)) * dt;
    b.vy += (((goes ? 122 : 60 * drawn) - b.y) * k - b.vy * (goes ? 22 : 11)) * dt;
    b.vs += (((eaten ? 0 : 1) - b.scale) * 700 - b.vs * 48) * dt;
    b.x += b.vx * dt;
    b.y += b.vy * dt;
    b.scale = Math.max(0, b.scale + b.vs * dt);
    block = b;
  }

  /** A block that leaves the bite, falls and fades. */
  type Crumb = { id: number; x: number; y: number; a: number; vx: number; vy: number; va: number; age: number };
  let crumbs = $state.raw<Crumb[]>([]);
  let crumbId = 0;
  function spit(n: Values) {
    const from = shape(n).put(925, 400);
    crumbs = [...crumbs, { id: crumbId++, ...from, a: 0, vx: between(150, 620), vy: between(-1350, -950), va: between(-260, 420), age: 0 }];
  }
  /** A block thrown from the side so that it lands in the bite. */
  type Bite = { id: number; x: number; y: number; a: number; vx: number; vy: number; va: number; left: number };
  let bites = $state.raw<Bite[]>([]);
  function feed(n: Values) {
    const to = shape(n).put(915, 395);
    const from = { x: between(1650, 1850), y: between(500, 950) };
    const fall = GRAVITY * 0.8;
    bites = [...bites, { id: crumbId++, ...from, a: between(-90, 90), vx: (to.x - from.x) / FLIGHT, vy: (to.y - from.y) / FLIGHT - (fall * FLIGHT) / 2, va: between(-260, 260), left: FLIGHT }];
  }
  function moveBites(dt: number) {
    if (!bites.length) return;
    bites = bites.filter((b) => b.left > 0).map((b) => ({ ...b, x: b.x + b.vx * dt, y: b.y + b.vy * dt, a: b.a + b.va * dt, vy: b.vy + GRAVITY * 0.8 * dt, left: b.left - dt }));
  }
  function moveCrumbs(dt: number) {
    if (!crumbs.length) return;
    crumbs = crumbs.filter((b) => b.age < 1.3).map((b) => ({ ...b, x: b.x + b.vx * dt, y: b.y + b.vy * dt, a: b.a + b.va * dt, vy: b.vy + GRAVITY * 0.8 * dt, age: b.age + dt }));
  }

  const form = $derived(shape(v));
  /** Anchor points for accessories: two points on the bare head, and the origin of blown air. */
  const spots = $derived({ left: form.put(395, 372), right: form.put(565, 326), lips: form.put(700 + v.eyeX * 0.35, 672 + v.eyeY * 0.35) });
  const { fat, g, size, tall } = $derived(form);
  const soft = $derived(0.35 + 0.9 * fat);
  // The sides wobble by different amounts.
  const r = $derived(g + v.jelly * soft);
  const l = $derived(g + v.jelly * soft * 0.7);
  const hat = $derived.by(() => {
    const h = seat(form);
    const now = loose ?? seated(h);
    // The higher the hat, the more of its inside is visible.
    const high = part(lift(now, h) / 260);
    return { ...now, scale: h.scale, open: high * (2 - high) };
  });
  /**
   * Path of the far half of the brim. It is drawn behind the head and the rest of the
   * hat in front, so that the head appears inside the hat. x runs along the brim, y is
   * the visible depth.
   */
  const mouth = (inset: number, deep: number) => {
    const w = 322 - inset;
    const d = Math.max(0, deep * hat.open - inset * 0.9);
    return `M${-w} -30 C${-w} ${d * 0.72} ${-w * 0.56} ${d} 0 ${d} C${w * 0.56} ${d} ${w} ${d * 0.72} ${w} -30Z`;
  };
  // Ribs of the lining, converging towards the crown.
  const liningRibs = $derived(hat.open < 0.01 ? '' : Array.from({ length: 19 }, (_, i) => {
    const a = ((i + 0.5) / 19) * Math.PI;
    const [x, y] = [-Math.cos(a) * 300, Math.sin(a) * 118 * hat.open];
    return `M${n(x)} ${n(y)}Q${n(x * 0.86)} ${n(y * 0.5 - 14)} ${n(x * 0.7)} -40`;
  }).join(''));
  const face = $derived(form.put(643, 518));
  // A fixed point relative to the bite, so the block moves with the body.
  const home = $derived(form.put(980, 304));
  const outline = $derived(`M185 560 C222 473 325 372 480 330 C600 297 770 262 862 318 C886 332 892 346 893 366 L895 382 Q896 395 909 396
    L955 399 Q977 402 979 422 L981 452 Q982 466 996 467 L1016 470 Q1032 473 1043 487
    C${1110 + r * 0.3 + 150 * fat} ${575 - 90 * fat} ${1185 + r} ${690 - 60 * fat} ${1185 + r} ${835 - 20 * fat} C${1185 + r} ${1000 + 30 * fat} ${1100 + r * 0.8} ${1085 + 41 * fat} 920 ${1112 + 14 * fat}
    C760 ${1138 - 12 * fat} 420 1138 250 1117 C${150 - l * 0.5} 1104 ${80 - l * 0.6} 1050 ${78 - l * 0.6} 962
    C${78 - l * 0.6} ${870 - 90 * fat} ${190 - 90 * fat} ${800 - 25 * fat} 188 757 C186 720 138 700 139 650 C140 610 168 600 185 560Z`);
  const body = $derived(!flex ? outline : bend(outline));

  const BITE = [
    'M860 344 Q862 330 876 334 Q892 344 893 366 L896 396 L866 414 Q860 414 860 404Z M949 430 Q950 416 962 408 L979 404 L982 466 L956 494 Q950 496 950 484Z',
    'M868 415 L897 396 L972 400 Q966 414 950 424 L880 424 Q864 424 868 415Z M958 495 L983 467 L1030 474 L1050 494 Q1020 508 975 506 Q954 504 958 495Z',
  ] as const;
  const bite = $derived(!flex ? BITE : BITE.map(bend));
  const CUFF = 'M136 398 C230 335 380 240 560 170 C625 148 690 215 693 262 C694 282 680 284 655 290 C500 350 330 490 160 605 C140 622 120 600 108 575 C90 520 96 440 136 398Z';
  const cuffShade = $derived(!flex ? CUFF : bend(CUFF));
  type P = [number, number];
  const at = (t: number, a: P, b: P, c: P, d: P): P =>
    [0, 1].map((i) => (1 - t) ** 3 * a[i]! + 3 * (1 - t) ** 2 * t * b[i]! + 3 * (1 - t) * t * t * c[i]! + t ** 3 * d[i]!) as P;
  const upper = (t: number) => at(t, [116, 432], [230, 330], [380, 240], [610, 168]);
  const lower = (t: number) => at(t, [132, 606], [330, 490], [500, 350], [688, 280]);
  const n = (v: number) => v.toFixed(1);
  const cuffRibs = Array.from({ length: 23 }, (_, i) => {
    const t = (i + 0.6) / 23.2;
    const [a, b] = [upper(t), lower(t)];
    return `M${n(a[0])} ${n(a[1])}Q${n((a[0] + b[0]) / 2 - 12)} ${n((a[1] + b[1]) / 2 - 2)} ${n(b[0])} ${n(b[1])}`;
  }).join('');
  const domeRibs = Array.from({ length: 11 }, (_, i) => {
    const t = (i + 0.7) / 11.4;
    const e = upper(t);
    // The ribs fan out from the crown.
    return `M277 154Q${n(277 + (e[0] - 277) * 0.62 - 26 + 40 * t)} ${n(154 + (e[1] - 154) * 0.28 - 14 * t)} ${n(e[0])} ${n(e[1])}`;
  }).join('');

</script>

<svelte:window {onpointermove} />

{#snippet cube()}
  <path d="M962 256 L1006 264 Q1027 268 1026 290 L1022 326 Q1019 342 1005 350 Q996 354 980 351 L948 344 Q931 340 932 321 L936 284 Q938 272 948 264 Q954 256 962 256Z" fill={tone('#ffa070')} />
  <path d="M950 281 L998 289 Q1010 291 1009 303 L1005 338 Q1003 351 990 350 L948 342 Q933 338 934 322 L938 291 Q940 280 950 281Z" fill={url('cube')} />
{/snippet}

<svg bind:this={svg} viewBox="{SHEET.x} {SHEET.y} {SHEET.w} {SHEET.h}" style={fit} aria-hidden="true">
  <defs>
    <linearGradient id="{id}-skin" x1="0.35" y1="0" x2="0.55" y2="1">
      <stop offset="0" stop-color={tone('#ff8450')} /><stop offset="0.5" stop-color={tone('#ff7139')} /><stop offset="1" stop-color={tone('#ea5520')} />
    </linearGradient>
    <radialGradient id="{id}-rim" cx="0.47" cy="0.52" r="0.6">
      <stop offset="0.68" stop-color={tone('#ffc09c')} stop-opacity="0" /><stop offset="1" stop-color={tone('#ffc09c')} stop-opacity="0.75" />
    </radialGradient>
    <radialGradient id="{id}-shine"><stop offset="0" stop-color={tone('#ffb088')} stop-opacity="0.6" /><stop offset="1" stop-color={tone('#ffb088')} stop-opacity="0" /></radialGradient>
    <radialGradient id="{id}-dent"><stop offset="0" stop-color={tone('#c23f10')} stop-opacity="0.62" /><stop offset="1" stop-color={tone('#c23f10')} stop-opacity="0" /></radialGradient>
    <linearGradient id="{id}-step" x1="0" y1="0" x2="0.3" y2="1"><stop offset="0" stop-color={tone('#ee6430')} /><stop offset="1" stop-color={tone('#c94312')} /></linearGradient>
    <linearGradient id="{id}-cube" x1="0.2" y1="0" x2="0.4" y2="1"><stop offset="0" stop-color={tone('#ff7a44')} /><stop offset="1" stop-color={tone('#d94d18')} /></linearGradient>
    <linearGradient id="{id}-dome" x1="0.3" y1="0" x2="0.6" y2="1"><stop offset="0" stop-color="#46424a" /><stop offset="1" stop-color="#1d1b20" /></linearGradient>
    <linearGradient id="{id}-cuff" x1="0.35" y1="0.2" x2="0.62" y2="0.85"><stop offset="0" stop-color="#4b474f" /><stop offset="0.55" stop-color="#35323a" /><stop offset="1" stop-color="#19171c" /></linearGradient>
    {#if hat.open > 0.01}
      <linearGradient id="{id}-brim" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#38343d" /><stop offset="0.6" stop-color="#625c68" /><stop offset="1" stop-color="#4b474f" /></linearGradient>
      <linearGradient id="{id}-lining" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0b0a0d" /><stop offset="0.35" stop-color="#19171c" /><stop offset="1" stop-color="#48434d" /></linearGradient>
      <clipPath id="{id}-inmouth"><path d={mouth(30, 142)} /></clipPath>
    {/if}
    <clipPath id="{id}-in"><path d={body} /></clipPath>
    <clipPath id="{id}-incuff"><path d={CUFF} /></clipPath>
  </defs>

  <ellipse data-ground cx="620" cy="1128" rx={((500 + g * 0.8) * size) / Math.sqrt(tall) * (1 - v.hop / 900)} ry="30" fill="#000" opacity={tilt || mood === 'jumping' || mood === 'flying' || mood === 'leaping' || (mood === 'held' && !pull?.x && !pull?.y) ? 0 : 0.2 * Math.max(0, 1 - v.hop / 400)} />
  {#if hat.open > 0.01 && !bare}
    <g data-loose="hat" transform="translate({hat.x} {hat.y}) rotate({hat.a}) scale({hat.scale}) translate(-400 -350) translate(409 436) rotate(-30)">
      <path d={mouth(0, 142)} fill={url('brim')} />
      <path d={mouth(30, 142)} fill={url('lining')} />
      <path d={liningRibs} clip-path={url('inmouth')} fill="none" stroke="#0b0a0d" stroke-opacity="0.6" stroke-width="8" stroke-linecap="round" />
    </g>
  {/if}
  <g transform="translate(620 {1125 - v.hop}) skewX({-v.lean}) scale({size / Math.sqrt(tall)} {size * tall}) translate(-620 -1125)">
    <path d={body} fill={url('skin')} />
    <g clip-path={url('in')}>
      <ellipse cx={flex ? bent(720, 400) : 720} cy="400" rx="330" ry="190" fill={url('shine')} />
      <ellipse cx={flex ? bent(190, 752) : 190} cy="752" rx="230" ry="120" fill={url('dent')} />
      <path d={body} fill={url('rim')} />
      <!-- Bite: shaded walls and lit ledges. -->
      <path d={bite[0]} fill={url('step')} />
      <path d={bite[1]} fill={tone('#ffae86')} />
      <!-- Shadow of the hat, softened by stacking thin strokes. -->
      <g opacity={bare ? 0 : hat.on ? 1 : hat.y < -400 ? 0 : 0.35} class="shade">{#each [108, 96, 84, 72, 60, 48, 36, 24, 12] as w (w)}<path d={cuffShade} fill="none" stroke={tone('#8f2a08')} stroke-opacity="0.05" stroke-width={w} />{/each}</g>
    </g>

  </g>
    <g transform="translate({face.x + v.eyeX * size} {face.y + v.eyeY * size}) rotate({v.lean * 0.6}) scale({size}) translate(-643 -518)">
      {#each [[519, 534, 'lidL'], [768, 503, 'lidR']] as const as [x, y, lid] (x)}
        {const h = $derived(Math.max(14, 136 * v[lid]))}
        <rect x="-34" y={-h / 2} width="68" height={h} rx={Math.min(34, h / 2)} fill="#17130f" transform="translate({x} {y}) rotate(-13)" />
      {/each}
    </g>

    <g data-loose="hat" transform="translate({hat.x} {hat.y}) rotate({hat.a}) scale({hat.scale}) translate(-400 -350)" opacity={bare ? 0 : 1}><g id="{id}-hat" data-hat>
      <path d="M136 410 C134 300 165 165 250 153 Q268 150 277 156 C330 104 480 112 570 176 L400 330Z" fill={url('dome')} />
      {#if !tiny}<path d={domeRibs} fill="none" stroke="#141216" stroke-opacity="0.75" stroke-width="9" stroke-linecap="round" />{/if}
      <path d={CUFF} fill={url('cuff')} />
      {#if !tiny}<g clip-path={url('incuff')}>
        <path d={cuffRibs} fill="none" stroke="#121014" stroke-opacity="0.7" stroke-width="9" stroke-linecap="round" />
        <path d={cuffRibs} fill="none" stroke="#716b77" stroke-opacity="0.28" stroke-width="4" transform="translate(10 -5)" />
      </g>{/if}
      <g transform="translate(289 345) rotate(-27)">
        <rect x="-45" y="-45" width="90" height="90" rx="12" fill="#c4f36b" />
        {#if !tiny}<rect x="-37" y="-37" width="74" height="74" rx="7" fill="none" stroke="#7fa832" stroke-width="3" stroke-dasharray="8 6" />
        <g transform="rotate(12)" fill="#17130f"><rect x="-23" y="-21" width="15" height="42" rx="7.5" /><rect x="8" y="-21" width="15" height="42" rx="7.5" /></g>{/if}
    </g>
    </g></g>

  {#each Object.entries(spots) as [name, p] (name)}<rect data-spot={name} x={p.x - 1} y={p.y - 1} width="2" height="2" fill="none" />{/each}
  <g data-loose="block" transform="translate({home.x + block.x * size} {home.y + block.y * size + 12 * Math.sin(time * 1.4)}) rotate({5 * Math.sin(time * 0.9) + Math.max(-15, block.x * 0.25) * Math.max(0, 1 - Math.abs(block.y) / 200)}) scale({size * block.scale}) translate(-980 -304)">{@render cube()}</g>
  {#each crumbs as b (b.id)}
    <g transform="translate({b.x} {b.y}) rotate({b.a}) scale({size * Math.min(0.9, 0.35 + b.age * 3)}) translate(-980 -304)" opacity={Math.min(1, (1.3 - b.age) * 3)}>{@render cube()}</g>
  {/each}
  {#each bites as b (b.id)}
    <g transform="translate({b.x} {b.y}) rotate({b.a}) scale({size * Math.min(0.9, b.left * 7, (FLIGHT - b.left) * 9)}) translate(-980 -304)">{@render cube()}</g>
  {/each}
</svg>

<style>
  /* The surrounding button has the right size. The oversized SVG must not catch clicks. */
  svg { display: block; height: auto; max-width: none; pointer-events: none; }
  [data-ground] { transition: opacity 0.12s; }
  .shade { transition: opacity 0.2s; }
</style>
