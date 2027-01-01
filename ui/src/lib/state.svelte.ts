import { note } from './trouble';
import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import { listen } from '@tauri-apps/api/event';
import { api, inApp, type Boot, type Groups, type Health, type Item, type Keep, type Kind, type Outcome, type Overview, type Part, type Plan, type Refusal, type Restored, type Room, type Suggestion, type Target, type Tick, type UpdateStep } from './api';
import type { Pool } from './dive';
import { yearOf } from './summary';
import { checkDisk, cleaned, scanned, started } from './progress';
import { ACHIEVEMENTS, type AchievementId } from './achievements';

export type View =
  | 'check' | 'diet' | 'forgotten' | 'health' | 'map' | 'boys' | 'fossils' | 'clones' | 'apps' | 'startup' | 'toilet' | 'prefs' | 'weight' | 'report' | 'awards';
/** Entries of the menu with their pages. A section has the id of its first page. */
export const SECTIONS = {
  check: ['check', 'diet', 'forgotten', 'health'],
  map: ['map', 'boys', 'fossils', 'clones'],
  apps: ['apps', 'startup'],
  toilet: ['toilet'],
  prefs: ['prefs', 'weight', 'report', 'awards'],
} as const satisfies Partial<Record<View, readonly View[]>>;
export type Section = keyof typeof SECTIONS;
export const MENU = Object.keys(SECTIONS) as Section[];
const has = (s: Section, v: View) => (SECTIONS[s] as readonly View[]).includes(v);
export const sectionOf = (v: View) => MENU.find((s) => has(s, v))!;
/** Pages that share a section with `v`, or an empty list if it has only one. */
export const tabsOf = (v: View): readonly View[] => {
  const all = SECTIONS[sectionOf(v)];
  return all.length > 1 ? all : [];
};

export interface Leaving {
  name: string; path?: string; note: string; locked: Refusal | null; parts: Part[]; picked: SvelteSet<number>;
  /** The parts were left behind by a Windows program that is already gone. */
  left?: boolean;
  /** Name of the store that has to remove it. */
  store?: string | null;
}
/** Something thrown to Belly. `x` and `y` are the center of its origin. */
export interface Bait { path: string; name: string; x: number; y: number }
export const app = $state({
  boot: null as Boot | null,
  /** The welcome page is open. */
  welcome: false,
  /** The welcome page has just closed, and the mascot falls into the next one. */
  falls: false,
  view: 'check' as View,
  overview: null as Overview | null,
  /** Progress of a running update. Stays at the last step until the app restarts. */
  updating: null as UpdateStep | null,
  scanning: false,
  tick: null as Tick | null,
  /** Incremented when the scanned tree changes, so that open views reload. */
  rev: 0,
  mapRoot: 0,
  /** Where the current page wants Belly to sit. */
  place: null as HTMLElement | null,
  /** Belly's role at `place`, if not the default one. */
  part: null as 'asking' | 'glad' | 'guilty' | 'innocent' | null,
  /** What the mascot says there, instead of its usual line. */
  line: null as string | null,
  health: null as Health | null,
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
  /** An app that has just been removed by its uninstaller or its store. */
  eaten: null as { path: string; name: string } | null,
  /** A very big file has just been picked. */
  heavy: false,
  /** The mascot's twin may appear. */
  twin: false,
  /** The mascot has arrived at `place`. */
  seated: false,
  /** File type that the page for large files opens with. */
  boysKind: '' as Kind | '',
  /** The cleanup list, and how much space it should free. Kept here because the list is closed while the confirmation is open. */
  room: null as RoomState | null,
  /** Items that are being moved to another disk. */
  moving: null as { ids: number[]; size: number; running: boolean } | null,
  /** The app whose parts are being chosen for removal. */
  leaving: null as Leaving | null,
  /** The trash page should ask at once whether to empty the trash. */
  emptying: false,
  /** The details on the start page are open. `null` until the user has decided. */
  details: null as boolean | null,
  plan: null as Plan | null,
  progress: null as [number, number] | null,
  outcome: null as Outcome | null,
  /** Result of the last undo. */
  restored: null as Restored | null,
  /** Folders are being rechecked before asking for confirmation. */
  planning: false,
  /** The previous scan is being loaded. */
  recalling: false,
  /** Kind of the groups shown last on the page for duplicates. */
  groups: 'none' as Groups,
  /** The hovered or focused row. The space bar previews it. */
  hot: null as Item | null,
  menu: null as { x: number; y: number; item: Item } | null,
  /** Item explained in the "What is this?" sheet. */
  about: null as Item | null,
  /** Incremented by the search shortcut. */
  find: 0,
  /** A folder is being dragged over the window. */
  hover: false,
  toasts: [] as { key: number; id?: AchievementId; error?: string; kept?: Keep; update?: string; updated?: string }[],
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
/** Items selected on the page for duplicates. One member of each group has to stay, also if they are removed from another page. */
const grouped = new Set<number>();
export function pick(item: Item) {
  if (item.locked) return;
  selection.set(item.id, item.size);
  if (app.view === 'clones') grouped.add(item.id);
}
export function toggle(item: Item) {
  if (!selection.delete(item.id)) pick(item);
}
/** Deselects the duplicates. The engine only knows the groups of the last search. */
export function dropGrouped() {
  for (const id of grouped) selection.delete(id);
  grouped.clear();
}
/** Items found by a rule for developers, for the achievements. */
const developer = new Set<number>();
export function noteDeveloper(found: Suggestion[]) {
  for (const s of found) if (s.menu === 'dev') s.items.forEach((i) => developer.add(i));
}
/** Deselects what was removed or is protected now. */
async function prune() {
  if (!selection.size || !app.overview) return;
  const b = await api.basket([...selection.keys()], app.overview.scan).catch(console.warn);
  b?.gone.forEach((id) => selection.delete(id));
}
/** Bytes in the trash. Without permission to read it, only what this app put there. */
export async function trashSize() {
  const size = await api.toiletSize().catch(() => null);
  return size ?? (await api.undoList().catch(() => [])).reduce((s, u) => s + u.bytes, 0);
}

export function go(view: View) {
  if (view !== app.view) app.hot = null;
  app.view = view;
}
export function openInMap(id: number) {
  app.mapRoot = id;
  go('map');
}

let toastKey = 0;
function toast(t: { id?: AchievementId; error?: string; kept?: Keep; update?: string; updated?: string }) {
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
/** Installs the newest version. The app restarts at the end. */
export async function update() {
  if (app.updating !== null) return;
  app.updating = { download: 0 };
  try {
    await api.installUpdate((news) => {
      if (typeof news === 'object' && 'version' in news) app.boot!.update = news.version;
      else app.updating = news;
    });
  } catch (e) {
    app.updating = null;
    complain(e);
  }
}
export function complain(e: unknown) {
  console.warn(e);
  note(e);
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

export async function boot() {
  const fresh = await api.bootstrap();
  const { last_open, keep_lost } = fresh.saved;
  // Lost settings do not make this the first start.
  app.welcome = !last_open && !keep_lost && !fresh.rescued;
  app.boot = fresh;
  if (last_open && fresh.now - last_open > 30 * 86400) unlock('lonely');
  started();
  checkDisk();
  if (app.boot.saved.keep_lost) complain('keep_lost');
  else if (app.boot.rescued) complain('rescued');
  if (inApp) {
    listen<boolean>('hover', (e) => (app.hover = e.payload && !busy()));
    listen('visit', visit);
    // A scan ran while the window was closed. The old ids are invalid.
    listen('rescanned', () => attempt(reload().then(scanned)));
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
    // The app may have been started by a notification or a context menu.
    visit();
  }
  if (app.boot.updated) toast({ updated: app.boot.version });
  if (app.boot.update) announce(app.boot.update);
  if (import.meta.env.DEV && !inApp) {
    const { scenario } = await import('./mock');
    if (scenario.scanned) app.overview = await api.overview();
    if (scenario.view) app.view = scenario.view as View;
  }
}

/** Opens what was asked for from outside: the menu bar, a notification or a context menu. */
async function visit() {
  // While the last scan is loading, the request waits. `boot` asks again.
  if (app.recalling) return;
  const page = await attempt(api.takeVisit());
  if (!page || busy()) return;
  app.welcome = false;
  app.leaving = app.about = app.menu = null;
  if (page === 'weight' || page === 'health' || page === 'prefs' || page === 'apps' || page === 'toilet') return go(page);
  go('check');
  if (page === 'dropped' || (page === 'again' && app.overview)) scan({ type: page });
  else if (page === 'room' && app.overview) openRoom();
}

export interface RoomState { bytes: number; data: Room | null; on: SvelteSet<number>; /** The complete list is shown. */ full: boolean }
/** Larger than any disk: stands for everything that can go. */
export const ALL = Number.MAX_SAFE_INTEGER;
export const openRoom = (full = false) => { app.room = { bytes: ALL, data: null, on: new SvelteSet(), full }; };

/** True while something is open or running that a new scan would invalidate. */
export const busy = () => app.scanning || app.planning || !!app.room || !!app.moving || !!app.plan || !!app.outcome || !!app.restored;
export async function loadHealth() {
  app.health = await api.health().catch((e) => (console.warn(e), app.health));
}
export const onMac = () => app.boot?.os === 'macos';
export const onWindows = () => app.boot?.os === 'windows';

async function reload() {
  selection.clear();
  grouped.clear();
  developer.clear();
  app.menu = app.hot = null;
  // Moving does not depend on the ids of the old scan once it runs.
  if (!app.progress) app.leaving = app.plan = app.room = null;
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
  if (!s.jokes) unlock('fun_police');
}

export async function scan(target: Target) {
  if (app.scanning) return;
  app.scanning = true;
  app.tick = null;
  try {
    if (await api.scan(target, (t) => { app.tick = t; })) {
      await reload();
      app.view = 'check';
      scanned();
      if (new Date().getHours() === 3) unlock('go_to_sleep');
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
  app.progress = null;
  const mine = ++request;
  // Planning is usually instant. The progress state appears only after 180 ms.
  const slow = setTimeout(() => { if (mine === request) app.planning = true; }, 180);
  const p = await attempt(ask());
  clearTimeout(slow);
  if (mine !== request) return;
  app.planning = false;
  // The result of the previous cleanup stays on screen until the new plan is there.
  app.outcome = app.restored = null;
  app.plan = p ?? null;
}
/** The groups that the items of the current plan belong to. */
let planned: Groups = 'none';
export function openPlan(ids: number[]) {
  const scan = app.overview?.scan;
  if (!ids.length || scan === undefined) return;
  const groups = (planned = app.view === 'clones' || ids.some((i) => grouped.has(i)) ? app.groups : 'none');
  return plan(() => api.makePlan(ids, groups, scan));
}
export function planApps(keys: number[]) {
  if (!keys.length) return;
  planned = 'none';
  return plan(() => api.planApps(keys));
}

/** Whether the cleanup removed the app itself and not only some of its parts. */
export const tookApp = (l: Leaving, o: Outcome) =>
  o.count > 0 && l.parts.some((p) => p.what === 'app' && l.picked.has(p.key)) && !o.failed.some((f) => f.path === l.path);

/** Reloads after files have moved. */
export async function moved() {
  app.mapRoot = 0;
  if (app.overview) app.overview = (await attempt(api.overview())) ?? app.overview;
  await prune();
  app.rev++;
}

/** Mirrors what the engine saves. `when` in Unix seconds; negative to take back a cleanup. */
export function countCleaned(bytes: number, when = Date.now() / 1000) {
  const { saved } = app.boot!;
  const year = yearOf(when);
  saved.cleaned = Math.max(0, saved.cleaned + bytes);
  saved.cleaned_in[year] = Math.max(0, (saved.cleaned_in[year] ?? 0) + bytes);
}
export async function executePlan() {
  if (!app.plan || app.progress) return;
  app.progress = [0, 0];
  try {
    app.outcome = await api.executePlan(app.plan.token, (t) => { app.progress = t; });
    app.outcome.moved.forEach((id) => selection.delete(id));
    countCleaned(app.outcome.bytes);
    const gone = new Set(app.outcome.moved.filter((id) => developer.has(id)));
    const dev = app.plan.items.reduce((s, i) => s + (i.id !== null && gone.has(i.id) ? i.size : 0), 0);
    cleaned(app.outcome, app.view, dev, planned, !!app.leaving && tookApp(app.leaving, app.outcome));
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
  countCleaned(-r.bytes, ts);
  app.plan = app.leaving = app.room = app.moving = app.outcome = null;
  app.restored = r;
  if (r.bytes >= 10 * gigabyte()) unlock('indecisive');
  await moved();
}

export function closePlan() {
  if (app.progress) return;
  request++;
  app.planning = false;
  // Backing out of the confirmation returns to the list. Finishing closes both.
  if (app.outcome || app.restored) app.leaving = app.room = null;
  app.plan = app.outcome = app.restored = null;
}

/** Adds an item to the hands-off list. */
export async function keep(item: Item, skip: boolean) {
  const list = await attempt(api.keep(item.id, skip, app.overview?.scan ?? 0));
  if (!list) return;
  app.boot!.saved.keep = list;
  // The item, or a folder containing it, may be selected.
  await prune();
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
  if (++pokes === 50) unlock('stop_poking');
  return pokes;
}
