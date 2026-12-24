import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import { listen } from '@tauri-apps/api/event';
import { api, inApp, type Boot, type Groups, type Item, type Keep, type Kind, type Outcome, type Overview, type Part, type Plan, type Refusal, type Restored, type Room, type Suggestion, type Target, type Tick } from './api';
import type { Pool } from './dive';
import { ACHIEVEMENTS, type AchievementId } from './achievements';

export type View =
  | 'check' | 'map' | 'boys' | 'clones' | 'diet' | 'dev' | 'apps' | 'fossils' | 'weight' | 'toilet' | 'report' | 'awards' | 'prefs';

export interface Leaving {
  name: string; path?: string; note: string; locked: Refusal | null; parts: Part[]; picked: SvelteSet<number>;
  /** The parts were left behind by a Windows program that is already gone. */
  left?: boolean;
}
/** Something thrown to Belly. `x` and `y` are the center of its origin. */
export interface Bait { path: string; name: string; x: number; y: number }
export const app = $state({
  boot: null as Boot | null,
  view: 'check' as View,
  overview: null as Overview | null,
  scanning: false,
  tick: null as Tick | null,
  /** Incremented when the scanned tree changes, so that open views reload. */
  rev: 0,
  mapRoot: 0,
  /** Where the current page wants Belly to sit. */
  place: null as HTMLElement | null,
  /** Belly's role at `place`, if not the default one. */
  part: null as 'asking' | 'glad' | null,
  /** Water the mascot can jump into. It comes back out of the pipe on its own. */
  pool: null as Pool | null,
  /** A notice covering the mascot's corner. The mascot peeks over it. */
  perch: null as HTMLElement | null,
  /** The mascot is leaving its corner, or has left and is posing as something else. */
  hiding: null as 'slips' | 'gone' | null,
  /** Where the mascot returns from after hiding. */
  exit: null as { x: number; y: number; w: number } | null,
  /** Point the mascot looks at. */
  gaze: null as { x: number; y: number; close: boolean } | null,
  snack: null as Bait | null,
  /** A Windows program that has just been removed by its uninstaller. */
  eaten: null as { path: string; name: string } | null,
  /** A very big file has just been picked. */
  heavy: false,
  /** The mascot's twin may appear. */
  twin: false,
  /** The mascot has arrived at `place`. */
  seated: false,
  /** File type to open Big Boys with. */
  boysKind: '' as Kind | '',
  /** Suggestions the user is looking through before anything is planned. */
  review: null as Suggestion[] | null,
  /** The "make room" sheet. Kept here so that it survives a look at the confirmation. */
  room: null as RoomState | null,
  /** Items that are being moved to another disk. */
  moving: null as { ids: number[]; size: number; running: boolean } | null,
  /** The app whose parts are being chosen for removal. */
  leaving: null as Leaving | null,
  plan: null as Plan | null,
  progress: null as [number, number] | null,
  outcome: null as Outcome | null,
  /** Result of the last undo. */
  restored: null as Restored | null,
  /** Folders are being rechecked before asking for confirmation. */
  planning: false,
  /** The previous scan is being loaded. */
  recalling: false,
  /** Which groups on the current page must keep one member. */
  groups: 'none' as Groups,
  /** The hovered or focused row. The space bar previews it. */
  hot: null as Item | null,
  menu: null as { x: number; y: number; item: Item } | null,
  /** Incremented by the search shortcut. */
  find: 0,
  /** A folder is being dragged over the window. */
  hover: false,
  toasts: [] as { key: number; id?: AchievementId; error?: string; kept?: Keep; update?: string }[],
  systemDark: matchMedia('(prefers-color-scheme: dark)').matches,
});
matchMedia('(prefers-color-scheme: dark)').addEventListener('change', (e) => (app.systemDark = e.matches));

export const settings = () => app.boot!.saved.settings;
export const lang = () => {
  const l = app.boot?.saved.settings.lang ?? 'auto';
  return l === 'auto' ? (navigator.language.startsWith('tr') ? 'tr' : 'en') : l;
};
export const isDark = () => {
  const t = app.boot?.saved.settings.theme ?? 'system';
  return t === 'system' ? app.systemDark : t === 'dark';
};
export const jokes = () => app.boot?.saved.settings.jokes ?? true;

/** One gigabyte in the units of the system. */
export const gigabyte = () => (app.boot?.os === 'windows' ? 1024 ** 3 : 1e9);

/** The disk of the current scan, or the first disk. */
export const mainDisk = () => app.overview?.disk ?? app.boot?.disks[0] ?? null;
export const fullness = () => {
  const d = mainDisk();
  return d ? d.used / d.total : 0;
};

export const selection = new SvelteMap<number, number>();
export const selectedSize = () => {
  let s = 0;
  for (const v of selection.values()) s += v;
  return s;
};
export function toggle(item: Item) {
  if (item.locked) return;
  if (!selection.delete(item.id)) selection.set(item.id, item.size);
}

export function go(view: View) {
  if (view !== app.view) {
    selection.clear();
    app.hot = null;
  }
  app.view = view;
}
export function openInMap(id: number) {
  app.mapRoot = id;
  go('map');
}

let toastKey = 0;
function toast(t: { id?: AchievementId; error?: string; kept?: Keep; update?: string }) {
  // Several parts of a page may hit the same error. It is shown once.
  if (t.error && app.toasts.some((x) => x.error === t.error)) return;
  const key = ++toastKey;
  app.toasts.push({ key, ...t });
}
export function dismiss(key: number) {
  app.toasts = app.toasts.filter((t) => t.key !== key);
}
/** Announces a newer version. The notice is shown once per start, the button in the menu stays. */
function announce(version: string) {
  if (app.boot!.update === version && app.toasts.some((x) => x.update)) return;
  app.boot!.update = version;
  toast({ update: version });
}
export function complain(e: unknown) {
  console.warn(e);
  toast({ error: String(e) });
}

/** Awaits `p` and shows a toast if it fails. */
export async function attempt<T>(p: Promise<T>): Promise<T | undefined> {
  try {
    return await p;
  } catch (e) {
    complain(e);
    return undefined;
  }
}

export async function unlock(id: AchievementId) {
  const saved = app.boot?.saved;
  if (!saved || id in saved.achievements || !(id in ACHIEVEMENTS)) return;
  saved.achievements[id] = Date.now() / 1000;
  const fresh = await api.unlock(id).catch(() => false);
  if (fresh && jokes()) toast({ id });
}

function checkDiskAwards() {
  const d = mainDisk();
  if (!d) return;
  const gb = gigabyte();
  if (Math.floor(d.free / gb) === 69) unlock('nice');
  if (Math.floor(d.used / gb) === 420) unlock('interesting');
  if (d.used >= gb * (app.boot?.os === 'windows' ? 1024 : 1000)) unlock('final_form');
}

export async function boot() {
  app.boot = await api.bootstrap();
  const { last_open } = app.boot.saved;
  if (last_open && app.boot.now - last_open > 30 * 86400) unlock('lonely');
  checkDiskAwards();
  if (app.boot.saved.keep_lost) complain('keep_lost');
  else if (app.boot.rescued) complain('rescued');
  if (inApp) {
    listen<boolean>('hover', (e) => (app.hover = e.payload && !busy()));
    listen('dropped', () => {
      if (busy()) return;
      go('check');
      scan({ type: 'dropped' });
    });
    // A scan ran while the window was closed. The old ids are invalid.
    listen('rescanned', () => attempt(reload()));
    listen<string>('update', (e) => announce(e.payload));
    app.recalling = true;
    try {
      // A scan started in the meantime takes precedence.
      if ((await api.recall()) && !app.overview && !app.scanning) app.overview = await api.overview();
    } catch (e) {
      console.warn(e);
    } finally {
      app.recalling = false;
    }
  }
  if (app.boot.update) announce(app.boot.update);
  if (import.meta.env.DEV && !inApp) {
    const { scenario } = await import('./mock');
    if (scenario.scanned) app.overview = await api.overview();
    if (scenario.view) app.view = scenario.view as View;
  }
}

export interface RoomState { bytes: number; data: Room | null; on: SvelteSet<number> }
export const openRoom = () => { app.room = { bytes: 20 * gigabyte(), data: null, on: new SvelteSet() }; };

/** True while something is open or running that a new scan would invalidate. */
export const busy = () => app.scanning || app.planning || !!app.review || !!app.room || !!app.moving || !!app.plan || !!app.outcome || !!app.restored;
export const onMac = () => app.boot?.os === 'macos';
export const onWindows = () => app.boot?.os === 'windows';

async function reload() {
  selection.clear();
  app.menu = app.hot = null;
  // Moving does not depend on the ids of the old scan once it runs.
  if (!app.progress) app.review = app.leaving = app.plan = app.room = null;
  if (!app.moving?.running) app.moving = null;
  const o = await api.overview();
  app.mapRoot = 0;
  app.overview = o;
  app.rev++;
}

/** Shows another saved scan. */
export async function openPlace(id: number) {
  if (busy()) return;
  try {
    await api.openPlace(id);
    await reload();
  } catch (e) {
    complain(e);
    app.rev++;
  }
}

export async function savePrefs() {
  const s = settings();
  await attempt(api.saveSettings($state.snapshot(s)));
  if (!s.jokes && s.names === 'plain') unlock('fun_police');
}

export async function scan(target: Target) {
  if (app.scanning) return;
  app.scanning = true;
  app.tick = null;
  try {
    if (await api.scan(target, (t) => { app.tick = t; })) {
      await reload();
      app.view = 'check';
      unlock('first_bite');
      if (new Date().getHours() === 3) unlock('go_to_sleep');
      if (app.overview!.files >= 1_000_000) unlock('million');
      checkDiskAwards();
    }
  } catch (e) {
    complain(e);
  } finally {
    app.scanning = false;
  }
}

let request = 0;
async function plan(ask: () => Promise<Plan>) {
  if (app.planning) return;
  app.outcome = app.restored = app.progress = null;
  const mine = ++request;
  // Planning is usually instant. The progress state appears only after 180 ms.
  const slow = setTimeout(() => { if (mine === request) app.planning = true; }, 180);
  const p = await attempt(ask());
  clearTimeout(slow);
  if (mine !== request) return;
  app.planning = false;
  app.plan = p ?? null;
}
export function openPlan(ids: number[]) {
  const scan = app.overview?.scan;
  if (ids.length && scan !== undefined) return plan(() => api.makePlan(ids, app.groups, scan));
}
export const planApps = (keys: number[]) => (keys.length ? plan(() => api.planApps(keys)) : undefined);

/** Reloads after files have moved. */
export async function moved() {
  app.mapRoot = 0;
  if (app.overview) app.overview = (await attempt(api.overview())) ?? app.overview;
  app.rev++;
}

export async function executePlan() {
  if (!app.plan || app.progress) return;
  app.progress = [0, 0];
  try {
    app.outcome = await api.executePlan(app.plan.token, (t) => { app.progress = t; });
    selection.clear();
    app.boot!.saved.cleaned += app.outcome.bytes;
    if (app.outcome.bytes > 0) unlock('first_diet');
    if (app.boot!.saved.cleaned >= 100e9) unlock('spit_100');
  } catch (e) {
    complain(e);
    app.plan = null;
  }
  app.progress = null;
  await moved();
}

let undoing = false;
/** Undoes a cleanup. */
export async function undo(ts: number) {
  if (undoing || app.progress) return;
  undoing = true;
  const r = await attempt(api.undoBatch(ts));
  undoing = false;
  if (!r) return;
  app.boot!.saved.cleaned = Math.max(0, app.boot!.saved.cleaned - r.bytes);
  app.plan = app.review = app.leaving = app.room = app.moving = app.outcome = null;
  app.restored = r;
  await moved();
}

export function closePlan() {
  if (app.progress) return;
  request++;
  app.planning = false;
  // Backing out of the confirmation returns to the list. Finishing closes both.
  if (app.outcome || app.restored) app.review = app.leaving = app.room = null;
  app.plan = app.outcome = app.restored = null;
}

/** Adds an item to the hands-off list. */
export async function keep(item: Item, skip: boolean) {
  const list = await attempt(api.keep(item.id, skip, app.overview?.scan ?? 0));
  if (!list) return;
  app.boot!.saved.keep = list;
  // The item, or a folder containing it, may be selected.
  selection.clear();
  toast({ kept: list.at(-1)! });
  app.rev++;
}
export async function unkeep(path: string) {
  const list = await attempt(api.unkeep(path));
  if (!list) return;
  app.boot!.saved.keep = list;
  app.rev++;
}

/** Confirms that the user has seen the list was lost, which re-enables cleaning. */
export async function acceptKeep() {
  try {
    await api.acceptKeep();
    app.boot!.saved.keep_lost = false;
  } catch (e) {
    complain(e);
  }
}

let pokes = 0;
let pokeTimer: ReturnType<typeof setTimeout>;
export function poke() {
  clearTimeout(pokeTimer);
  pokeTimer = setTimeout(() => (pokes = 0), 2600);
  if (++pokes === 10) unlock('stop_poking');
  return pokes;
}
