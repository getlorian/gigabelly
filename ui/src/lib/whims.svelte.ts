/**
 * External triggers for Belly's moods: the pointer near a delete button, the window
 * losing focus, inactivity and New Year.
 */
import { listen } from '@tauri-apps/api/event';
import { inApp } from './api';
import { clock, shift, wish } from './clock';
import { prefersReducedMotion } from 'svelte/motion';
import { app, jokes } from './state.svelte';
import type { Mood } from '../mascot';

export const whim = $state({
  mood: null as Extract<Mood, 'eager' | 'letdown' | 'sneaking' | 'caught' | 'dozing' | 'woken' | 'countdown' | 'newyear'> | null,
  /** Pointer proximity to the delete button, 0 to 1. */
  bait: 0,
});

let party = false;
let over: ReturnType<typeof setTimeout>;
function feel(mood: typeof whim.mood, seconds = 0) {
  // During the party only party moods and reset are accepted.
  if (party && mood !== 'countdown' && mood !== 'newyear' && mood) return;
  clearTimeout(over);
  whim.mood = mood;
  if (seconds) over = setTimeout(() => (whim.mood = null), seconds * 1000);
}

/** Distance in pixels at which the pointer is noticed. */
const REACH = 110;
const baits = new Set<HTMLElement>();
let since = 0;
let closest = 0;

function calm() {
  whim.bait = closest = 0;
  if (whim.mood === 'eager') feel(null);
}
function sniff(e: PointerEvent) {
  let near = 0;
  for (const el of baits) {
    if ((el as HTMLButtonElement).disabled) continue;
    const b = el.getBoundingClientRect();
    if (!b.width) continue;
    const d = Math.hypot(Math.max(b.left - e.clientX, 0, e.clientX - b.right), Math.max(b.top - e.clientY, 0, e.clientY - b.bottom));
    near = Math.max(near, 1 - d / REACH);
  }
  whim.bait = near;
  if (near > 0.15 && whim.mood !== 'eager' && !party) {
    since = performance.now();
    closest = 0;
    feel('eager');
  }
  closest = Math.max(closest, near);
  if (near <= 0 && whim.mood === 'eager') {
    // A quick pass does not count as a letdown.
    if (closest > 0.8 && performance.now() - since > 450) feel('letdown', 3.2);
    else feel(null);
  }
}
/** Attach to every delete button: `{@attach bait}`. */
export function bait(el: HTMLElement) {
  if (!baits.size) window.addEventListener('pointermove', sniff);
  baits.add(el);
  // A click resets the mood, so no letdown follows.
  el.addEventListener('click', calm);
  return () => {
    el.removeEventListener('click', calm);
    baits.delete(el);
    if (!baits.size) window.removeEventListener('pointermove', sniff);
    calm();
  };
}

/** Milliseconds after losing focus before sneaking starts. */
const COAST_CLEAR = 1200;
export function watchBack() {
  let left = 0;
  let start: ReturnType<typeof setTimeout>;
  const leave = () => {
    if (left) return;
    left = Date.now();
    start = setTimeout(() => feel('sneaking'), COAST_CLEAR);
  };
  const come = () => {
    if (!left) return;
    clearTimeout(start);
    // Timers pause in hidden windows, so elapsed time decides whether the mascot was caught.
    if (Date.now() - left > COAST_CLEAR + 700) feel('caught', 5);
    else if (whim.mood === 'sneaking') feel(null);
    left = 0;
  };
  window.addEventListener('blur', leave);
  window.addEventListener('focus', come);
  const native = inApp ? [listen('tauri://blur', leave), listen('tauri://focus', come)] : [];
  return () => {
    clearTimeout(start);
    window.removeEventListener('blur', leave);
    window.removeEventListener('focus', come);
    for (const n of native) n.then((off) => off());
  };
}

/** Returns seconds until the next idle antic. */
export const boredom = (first: boolean) => Number(wish('idle') ?? 0) || (first ? 45 + Math.random() * 30 : 70 + Math.random() * 70);

const NAP = wish('now') ? 5 : 25;
const PARTY = 'belly-new-year';
/** Last day of January on which the New Year show still plays. */
const LATE = 7;
let last = '';
const seen = () => {
  // A preview with a shifted date ignores the stored year.
  if (!last && !shift) try { last = localStorage.getItem(PARTY) ?? ''; } catch { /* Without storage the show may play twice. */ }
  return last;
};
function remember(year: number) {
  last = String(year);
  try { if (!shift) localStorage.setItem(PARTY, last); } catch { /* Without storage the show may play twice. */ }
}
/** Mascot instances on the page that can currently go on stage. */
export const stars = new Set<symbol>();
export const partying = () => (whim.mood === 'countdown' || whim.mood === 'newyear') && !prefersReducedMotion.current;
/** Returns the stage position in window coordinates. */
export function stagePlace() {
  const w = Math.min(300, innerHeight * 0.37, innerWidth * 0.3);
  return { x: (innerWidth - w) / 2 - w * 0.12, y: innerHeight - 74 - w * 0.936, w };
}
/** Ends the show, whether finished or skipped. */
export function endParty() {
  // Dismissing during the countdown also skips the coming year's show.
  if (whim.mood === 'countdown') remember(clock().getFullYear() + (clock().getMonth() === 11 ? 1 : 0));
  party = false;
  feel(null);
}
/** Drives the countdown, the New Year show and late-night dozing. */
export function watchClock() {
  let moved = performance.now();
  const stir = () => {
    moved = performance.now();
    if (whim.mood === 'dozing') feel('woken', 3.5);
  };
  const opened = performance.now();
  /** The first scan ran in this session. Its result is not covered by the show. */
  let novice = false;
  const tick = setInterval(() => {
    const d = clock();
    if (app.scanning && !app.overview) novice = true;
    if (!jokes() || document.hidden) return;
    // Uses local time.
    const year = d.getFullYear();
    const free = stars.size > 0 && !document.querySelector('dialog[open]');
    const eve = d.getMonth() === 11 && d.getDate() === 31 && d.getHours() === 23 && d.getMinutes() === 59 && d.getSeconds() >= 50;
    if (eve && !party && free && seen() !== String(year + 1)) {
      party = true;
      feel('countdown');
    }
    // A user who missed midnight gets the show on the first visit that week, but not
    // before the app has been used for a scan.
    const first = d.getMonth() === 0 && d.getDate() <= LATE;
    if (first && whim.mood !== 'newyear' && free && seen() !== String(year) && (party || (app.overview && !novice && performance.now() - opened > 2500))) {
      remember(year);
      party = true;
      feel('newyear', prefersReducedMotion.current ? 8 : 0);
      if (prefersReducedMotion.current) setTimeout(() => (party = false), 8000);
    } else if (whim.mood === 'countdown' && !eve && !first) endParty();
    if (d.getHours() < 5 && !whim.mood && document.hasFocus() && performance.now() - moved > NAP * 1000) feel('dozing');
  }, 250);
  for (const e of ['pointermove', 'keydown', 'wheel'] as const) window.addEventListener(e, stir, { passive: true });
  return () => {
    clearInterval(tick);
    for (const e of ['pointermove', 'keydown', 'wheel'] as const) window.removeEventListener(e, stir);
  };
}
