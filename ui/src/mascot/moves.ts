/**
 * Mascot animations. A mood is a set of short scenes, a poke triggers one of several
 * reactions, and `shuffled` avoids immediate repeats. A new scene is added as an
 * entry in one of the lists.
 */
export interface Pose {
  /** Body height: 1 = at rest, below 1 squashed, above 1 stretched. */
  tall: number;
  lean: number;
  hop: number;
  /** Left and right eyelids, 1 = open. */
  lidL: number;
  lidR: number;
  /** Lagging wobble of the belly. */
  jelly: number;
  /** Fill from eating, 0 to 1. */
  full: number;
  /** External stretch (above 0) or squash (below 0). */
  slime: number;
}
export type Look = { x: number; y: number };

export interface Stage {
  /** Seconds into this scene. */
  c: number;
  to: Pose;
  /** Returns true once, when the scene passes this second. */
  once: (at: number) => boolean;
  kick: (part: keyof Pose, by: number) => void;
  /** Direction of the user, or straight ahead after a period without input. */
  you: Look;
  /** Pointer proximity, 0 to 1. */
  near: number;
  /** Side of the last poke: -1 left, 1 right. */
  side: number;
  /** Default gaze direction when idle. */
  idle: Look;
  breathe: (depth: number, pace: number) => void;
  /** Pointer proximity to the watched button, 0 to 1. */
  bait: number;
  /** Pulls the block toward the mouth, 0 to 1. Releases automatically. */
  lure: (much: number) => void;
  /** Lifts the block above the head at `big` times its size. */
  carry: (big: number) => void;
  /** Slides the hat over the eyes, 0 to 1. Resets automatically. */
  slip: (much: number) => void;
  /** Launches the hat into the sky, where it stays until `don` drops it back. */
  doff: () => void;
  /** `high`: height it falls from, in drawing units. Its fall takes about 1 s per 1450. */
  don: (high?: number) => void;
  /** Throws a block that arrives after `FLIGHT` seconds. */
  feed: () => void;
}
/** `play` returns the gaze direction. */
export interface Scene { name: string; for: number; play: (s: Stage) => Look }

export const BLOCK: Look = { x: 1, y: -0.75 };
const eyes = (s: Stage, open: number) => { s.to.lidL = s.to.lidR = open; };
const jump = (s: Stage, how: number) => { s.kick('hop', 1700 * how); s.kick('tall', 2.6 * how); };
const at = (x: number, y: number): Look => ({ x, y });
/** Hop offsets when rising behind an edge: hat only, half the eyes, full face. */
const HAT = 0, HALF = 255, FACE = 430;
/** Flight time of a returned block in seconds. */
export const FLIGHT = 0.6;
/** Shared intro of the swallowing scenes: relief, then all blocks come back. */
const MEALS = [1.5, 2.05, 2.5, 2.85, 3.1];
const FED = MEALS.at(-1)! + FLIGHT;
function refill(s: Stage): Look {
  for (const m of MEALS) {
    if (s.once(m)) s.feed();
    if (s.once(m + FLIGHT)) {
      s.kick('tall', -2);
      s.kick('jelly', 520);
    }
  }
  const eaten = MEALS.filter((m) => s.c > m + FLIGHT).length / MEALS.length;
  s.to.full += -0.28 + 0.36 * eaten;
  if (s.c < 1.35) {
    // Relieved while empty.
    s.to.tall = 1.04;
    s.to.lean = 5 * Math.sin(s.c * 3);
    eyes(s, 0.45);
    s.breathe(0.03, 3);
    return at(-0.3, -0.3);
  }
  eyes(s, 1.18);
  s.to.lean = s.c < 2.1 ? -6 : 3;
  return at(1, -0.2);
}

/**
 * New Year timeline in seconds after midnight. Party.svelte times the paper hat,
 * horn and fireworks from the same values.
 */
export const SHOW = {
  hat: 1.7,
  horn: 2.6,
  /** Horn blows as [start, duration]. */
  blows: [[4.2, 0.3], [5, 0.3], [6.2, 1.3]] as const,
  wild: 7.6,
  year: 9,
  /** Eyes close to make a wish. The sky shows it at `granted`. */
  wish: 11.5,
  granted: 13.4,
  /** Returns to the usual composure. */
  sober: 16.4,
  don: 16.5,
  drop: 17.4,
  end: 20.9,
};

/** Seconds at which the files thrown by Welcome.svelte reach the bite. */
export const FEAST = Array.from({ length: 26 }, (_, i) => 0.9 + 1.9 * (i / 25) ** 0.72);

export const SCENES: Record<'arriving' | 'feasting' | 'starving' | 'snacking' | 'guilty' | 'innocent' | 'stuffed' | 'peeking' | 'asking' | 'glad' | 'eager' | 'letdown' | 'sneaking' | 'caught' | 'held' | 'flying' | 'dazed' | 'swallowing' | 'leaping' | 'slipping' | 'posing' | 'found' | 'craving' | 'catching' | 'munching' | 'lifting' | 'duet' | 'blinded' | 'hunting' | 'aloof' | 'dozing' | 'woken' | 'countdown' | 'newyear' | 'hanging' | 'startled' | 'sly', Scene[]> = {
  starving: [
    { name: 'hops for the block, sighs', for: 5.4, play: (s) => {
      if (s.once(1) || s.once(1.55)) jump(s, 0.72);
      s.to.lean = s.c > 0.6 && s.c < 2.6 ? 4 : 0;
      s.to.tall = s.c > 4 ? 0.92 : 1.01;
      eyes(s, s.c > 4.2 ? 0.78 : s.c > 2.6 ? 1.12 : 1);
      s.breathe(0.012, 1.2);
      return s.c < 2.6 ? BLOCK : s.c < 4 ? s.you : at(0.15, 0.9);
    } },
    { name: 'sneaks up on it', for: 6, play: (s) => {
      // Creeps closer, freezes when watched, leaps and misses.
      const watched = s.c > 1.7 && s.c < 2.5;
      s.to.lean = s.c < 3.4 ? Math.min(s.c, 2.6) * 3.6 : 0;
      s.to.tall = s.c < 3.4 ? 0.93 : s.c > 4 ? 0.88 : 1;
      if (s.once(3.4)) jump(s, 1.15);
      eyes(s, s.c > 4.3 ? 0.7 : watched ? 1.15 : 0.8);
      s.breathe(0.006, 2);
      return watched ? s.you : s.c < 4.1 ? BLOCK : at(-0.3, 0.9);
    } },
    { name: 'faints, wakes up to food', for: 5.6, play: (s) => {
      const out = Math.min(1, s.c / 2.2);
      const awake = s.c > 3.5;
      s.to.tall = awake ? 1.03 : 1 - 0.14 * out;
      s.to.lean = awake ? 5 : -6 * out;
      eyes(s, awake ? 1.15 : 1 - 0.9 * out);
      if (s.once(3.5)) jump(s, 0.6);
      return awake ? BLOCK : at(-0.4, 0.4 + 0.5 * out);
    } },
  ],
  snacking: [
    { name: 'bounces', for: 3.72, play: (s) => {
      for (let beat = 0.001; beat < 3.7; beat += 0.62) if (s.once(beat)) jump(s, 0.55);
      s.to.lean = Math.sin((s.c * Math.PI) / 0.62) * 6;
      return s.idle;
    } },
    { name: 'chews, eyes half shut', for: 3.6, play: (s) => {
      s.to.tall = 0.985 + 0.028 * Math.sin(s.c * 13);
      s.to.lean = 3 * Math.sin(s.c * 1.7);
      eyes(s, s.c < 2.8 ? 0.62 : 1.08);
      return s.c < 2.8 ? at(-0.2, 0.3) : BLOCK;
    } },
    { name: 'two steps left, two steps right', for: 3.6, play: (s) => {
      for (const b of [0.2, 0.55, 1.9, 2.25]) if (s.once(b)) jump(s, 0.62);
      s.to.lean = s.c < 0.1 ? 0 : s.c < 1.7 ? -9 : 9;
      if (s.once(0.9) || s.once(2.6)) s.kick('tall', -2);
      return at(s.c < 1.7 ? -0.8 : 0.8, -0.2);
    } },
  ],
  guilty: [
    { name: 'checks the block, checks you, slides away', for: 5.2, play: (s) => {
      const { c } = s;
      s.to.tall = 0.93 - 0.1 * s.near;
      s.to.lean = c < 3.5 ? -7 - 5 * s.near : 5;
      eyes(s, c > 1.75 && c < 2.1 ? 1.15 : 0.92);
      if (s.once(2.1)) s.kick('tall', -2.2);
      s.breathe(0.022, 5);
      return c < 1.3 ? at(-1, 0.15) : c < 1.75 ? BLOCK : c < 2.1 ? s.you : c < 3.5 ? at(-1, 0.35) : c < 3.9 ? s.you : at(0.9, 0.5);
    } },
    { name: 'pretends to sleep', for: 6, play: (s) => {
      // One eye opens to check whether the user left.
      const peek = (s.c > 2 && s.c < 2.7) || (s.c > 3.6 && s.c < 4.1);
      eyes(s, s.c > 5.2 ? 1 : 0.1);
      if (peek) s.to.lidR = 0.75;
      s.to.tall = 0.95;
      s.to.lean = -3;
      s.breathe(peek ? 0 : 0.03, 2.2);
      return peek ? s.you : at(0, 0.3);
    } },
    { name: 'sinks under your eyes', for: 4.8, play: (s) => {
      const caught = s.c < 3.3;
      s.to.tall = caught ? 1 - 0.05 * s.c : 1.02;
      if (s.once(3.3)) s.kick('tall', 2.4);
      eyes(s, 1.1);
      s.breathe(caught ? 0.003 : 0.012, 6);
      return caught ? s.you : at(-0.9, -0.7);
    } },
    { name: 'looks both ways', for: 4.4, play: (s) => {
      const left = s.c < 1 || (s.c > 2 && s.c < 2.5);
      s.to.lean = left ? -8 : 8;
      s.to.tall = s.c > 3 ? 0.9 : 1.03;
      eyes(s, s.c > 3 ? 0.8 : 1.1);
      return s.c > 3 ? s.you : at(left ? -1 : 1, 0);
    } },
  ],
  innocent: [
    { name: 'studies the ceiling', for: 4.8, play: (s) => {
      const peek = s.c > 3.5 && s.c < 4;
      s.to.lean = 7 * Math.sin(s.c * 1.31);
      s.to.tall = 1.05;
      eyes(s, peek ? 0.8 : 1.1);
      return peek ? s.you : at(-0.55 + 0.35 * Math.sin(s.c * 0.9), -1);
    } },
    { name: 'has never seen that block before', for: 5, play: (s) => {
      if (s.once(1.1)) jump(s, 0.7);
      const shock = s.c > 1.1 && s.c < 2.5;
      s.to.lean = shock ? -9 : 0;
      eyes(s, shock ? 1.18 : 1);
      return s.c < 0.7 ? at(-0.8, -0.3) : s.c < 2.5 ? BLOCK : s.c < 4 ? s.you : at(-0.8, -0.9);
    } },
    { name: 'eyes shut, humming', for: 4.6, play: (s) => {
      const hum = s.c < 3.6;
      s.to.lean = hum ? 8 * Math.sin(s.c * 3.4) : 0;
      s.to.tall = hum ? 1 + 0.025 * Math.sin(s.c * 6.8) : 1;
      eyes(s, hum ? 0.1 : 1.05);
      if (hum && s.c > 1.8 && s.c < 2.3) s.to.lidL = 0.7;
      return s.c > 1.8 && s.c < 2.3 ? s.you : hum ? at(0, -0.4) : s.you;
    } },
  ],
  stuffed: [
    { name: 'hiccup', for: 3.4, play: (s) => {
      const { c } = s;
      s.breathe(0.035, 2.6);
      eyes(s, c > 2.5 && c < 3.05 ? 1.15 : 0.76);
      s.to.tall = c > 2.1 && c < 2.5 ? 0.9 : 0.97;
      if (s.once(2.5)) {
        jump(s, 1);
        s.kick('jelly', 800);
      }
      return c < 2.1 ? at(s.idle.x * 0.4, 0.7) : s.idle;
    } },
    { name: 'food coma, jerks awake', for: 6.4, play: (s) => {
      const sleep = Math.min(1, s.c / 2);
      const awake = s.c > 4.7;
      s.breathe(awake ? 0.012 : 0.05 * sleep, 1.9);
      s.to.tall = awake ? 1.02 : 1 - 0.07 * sleep;
      s.to.lean = awake ? 0 : -6 * sleep;
      eyes(s, awake ? 1.15 : 0.8 - 0.7 * sleep);
      if (s.once(4.7)) {
        s.kick('tall', 2.6);
        s.kick('jelly', 500);
      }
      return awake ? s.you : at(-0.2, 0.7);
    } },
    { name: 'tries to get up, no chance', for: 5.4, play: (s) => {
      const push = (s.c > 0.6 && s.c < 1.1) || (s.c > 1.9 && s.c < 2.6);
      if (push) s.to.tall = 0.87;
      if (s.once(1.1) || s.once(2.6)) {
        s.kick('tall', 3.2);
        s.kick('jelly', 900);
      }
      eyes(s, push ? 0.35 : s.c > 3.5 ? 0.66 : 0.95);
      if (s.c > 3.5) s.to.tall = 0.93;
      s.breathe(0.03, 3);
      return s.c > 3.5 ? s.you : at(0.1, -0.7);
    } },
  ],
  peeking: [
    { name: 'reads it over the edge', for: 5.4, play: (s) => {
      const reads = s.c < 3.4;
      s.to.hop = reads ? HALF + 60 : s.c < 4.8 ? FACE : HALF;
      // Reads line by line, then looks up at the user.
      const line = (s.c * 0.95) % 1;
      s.to.lean = reads ? -5 + 9 * line : 0;
      eyes(s, reads ? 0.86 : s.c < 4 ? 1.15 : 1);
      return reads ? at(-1 + 2 * line, 1) : s.you;
    } },
    { name: 'hides, checks, jumps out', for: 5, play: (s) => {
      s.to.hop = s.c < 1.3 ? HAT : s.c < 2.7 ? HALF : FACE;
      eyes(s, s.c < 2.7 ? 0.7 : 1.15);
      if (s.once(2.9)) jump(s, 0.62);
      return s.c < 2 ? at(-1, 0) : s.c < 2.7 ? at(1, 0) : s.you;
    } },
    { name: 'sways and winks', for: 4.6, play: (s) => {
      s.to.hop = FACE;
      const dance = s.c < 3.2;
      s.to.lean = dance ? 13 * Math.sin(s.c * 5.2) : 6;
      s.to.tall = dance ? 1 + 0.05 * Math.sin(s.c * 10.4) : 1.03;
      eyes(s, dance ? 0.4 : 1.05);
      if (s.c > 3.5 && s.c < 3.9) s.to.lidR = 0.1;
      return dance ? at(0.8 * Math.sin(s.c * 5.2), 0) : s.you;
    } },
    { name: 'now here, now there', for: 5.2, play: (s) => {
      const turn = Math.floor(s.c / 1.3);
      const down = s.c % 1.3 > 0.95;
      s.to.hop = down ? HAT + 40 : HALF + 70 + turn * 35;
      s.to.lean = turn % 2 ? 19 : -19;
      eyes(s, 1.1);
      return s.you;
    } },
  ],
  asking: [
    { name: 'looks at the bowl, then long at you', for: 4.4, play: (s) => {
      const bowl = s.c < 0.9 || (s.c > 2.7 && s.c < 3.2);
      s.to.lean = bowl ? -9 : 7;
      s.to.tall = bowl ? 1.04 : 0.98;
      eyes(s, bowl ? 1.1 : 0.95);
      // Skeptical look with one eye narrowed.
      if (!bowl) s.to.lidL = 0.52;
      if (s.once(0.9) || s.once(3.2)) s.kick('tall', -1.6);
      return bowl ? at(-0.9, -0.5) : s.you;
    } },
    { name: 'shakes his head a little', for: 3.8, play: (s) => {
      const shakes = s.c > 0.5 && s.c < 1.7;
      s.to.lean = shakes ? 12 * Math.sin((s.c - 0.5) * 15.7) : 4;
      s.to.lidR = shakes ? 0.9 : 0.55;
      s.to.tall = 1.02;
      return shakes ? at(0.7 * Math.sin((s.c - 0.5) * 15.7), 0.1) : s.you;
    } },
  ],
  glad: [
    { name: 'cannot wait', for: 1.8, play: (s) => {
      for (const b of [0.05, 0.65, 1.25]) if (s.once(b)) jump(s, 0.6);
      s.to.lean = 10 * Math.sin(s.c * 5.2);
      eyes(s, s.c % 0.6 < 0.3 ? 0.42 : 1.1);
      return s.c % 0.6 < 0.3 ? s.you : at(-0.7, -0.6);
    } },
  ],
  eager: [
    { name: 'trembles', for: 3, play: (s) => {
      s.to.lean = 5 + (4 + 24 * s.bait) * Math.sin(s.c * 27) * s.bait;
      s.to.tall = 1.02 + 0.06 * s.bait;
      eyes(s, 1 + 0.18 * s.bait);
      return s.you;
    } },
    { name: 'on his toes', for: 2.7, play: (s) => {
      for (let beat = 0.05; beat < 2.6; beat += 0.45) if (s.once(beat)) jump(s, 0.2 + 0.36 * s.bait);
      s.to.tall = 1.05;
      eyes(s, 1.1);
      return s.you;
    } },
    { name: 'winds himself up', for: 2.4, play: (s) => {
      // Crouches lower and shakes harder, then jumps.
      const wound = Math.min(1, s.c / 1.7);
      s.to.tall = s.c < 1.8 ? 1 - 0.16 * wound * s.bait : 1.05;
      s.to.lean = s.c < 1.8 ? 22 * wound * s.bait * Math.sin(s.c * 30) : 0;
      if (s.once(1.8)) jump(s, 0.3 + 0.5 * s.bait);
      eyes(s, s.c < 1.8 ? 1 - 0.3 * wound : 1.18);
      return s.you;
    } },
  ],
  letdown: [
    { name: 'deflates', for: 3.3, play: (s) => {
      const sinks = Math.min(1, s.c / 1.1);
      s.to.tall = 1 - 0.19 * sinks;
      s.to.lean = -4 * sinks;
      eyes(s, s.c < 0.35 ? 1.1 : 1 - 0.42 * sinks);
      s.breathe(0.02, 1.4);
      return s.c < 0.35 ? s.you : at(-0.25, 1);
    } },
    { name: 'turns his back on you, almost', for: 3.3, play: (s) => {
      const peek = s.c > 1.9 && s.c < 2.5;
      s.to.lean = -11;
      s.to.tall = 0.93;
      if (s.once(0.1)) s.kick('tall', -2.2);
      eyes(s, peek ? 0.9 : 0.55);
      return peek ? s.you : at(-1, 0.4);
    } },
    { name: 'one long sigh', for: 3.3, play: (s) => {
      s.to.tall = s.c < 0.9 ? 1.08 : 0.83;
      if (s.once(0.9)) s.kick('jelly', 420);
      eyes(s, s.c < 0.9 ? 0.9 : 0.5);
      return s.c < 0.9 ? at(0, -0.8) : at(0.1, 0.95);
    } },
  ],
  sneaking: [
    { name: 'leans over, bit by bit', for: 7, play: (s) => {
      // Three pulls with a look around in between.
      const checks = (s.c > 1.4 && s.c < 2.1) || (s.c > 3.6 && s.c < 4.2);
      const bold = s.c < 1.4 ? 0.35 : s.c < 3.6 ? 0.65 : s.c < 6.3 ? 1 : 0.2;
      s.to.lean = 17 * bold;
      s.to.tall = 0.96 + 0.08 * bold;
      s.lure(0.62 * bold);
      eyes(s, checks ? 1.1 : 0.72);
      s.breathe(0.006, 2);
      return checks ? at(-1, 0) : BLOCK;
    } },
    { name: 'pretends to stretch', for: 5.6, play: (s) => {
      const reach = Math.max(0, Math.sin((s.c / 5.6) * Math.PI));
      s.to.tall = 1 + 0.13 * reach;
      s.to.lean = 18 * reach;
      s.lure(0.6 * reach);
      eyes(s, 1 - 0.35 * reach);
      return s.c < 1.2 ? at(-0.8, -0.4) : BLOCK;
    } },
  ],
  caught: [
    { name: 'freezes, then admires the ceiling', for: 5, play: (s) => {
      const frozen = s.c < 1.25;
      const upright = Math.min(1, Math.max(0, (s.c - 1.25) / 1.3));
      s.to.lean = 17 * (1 - upright) + (s.c > 2.7 ? 5 * Math.sin(s.c * 2) : 0);
      s.to.tall = 1.03;
      s.lure(0.6 * (1 - upright));
      eyes(s, frozen ? 1.18 : 1);
      if (frozen) s.breathe(0, 1);
      return s.c < 0.45 ? BLOCK : s.c < 1.7 ? s.you : at(-0.6 + 0.3 * Math.sin(s.c), -1);
    } },
    { name: 'was only asleep', for: 5, play: (s) => {
      const frozen = s.c < 0.9;
      const peek = s.c > 3 && s.c < 3.6;
      s.to.lean = frozen ? 17 : 9;
      s.to.tall = frozen ? 1.03 : 0.92;
      s.lure(frozen ? 0.6 : 0);
      if (s.once(0.9)) s.kick('tall', -1.8);
      eyes(s, frozen ? 1.18 : 0.1);
      if (peek) s.to.lidR = 0.7;
      s.breathe(frozen || peek ? 0 : 0.03, 2.2);
      return s.c < 0.4 ? BLOCK : s.you;
    } },
    { name: 'jumps back into line', for: 5, play: (s) => {
      const frozen = s.c < 0.8;
      s.to.lean = frozen ? 17 : 0;
      s.to.tall = frozen ? 1.03 : 1.06;
      s.lure(frozen ? 0.6 : 0);
      if (s.once(0.8)) jump(s, 0.75);
      eyes(s, s.c < 3.4 ? 1.15 : 0.9);
      if (s.c > 1.4 && s.c < 3.4) s.breathe(0.002, 1);
      return frozen ? BLOCK : s.c < 3.4 ? s.you : at(-0.9, -0.5);
    } },
  ],
  held: [
    { name: 'wriggles', for: 2.8, play: (s) => {
      const on = s.c % 1.4 < 0.8;
      s.to.lean = on ? 16 * Math.sin(s.c * 19) : 0;
      eyes(s, 1.18);
      return on ? at(Math.sin(s.c * 6), 1) : s.you;
    } },
    { name: 'gives up', for: 3, play: (s) => {
      eyes(s, s.c < 0.5 ? 1.15 : 0.5);
      return s.c < 0.5 ? s.you : at(0.2, 0.9);
    } },
  ],
  flying: [
    { name: 'eyes wide', for: 9, play: (s) => { eyes(s, 1.2); return s.idle; } },
    { name: 'cannot watch', for: 9, play: (s) => { eyes(s, s.c % 1.1 > 0.85 ? 1.1 : 0.12); return s.you; } },
  ],
  dazed: [
    { name: 'sees everything twice', for: 2.6, play: (s) => dizzy.play(s) },
    { name: 'lies there, shakes it off', for: 2.6, play: (s) => {
      const shakes = s.c > 1.4 && s.c < 2.1;
      s.to.tall = s.c < 1.4 ? 0.8 : 1.02;
      s.to.lean = shakes ? 26 * Math.sin(s.c * 25) : 0;
      eyes(s, s.c < 1.1 ? 0.1 : shakes ? 0.35 : 1.1);
      return s.you;
    } },
  ],
  arriving: [
    { name: 'lands, and so does the hat', for: 9, play: (s) => {
      if (s.once(0.05)) s.don(2400);
      eyes(s, s.c < 0.6 ? 1.2 : 1.05);
      return s.you;
    } },
  ],
  feasting: [
    { name: 'eats what falls, holds it in', for: 9, play: (s) => {
      for (const at of FEAST) if (s.once(at)) {
        s.kick('tall', -0.9);
        s.kick('jelly', 240);
      }
      const holds = s.c - FEAST.at(-1)! - 0.15;
      s.to.lean = holds > 0 ? 5 * Math.sin(holds * 34) : 7 * s.you.x;
      s.to.tall = holds > 0 ? 0.93 : 1.06;
      eyes(s, 1.18);
      return holds > 0 ? at(0, 0.1) : s.you;
    } },
  ],
  leaping: [
    { name: 'eyes on the goal', for: 9, play: (s) => { eyes(s, 1.08); return at(0, -0.6); } },
  ],
  slipping: [
    { name: 'looks both ways, ducks', for: 9, play: (s) => {
      s.to.lean = s.c < 0.45 ? -9 : s.c < 0.9 ? 9 : 0;
      s.to.tall = s.c < 0.9 ? 1.03 : 0.86;
      eyes(s, 0.8);
      return s.c < 0.45 ? at(-1, 0) : s.c < 0.9 ? at(1, 0) : s.you;
    } },
  ],
  posing: [
    { name: 'is an icon', for: 6, play: (s) => {
      // Tries harder the closer the pointer gets.
      const peek = s.c > 3.2 && s.c < 3.7 && s.near < 0.6;
      s.breathe(s.near > 0.5 ? 0 : 0.004, 1.5);
      s.to.tall = 1.02;
      if (s.near > 0.75) s.to.lean = 2.2 * Math.sin(s.c * 31);
      eyes(s, s.near > 0.75 ? 1.12 : 1);
      return peek ? s.you : at(0, 0);
    } },
    { name: 'checks how the others do it', for: 5.5, play: (s) => {
      const looks = s.near < 0.5 && s.c > 2 && s.c < 3.4;
      s.breathe(looks ? 0.01 : 0, 1.5);
      eyes(s, looks ? 0.85 : 1);
      return looks ? at(s.c < 2.7 ? -1 : 1, 0) : at(0, 0);
    } },
  ],
  found: [
    { name: 'jumps out of his skin', for: 2, play: (s) => {
      if (s.c < 0.1) s.to.tall = 0.8;
      if (s.once(0.1)) jump(s, 1);
      if (s.c > 0.9) s.to.lean = 14 * Math.sin(s.c * 14) * (s.c < 1.4 ? 1 : 0);
      eyes(s, 1.2);
      return s.c > 0.9 && s.c < 1.4 ? at(Math.sin(s.c * 14), 0) : s.you;
    } },
    { name: 'if I cannot see you', for: 2, play: (s) => {
      const peek = s.c > 1.1;
      s.to.tall = 0.9;
      eyes(s, 0.1);
      if (peek) s.to.lidR = 0.8;
      if (s.once(1.6)) s.kick('tall', -2.4);
      s.breathe(0, 1);
      return s.you;
    } },
    { name: 'shows how well he does it', for: 2, play: (s) => {
      s.to.lean = 15 * Math.sin(s.c * 7);
      for (const b of [0.1, 0.55, 1]) if (s.once(b)) jump(s, 0.55);
      eyes(s, s.c < 1.3 ? 0.45 : 1.15);
      return s.you;
    } },
  ],
  craving: [
    { name: 'cannot look away', for: 3.4, play: (s) => {
      s.to.lean = 9 * s.you.x;
      s.to.tall = 1.05 + 0.02 * Math.sin(s.c * 5);
      eyes(s, 1.14);
      return s.you;
    } },
    { name: 'swallows', for: 3, play: (s) => {
      s.to.lean = 6 * s.you.x;
      if (s.once(1.2)) s.kick('tall', -2.2);
      if (s.once(1.45)) s.kick('jelly', 420);
      eyes(s, s.c > 1.1 && s.c < 1.6 ? 0.4 : 1.05);
      return s.you;
    } },
  ],
  catching: [
    { name: 'gets under it, jumps', for: 9, play: (s) => {
      s.to.tall = s.c < 0.66 ? 1 - 0.2 * Math.min(1, s.c / 0.5) : 1.08;
      if (s.once(0.66)) jump(s, 1.1);
      s.to.lean = s.c < 0.66 ? 8 * s.you.x : 0;
      eyes(s, 1.18);
      return s.you;
    } },
  ],
  munching: [
    { name: 'gulp, chews, very pleased', for: 3.2, play: (s) => {
      if (s.once(0.001)) {
        s.kick('tall', -3);
        s.kick('jelly', 900);
      }
      s.to.full += s.c < 2.4 ? 0.12 : 0;
      const chews = s.c > 0.5 && s.c < 2.2;
      s.to.tall = chews ? 0.98 + 0.035 * Math.sin(s.c * 14) : 1;
      s.to.lean = chews ? 4 * Math.sin(s.c * 3) : 0;
      eyes(s, s.c < 0.4 ? 1.15 : chews ? 0.4 : 1.05);
      if (s.once(2.5)) jump(s, 0.5);
      return chews ? at(-0.2, 0.3) : s.you;
    } },
  ],
  lifting: [
    { name: 'up it goes, down it comes', for: 6.6, play: (s) => {
      const { c } = s;
      if (c > 0.7 && c < 5.2) s.carry(c < 2.1 ? 2 + 2.4 * Math.min(1, (c - 0.7) / 1.2) : 5.6);
      const strain = c > 0.9 && c < 2.1;
      const flat = c > 2.15 && c < 5.2;
      s.to.tall = strain ? 1.07 : flat ? 0.72 : c < 0.7 ? 0.95 : 1.05;
      s.to.slime = flat ? -0.17 : 0;
      s.to.lean = strain ? 7 * Math.sin(c * 29) * (c - 0.9) : 0;
      if (s.once(2.15)) {
        s.kick('tall', -4);
        s.kick('jelly', 1200);
      }
      if (s.once(5.25)) jump(s, 0.8);
      eyes(s, strain ? 0.35 : flat ? (c < 3.4 ? 1.2 : 0.55) : 1.05);
      s.breathe(flat && c > 3.4 ? 0.02 : 0.008, 7);
      return c < 0.7 ? BLOCK : strain ? at(0, -1) : flat && c < 3.2 ? at(-0.1, -1) : s.you;
    } },
    { name: 'balances it, for a while', for: 6.6, play: (s) => {
      const { c } = s;
      if (c > 0.6 && c < 5.2) s.carry(c < 3 ? 4 : 5.6);
      const sways = c > 0.9 && c < 3;
      const flat = c > 3 && c < 5.2;
      s.to.lean = sways ? 7 * (c - 0.9) * Math.sin((c - 0.9) * 5.5) : 0;
      s.to.tall = sways ? 0.97 : flat ? 0.72 : 1.02;
      s.to.slime = flat ? -0.17 : 0;
      if (s.once(3)) {
        s.kick('tall', -4);
        s.kick('jelly', 1200);
      }
      if (s.once(5.25)) jump(s, 0.8);
      eyes(s, flat ? (c < 4 ? 1.2 : 0.1) : 1.1);
      if (flat && c > 4.4) s.to.lidR = 0.7;
      return c < 0.6 ? BLOCK : sways ? at(Math.sin((c - 0.9) * 5.5) * 0.7, -1) : s.you;
    } },
  ],
  blinded: [
    { name: 'staggers about, shakes it back', for: 6.4, play: (s) => {
      const { c } = s;
      const dark = c > 0.9 && c < 4.2;
      const shakes = c > 4.2 && c < 5;
      if (c < 4.5) s.slip(Math.min(1, c / 0.8));
      if (s.once(0.95)) s.kick('tall', -2);
      if (s.once(1.9) || s.once(3.1)) jump(s, 0.4);
      s.to.lean = dark ? 17 * Math.sin((c - 0.9) * 2.6) : shakes ? 26 * Math.sin(c * 27) : 0;
      s.to.tall = dark ? 0.97 + 0.05 * Math.sin(c * 5) : shakes ? 0.92 : 1.03;
      if (s.once(4.95)) s.kick('tall', 1.6);
      eyes(s, c > 5 ? 1.15 : 1);
      return dark ? at(Math.sin(c * 2.6), 0) : c > 5.5 ? at(-0.8, -0.5) : s.you;
    } },
    { name: 'keeps very still, then tries to look under it', for: 6.4, play: (s) => {
      const { c } = s;
      const peers = c > 2 && c < 4.2;
      const shakes = c > 4.2 && c < 5;
      if (c < 4.5) s.slip(Math.min(1, c / 0.5) * (peers ? 0.8 : 1));
      if (s.once(0.55)) s.kick('tall', -2.4);
      s.to.tall = c < 2 ? 0.95 : peers ? 0.84 : shakes ? 0.92 : 1.04;
      s.to.lean = peers ? -15 + 30 * (c > 3.1 ? 1 : 0) : shakes ? 26 * Math.sin(c * 27) : 0;
      if (s.once(4.95)) s.kick('tall', 1.6);
      eyes(s, 1.1);
      return peers ? at(c > 3.1 ? 1 : -1, 0.9) : s.you;
    } },
  ],
  // Drawn upside down with fixed feet, so `tall` above 1 extends downwards.
  hanging: [
    { name: 'looks around, squints at you', for: 6, play: (s) => {
      const squints = s.c > 2.2 && s.c < 3.4;
      s.to.tall = 1.03 + 0.02 * Math.sin(s.c * 1.8);
      eyes(s, squints ? 0.5 : 1.1);
      return s.c < 0.8 ? at(-1, 0) : s.c < 1.5 ? at(1, 0) : s.you;
    } },
    { name: 'winks', for: 6, play: (s) => {
      s.to.lean = 2.5 * Math.sin(s.c * 1.8);
      eyes(s, 1.12);
      for (const w of [1.2, 2.6]) if (s.c > w && s.c < w + 0.28) s.to.lidR = 0.1;
      return s.you;
    } },
    { name: 'stretches down, looks both ways', for: 6, play: (s) => {
      s.to.tall = s.c > 1 && s.c < 2 ? 1.12 : 1.02;
      eyes(s, s.c > 1 && s.c < 2 ? 0.45 : 1.15);
      return s.c > 2 && s.c < 3.2 ? at(s.c < 2.6 ? -1 : 1, 0) : s.you;
    } },
  ],
  startled: [
    { name: 'stares', for: 9, play: (s) => {
      s.breathe(0.004, 5);
      eyes(s, 1.2);
      return s.you;
    } },
  ],
  sly: [
    { name: 'freezes, looks both ways, then away', for: 6, play: (s) => {
      eyes(s, s.c < 0.5 ? 1.2 : 0.7);
      s.breathe(0, 1);
      return s.c < 0.5 ? s.you : s.c < 1 ? at(-1, 0) : s.c < 1.5 ? at(1, 0) : at(0.3, 1);
    } },
  ],
  hunting: [
    { name: 'down low, wiggles', for: 9, play: (s) => {
      const ready = s.c > 0.6;
      s.to.tall = 0.8;
      s.to.lean = 5 * Math.sign(s.you.x || 1) + (ready ? 8 * Math.sin(s.c * 23) : 0);
      s.breathe(0, 1);
      eyes(s, ready ? 1.2 : 0.75);
      return s.you;
    } },
  ],
  aloof: [
    { name: 'was looking over there anyway', for: 6, play: (s) => {
      const peek = s.c > 2.6 && s.c < 3;
      s.to.lean = -5 + 3 * Math.sin(s.c * 1.6);
      s.to.tall = 1.04;
      eyes(s, s.c < 0.4 ? 1.2 : 0.9);
      return s.c < 0.4 || peek ? s.you : at(-0.8, -0.8);
    } },
  ],
  dozing: [
    { name: 'tips over, catches himself', for: 9, play: (s) => {
      const gone = Math.min(1, s.c / 7);
      const up = s.c > 7.6;
      s.to.lean = up ? 0 : -21 * gone * gone;
      s.to.tall = up ? 1.03 : 1 - 0.09 * gone;
      if (s.once(7.6)) s.kick('tall', 1.8);
      eyes(s, up ? 0.55 : Math.max(0.1, 0.6 - s.c * 0.35));
      s.breathe(0.032, 1.5);
      return at(-0.2, 0.8);
    } },
    { name: 'sinks, snores', for: 8, play: (s) => {
      const out = Math.min(1, s.c / 3);
      s.to.tall = 1 - 0.13 * out;
      s.to.lean = 7 * out;
      eyes(s, 0.1);
      s.breathe(0.05, 1.6);
      return at(0.2, 0.8);
    } },
  ],
  woken: [
    { name: 'was not asleep', for: 3.6, play: (s) => {
      if (s.once(0.05)) jump(s, 0.8);
      s.to.tall = s.c < 2.4 ? 1.08 : 1;
      s.to.lean = 0;
      eyes(s, s.c < 1.6 ? 1.2 : s.c < 2.6 ? 0.8 : 0.45);
      return s.c < 1.8 ? s.you : at(-0.7, -0.6);
    } },
  ],
  countdown: [
    { name: 'counts along', for: 11, play: (s) => {
      const near = Math.min(1, s.c / 10);
      // A small hop every second while sinking lower.
      if (s.c % 1 < 0.02) jump(s, 0.28 + 0.3 * near);
      s.to.tall = 1.02 - 0.14 * near;
      s.to.lean = Math.floor(s.c) % 2 ? 4 : -4;
      eyes(s, 1.02 + 0.16 * near);
      return at(0, -0.9);
    } },
  ],
  newyear: [
    { name: 'everything, then nothing', for: 60, play: (s) => {
      const { c } = s;
      // Looks left and right first.
      if (c < 1.2) {
        s.to.lean = c < 0.6 ? -7 : 7;
        eyes(s, 0.82);
        return at(c < 0.6 ? -1 : 1, 0);
      }
      if (c < SHOW.horn) {
        if (c < SHOW.hat) s.to.tall = 0.74;
        if (s.once(SHOW.hat)) {
          jump(s, 1.05);
          s.doff();
        }
        eyes(s, c < SHOW.hat ? 0.5 : 1.2);
        return at(0.1, c < SHOW.hat ? 0.3 : -1);
      }
      if (c < SHOW.sober) {
        for (const [from, long] of SHOW.blows) {
          const deep = Math.min(0.55, long + 0.15);
          if (c > from - deep && c < from) {
            // Takes a deep breath.
            s.to.tall = 1.13;
            s.to.lean = -9;
            s.to.jelly += 26;
            eyes(s, 1.12);
            return at(0.6, 0.4);
          }
          if (c >= from && c < from + long) {
            if (s.once(from)) s.kick('tall', -2.2);
            s.to.tall = 0.88 + 0.012 * Math.sin(c * 95);
            s.to.lean = 9 + 1.6 * Math.sin(c * 70);
            eyes(s, 0.3);
            return at(0.9, 0.35);
          }
        }
        if (c < SHOW.blows[0][0]) {
          eyes(s, 1.12);
          return at(1, c < 3.3 ? -0.1 : 0.45);
        }
        if (c < SHOW.wild) return at(0.4, -0.9);
        if (c < SHOW.year) {
          for (const b of [7.65, 8.15]) if (s.once(b)) jump(s, 0.8);
          s.to.lean = 12 * Math.sin((c - SHOW.wild) * 7);
          eyes(s, 0.42);
          return at(0, -0.6);
        }
        if (c < SHOW.wish) {
          // Looks up at the fireworks.
          if (s.once(SHOW.year + 0.05)) jump(s, 1.1);
          eyes(s, 1.2);
          return at(0, -1);
        }
        if (c < SHOW.granted) {
          // Makes a wish. One eye checks the result.
          const peeks = c > SHOW.granted - 0.55;
          s.to.tall = 1.05;
          s.to.lean = -3;
          s.breathe(0.022, 2.2);
          eyes(s, 0.1);
          if (peeks) s.to.lidR = 0.85;
          return peeks ? at(0.3, -1) : at(0, 0.1);
        }
        for (const b of [0.35, 0.85, 1.35]) if (s.once(SHOW.granted + b)) jump(s, 0.7);
        eyes(s, 1.2);
        return at(0, -1);
      }
      if (s.once(SHOW.don)) s.don();
      const cool = c - SHOW.sober;
      s.breathe(0.014, 1.3);
      // Freezes and shrugs off the paper hat. The original hat drops back from the sky.
      if (cool < 0.95) {
        s.to.tall = 1.05;
        eyes(s, 1.15);
        return s.you;
      }
      if (cool < 1.35) s.to.lean = cool < 1.12 ? -13 : 9;
      else s.to.lean = -5;
      s.to.tall = 1.05;
      eyes(s, 0.44);
      return cool > 3 && cool < 3.7 ? s.you : at(-0.85, -0.45);
    } },
  ],
  // Waits for the next cue.
  duet: [
    { name: 'stands to attention', for: 9, play: (s) => { s.breathe(0.008, 1.7); return at(0, 0.05); } },
  ],
  swallowing: [
    { name: 'eats it all, long look', for: FED + 3.4, play: (s) => {
      const look = refill(s);
      if (s.c < FED + 0.2) return look;
      s.to.tall = 0.94;
      s.to.lean = 0;
      eyes(s, 0.48);
      s.breathe(0.03, 2);
      return s.you;
    } },
    { name: 'eats it all, hiccup', for: FED + 3.4, play: (s) => {
      const look = refill(s);
      const c = s.c - FED;
      if (c < 0.2) return look;
      s.to.tall = c > 0.9 && c < 1.3 ? 0.88 : 0.97;
      s.to.lean = 0;
      if (s.once(FED + 1.3)) {
        jump(s, 0.9);
        s.kick('jelly', 800);
      }
      eyes(s, c < 1.3 ? 0.7 : c < 1.9 ? 1.18 : 0.6);
      return c < 1.3 ? at(0, 0.7) : s.you;
    } },
  ],
};

/** Cued moves, shared by Belly and its clone so that the copy matches. */
export const DUET = {
  sides: { name: 'left, right', for: 1.9, play: (s: Stage) => {
    s.to.lean = s.c < 0.8 ? -14 : s.c < 1.6 ? 14 : 0;
    eyes(s, 1.05);
    return at(s.c < 0.8 ? -1 : s.c < 1.6 ? 1 : 0, 0);
  } },
  hops: { name: 'two hops', for: 1.7, play: (s: Stage) => {
    if (s.once(0.05) || s.once(0.7)) jump(s, 0.95);
    eyes(s, 1.1);
    return at(0, -0.5);
  } },
  sway: { name: 'sways', for: 2, play: (s: Stage) => {
    s.to.lean = 15 * Math.sin(s.c * 6.3);
    eyes(s, 0.4);
    return at(0, 0);
  } },
  bow: { name: 'down and up', for: 1.8, play: (s: Stage) => {
    s.to.tall = s.c < 0.75 ? 0.78 : 1.14;
    eyes(s, s.c < 0.75 ? 0.4 : 1.15);
    return at(0, s.c < 0.75 ? 0.9 : -0.8);
  } },
  notices: { name: 'who is that', for: 1.9, play: (s: Stage) => {
    if (s.once(0.75)) jump(s, 0.5);
    s.to.lean = s.c < 0.7 ? 0 : -7;
    eyes(s, s.c < 0.7 ? 1 : 1.15);
    return at(s.c < 0.6 ? 0 : 1, 0.05);
  } },
  glares: { name: 'glares at him', for: 3.4, play: (s: Stage) => {
    s.to.lean = s.c < 2.5 ? 12 : 0;
    s.to.tall = 1.06;
    eyes(s, s.c < 2.5 ? 0.48 : 1);
    s.breathe(0, 1);
    return s.c < 2.5 ? at(1, 0.05) : s.you;
  } },
  exposed: { name: 'freezes, sinks', for: 4, play: (s: Stage) => {
    s.to.tall = s.c < 0.9 ? 1.05 : 0.84;
    s.to.lean = s.c < 0.9 ? 0 : 6;
    eyes(s, s.c < 0.9 ? 1.2 : 0.75);
    s.breathe(0, 1);
    return s.c < 0.9 ? at(-1, 0) : s.c < 1.8 ? s.you : at(0.8, 0.9);
  } },
} satisfies Record<string, Scene>;

const jelly: Scene = { name: 'jelly', for: 1.1, play: (s) => {
  if (s.once(0.001)) {
    s.kick('tall', -4.6);
    s.kick('lean', -60 * s.side);
    s.kick('jelly', 1100);
  }
  eyes(s, s.c < 0.4 ? 0.16 : 1.18);
  return s.you;
} };
const startle: Scene = { name: 'startle', for: 1.5, play: (s) => {
  // Brief crouch before the jump.
  if (s.c < 0.09) s.to.tall = 0.8;
  if (s.once(0.09)) jump(s, 1.05);
  eyes(s, 1.2);
  s.to.lean = -6 * s.side;
  return s.c < 0.5 ? at(-0.7 * s.side, -0.5) : s.you;
} };
const giggle: Scene = { name: 'giggle', for: 1.5, play: (s) => {
  const on = s.c < 1.15;
  s.to.lean = on ? 30 * Math.sin(s.c * 26) : 0;
  s.to.tall = on ? 0.95 + 0.04 * Math.sin(s.c * 42) : 1;
  if (s.once(0.2) || s.once(0.6)) s.kick('hop', 520);
  eyes(s, on ? 0.34 : 1);
  return at(-0.3 * s.side, 0.1);
} };
const dodge: Scene = { name: 'dodge', for: 1.9, play: (s) => {
  // Dodges first, then looks.
  s.to.lean = s.c < 1.1 ? -17 * s.side : -5 * s.side;
  s.to.tall = s.c < 1.1 ? 0.9 : 1;
  eyes(s, s.c < 0.3 ? 0.3 : 1.05);
  return s.c < 0.6 ? at(-1 * s.side, 0.1) : at(s.side, 0);
} };
const hatOff: Scene = { name: 'hat off', for: 1.9, play: (s) => {
  // Ducks and shoots up. The hat keeps going when the body stops.
  if (s.c < 0.2) s.to.tall = 0.78;
  if (s.once(0.2)) s.kick('tall', 3.3);
  if (s.c > 1.35 && s.c < 1.6) s.to.lean = 5 * s.side;
  return s.you;
} };
const playDead: Scene = { name: 'plays dead', for: 3, play: (s) => {
  const over = s.c > 2.4;
  s.to.tall = over ? 1 : 0.82;
  s.to.lean = over ? 0 : -10 * s.side;
  eyes(s, over ? 1.1 : 0.1);
  if (s.c > 1.4 && s.c < 2) s.to[s.side < 0 ? 'lidL' : 'lidR'] = 0.7;
  s.breathe(0, 1);
  return s.c > 1.4 ? s.you : at(0, 0.5);
} };
const stare: Scene = { name: 'long stare', for: 2.3, play: (s) => {
  eyes(s, s.c < 0.15 ? 1 : 0.46);
  s.to.tall = 1.04;
  s.to.lean = 5 * s.side;
  if (s.once(1.75)) s.kick('tall', -2.6);
  s.breathe(0, 1);
  return s.you;
} };
const dizzy: Scene = { name: 'dizzy', for: 2.6, play: (s) => {
  const less = 1 - s.c / 2.8;
  s.to.lean = 22 * less * Math.sin(s.c * 6);
  s.to.tall = 0.95 + 0.05 * less * Math.cos(s.c * 6);
  eyes(s, 1);
  return at(1.5 * less * Math.cos(s.c * 10), 1.6 * less * Math.sin(s.c * 10));
} };
export const REACTIONS = { jelly, startle, giggle, dodge, hatOff, playDead, stare, dizzy };

/** Returns the reactions for a poke: friendlier at first, annoyed after repeated pokes. Some moods have their own set. */
export function reactionsFor(pokes: number, mood: string): Scene[] {
  if (pokes >= 8) return [dizzy, playDead, dodge];
  if (pokes >= 4) return [stare, dodge, playDead, hatOff, jelly];
  if (mood === 'stuffed') return [jelly, giggle, stare, hatOff];
  if (mood === 'starving') return [startle, playDead, hatOff, giggle];
  return [jelly, startle, giggle, dodge, hatOff];
}

/** Returns a random picker that skips the last two picks (the last one for short lists). */
export function shuffled() {
  let recent: string[] = [];
  return (from: Scene[]): Scene => {
    const memory = recent.slice(0, from.length > 3 ? 2 : 1);
    const fresh = from.filter((s) => !memory.includes(s.name));
    const next = fresh[Math.floor(Math.random() * fresh.length)] ?? from[0]!;
    recent = [next.name, ...recent].slice(0, 2);
    return next;
  };
}
