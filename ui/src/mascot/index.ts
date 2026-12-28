/**
 * Mascot plug-in registry. To replace Belly, write a component that takes
 * `MascotProps` and add it to `MASCOTS`. The rest of the app does not depend on the
 * mascot's appearance, so it can be SVG, canvas, Lottie or a sprite sheet.
 */
import type { Component } from 'svelte';
import Belly from './Belly.svelte';
import type { DUET } from './moves';

export type Mood =
  | 'starving' | 'snacking' | 'guilty' | 'innocent' | 'stuffed'
  /** The disk is being scanned. */
  | 'scanning'
  /** Restoring files. */
  | 'spitting'
  /** Hidden up to the hat behind an element, looking over it. */
  | 'peeking'
  /** Waiting for confirmation. */
  | 'asking'
  | 'glad'
  /** In the air, on the way into the water. */
  | 'jumping'
  /** Pointer close to a delete button (see `bait`), or just moved away. */
  | 'eager' | 'letdown'
  /** Goes for its block while the window is unfocused, then gets caught. */
  | 'sneaking' | 'caught'
  /** Grabbed, thrown, and stunned after landing. */
  | 'held' | 'flying' | 'dazed'
  /** Jumping back into place. */
  | 'leaping'
  /** Sneaking away, posing as an app icon, and discovered. */
  | 'slipping' | 'posing' | 'found'
  /** Wants an app logo, waits for a thrown one, eats it. */
  | 'craving' | 'catching' | 'munching'
  /** Lifts a block as heavy as the selected file. */
  | 'lifting'
  /** The hat has slid over the eyes. */
  | 'blinded'
  /** Stalking the pointer, and feigning indifference after missing it. */
  | 'hunting' | 'aloof'
  /** Late at night: dozing while standing, then abruptly awake. */
  | 'dozing' | 'woken'
  /** Countdown to New Year and the show after midnight. */
  | 'countdown' | 'newyear'
  /** Performing with the clone. Every move arrives as a `cue`. */
  | 'duet'
  /** Stages of the upside-down scene: hanging, after losing the hat, before getting it back. */
  | 'hanging' | 'startled' | 'sly'
  /** First start: falls into the window ahead of its hat, then eats a rain of files. */
  | 'arriving' | 'feasting'
  /** Eats everything that was restored. */
  | 'swallowing'
  | 'poked';

export interface Cue { act: keyof typeof DUET; n: number }

export interface MascotProps {
  /** Disk usage: 0 = empty, 1 = full. Drives belly size. */
  fullness: number;
  mood: Mood;
  /** Consecutive pokes. Resets to 0 afterwards. */
  pokes?: number;
  /** Speed of movement across the window, -1 to 1 per axis. */
  drift?: { x: number; y: number };
  bait?: number;
  /** Head pull while the feet stay on the floor, in box widths. */
  pull?: { x: number; y: number };
  /** Momentary external stretch (above 0) or squash (below 0). */
  press?: number;
  /** Sideways bending while carried, in widths of the box. `pivot` is the height of the fixed point, from the middle of the body. */
  flex?: { mid: number; tip: number; pivot: number };
  /** Rotation of the whole drawing on screen, in radians. The eyes compensate for it. */
  tilt?: number;
  /** Draws the head without the hat. */
  bare?: boolean;
  /** Screen position the eyes stay fixed on. */
  watch?: { x: number; y: number } | null;
  /** Move to perform now. Counts as new when `n` changes. */
  cue?: Cue;
  /** Collision velocity in widths per second. Counts as new when `n` changes. */
  jolt?: { x: number; y: number; n: number };
}

export const MASCOTS: Record<string, { name: string; component: Component<MascotProps> }> = {
  belly: { name: 'Belly', component: Belly },
};

export const moodFor = (fullness: number): Mood =>
  fullness < 0.3 ? 'starving' : fullness < 0.5 ? 'snacking' : fullness < 0.85 ? 'guilty' : fullness < 0.95 ? 'innocent' : 'stuffed';
