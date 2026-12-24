/**
 * Mascots are plug-ins. To replace Belly: write a component that takes
 * `MascotProps`, add one line to `MASCOTS`, done. Nothing else in the app knows
 * what the mascot looks like. It may be SVG, canvas, Lottie or a sprite sheet.
 */
import type { Component } from 'svelte';
import Belly from './Belly.svelte';
import type { DUET } from './moves';

export type Mood =
  | 'starving' | 'snacking' | 'guilty' | 'innocent' | 'stuffed'
  /** Being searched. */
  | 'scanning'
  /** Giving files back. */
  | 'spitting'
  /** Hidden behind something up to his hat, looking over it. */
  | 'peeking'
  /** Wants to know whether you really mean it. */
  | 'asking'
  | 'glad'
  /** In the air, on his way into the water. */
  | 'jumping'
  /** The pointer is close to a delete button (`bait` says how close), or has just left it again. */
  | 'eager' | 'letdown'
  /** Nobody is looking, so he goes for his block. Then somebody is. */
  | 'sneaking' | 'caught'
  /** Between your fingers, thrown, and what is left of him afterwards. */
  | 'held' | 'flying' | 'dazed'
  /** Jumping back to his place. */
  | 'leaping'
  /** Slips away; stands among the apps as if he were one; has been found out. */
  | 'slipping' | 'posing' | 'found'
  /** Sees a logo he would like, waits for one that is in the air, has it. */
  | 'craving' | 'catching' | 'munching'
  /** Tries to pick up a block as heavy as the chosen file. */
  | 'lifting'
  /** The hat has slid over his eyes. */
  | 'blinded'
  /** Has spotted the pointer; missed it and pretends he never tried. */
  | 'hunting' | 'aloof'
  /** Long after midnight: asleep on his feet, then wide awake, really. */
  | 'dozing' | 'woken'
  /** The last ten seconds of the year, and the first ones. */
  | 'countdown' | 'newyear'
  /** On stage with his clone; every move comes as a `cue`. */
  | 'duet'
  /** Eats everything he had given back. */
  | 'swallowing'
  | 'poked';

export interface Cue { act: keyof typeof DUET; n: number }

export interface MascotProps {
  /** 0 = empty disk, 1 = full. Drives the size of the belly. */
  fullness: number;
  mood: Mood;
  /** How many times in a row he has been poked. Goes back to 0 afterwards. */
  pokes?: number;
  /** How fast he is being moved across the window, -1 to 1 each way. */
  drift?: { x: number; y: number };
  bait?: number;
  /** Pulled by the head with his feet on the floor, in widths of his box. */
  pull?: { x: number; y: number };
  /** Longer (above 0) or flatter (below) than his own muscles make him, right now. */
  press?: number;
  /** A place on screen he can't take his eyes off. */
  watch?: { x: number; y: number } | null;
  /** Do this now. Counts as new when `n` changes. */
  cue?: Cue;
  /** Bumped into something at this speed, in widths per second. Counts as new when `n` changes. */
  jolt?: { x: number; y: number; n: number };
}

export const MASCOTS: Record<string, { name: string; component: Component<MascotProps> }> = {
  belly: { name: 'Belly', component: Belly },
};

export const moodFor = (fullness: number): Mood =>
  fullness < 0.3 ? 'starving' : fullness < 0.5 ? 'snacking' : fullness < 0.85 ? 'guilty' : fullness < 0.95 ? 'innocent' : 'stuffed';
