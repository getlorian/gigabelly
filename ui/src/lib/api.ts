import { Channel, invoke } from '@tauri-apps/api/core';

export type Kind = 'other' | 'media' | 'code' | 'archive' | 'doc' | 'app' | 'image' | 'folder';
export type Refusal =
  | 'system' | 'in_trash' | 'essential' | 'secrets' | 'inside_package' | 'changed' | 'gone' | 'last_copy' | 'not_ours' | 'kept' | 'running' | 'admin' | 'no_remove' | 'fixed' | 'too_big' | 'no_copy';

export interface Disk { name: string; mount: string; fs: string; total: number; free: number; used: number; removable: boolean }
export interface Settings {
  lang: 'auto' | 'tr' | 'en';
  theme: 'system' | 'dark' | 'light';
  jokes: boolean;
  appetite: 'nibble' | 'normal' | 'feast';
  mascot: string;
  watch: boolean;
  every: 'week' | 'day' | 'never';
  alert: number;
  updates: boolean;
}
export interface Keep { path: string; skip: boolean }
export interface Boot {
  saved: { settings: Settings; achievements: Record<string, number>; tally: Record<string, number>; cleaned: number; /** By calendar year (UTC). */ cleaned_in: Record<string, number>; last_open: number; keep: Keep[]; keep_lost: boolean };
  disks: Disk[]; os: string; version: string; now: number;
  /** The settings file was damaged and has been recovered. */
  rescued: boolean;
  /** Newer version, if one has been found. */
  update: string | null;
  /** The app has just been updated. */
  updated: boolean;
}
/** `download` is a percentage. `wait`: a running job has to finish first. */
export type UpdateStep = { download: number } | 'wait' | 'install';
/** The version comes first. It may be newer than the one announced earlier. */
export type UpdateNews = UpdateStep | { version: string };
/** What the main window is asked to open from outside. */
export type Visit = 'check' | 'room' | 'weight' | 'health' | 'prefs' | 'apps' | 'toilet' | 'again' | 'dropped';
/** Contents of the small window. `more` is the growth since the scan before, `grown` what grew most. */
export interface Glimpse {
  settings: Settings; os: string; disk: Disk | null; others: Disk[]; more: number; grown: [name: string, bytes: number][];
  /** Time and size of the last scan. */
  scanned: number | null; size: number;
  /** A scan, search or cleanup is running. */
  busy: boolean;
  /** Bytes that can be removed safely, if that is worth mentioning. */
  spare: number | null;
}
/** A saved scan. `id` is its scan number. */
export interface Place { id: number; root: string; size: number; online: boolean }
/** Pieces of the home folder: folder names, `*` for all others. */
export interface Access { full: boolean; asked: boolean; pieces: string[]; only: string[] | null }
export interface Item {
  id: number; name: string; place: string; size: number; files: number; mtime: number;
  kind: Kind; dir: boolean; locked: Refusal | null;
}
/** The selection without items inside other selected ones. `gone` can no longer be selected. */
export interface Basket { items: Item[]; size: number; gone: number[] }
export interface Overview {
  /** Scan time. Also identifies the scan that the item ids belong to. */
  scan: number;
  root: string; whole_disk: boolean; size: number; files: number; folders: number; denied: number;
  /** Number of folders left out on request. */
  skipped: number;
  /** Adds up: found - shared + unseen - spare = used. For a whole disk or the home folder, at the time of the scan. */
  balance: { found: number; shared: number; unseen: number; spare: number; used: number } | null;
  disk: Disk | null; kinds: { kind: Kind; size: number; files: number }[]; suspects: Item[];
}
export interface Suggestion {
  rule: string; menu: 'dev' | 'junk'; risk: 'safe' | 'careful' | 'info'; size: number; items: number[]; details: Item[];
  /** What came back since the last cleanup, whose time is `since`. */
  refill: { size: number; since: number } | null;
}
export interface Army { size: number; waste: number; files: Item[] }
/** `unread`: HEIC photos that could not be opened and compared. */
export interface Looks { groups: Army[]; unread: number }
/** Data that cannot be recreated. */
export type Sensitive = 'wallet' | 'passwords' | 'photos' | 'messages' | 'notes' | 'browser';
export interface Plan {
  token: string; items: { id: number | null; path: string; size: number; files: number; dir: boolean; kind: Kind; changed: boolean; cloud: string | null; sensitive: Sensitive | null; vault: string | null; unsent: string | null }[];
  blocked: { path: string; reason: Refusal }[]; total: number; files: number;
}
export interface Outcome { count: number; undo: number | null; moved: number[]; bytes: number; files: number; failed: { path: string; error: string }[] }
/** A cleanup that can be undone. `ts` is both its time and its identifier. */
export interface Undoable { ts: number; count: number; bytes: number }
export interface Restored { count: number; bytes: number; failed: { path: string; error: string }[] }
export type Groups = 'none' | 'clones' | 'looks';
export interface Query { text: string; kind: Kind | null; min_mb: number; days: number }
export type What = 'app' | 'program' | 'cache' | 'logs' | 'state' | 'data' | 'agent';
export interface Part { key: number; path: string; what: What; size: number; files: number; risky: boolean }
/** For a Windows program or an app managed by a store, `path` is its id. */
export interface Glance { path: string; name: string; id: string }
export interface AppInfo { id: string; name: string; used: number | null; locked: Refusal | null; maker: string | null; version: string | null; parts: Part[];
  /** Name of the store that has to remove it. */
  store: string | null }
/** State of a started uninstaller or store. `open` is false too if it continues in another process. */
export interface Removal { gone: boolean; open: boolean }
export interface Apps { apps: AppInfo[]; orphans: { id: string; parts: Part[] }[] }
export interface Weigh {
  points: { ts: number; size: number; files: number; used: number }[];
  /** `name` is short, such as the app a folder belongs to. `id` is its place in the scan. */
  changes: Grown[]; root: string | null;
  /** Growth over about a week. `since` is the scan compared with, `grown` only what grew. */
  recent: { since: number; more: number; grown: Grown[] } | null;
}
export interface Grown { path: string; before: number; after: number; name: string; id: number | null }
export interface Room {
  /** Enough safe items for the target, or all there are. */
  picked: Suggestion[];
  /** Only the user can decide on these. */
  yours: Suggestion[]; size: number;
  /** Safe items that cannot be moved now. `tried`: a cleanup has already failed to move them. */
  stuck: Stuck[];
}
export interface Stuck { id: number; path: string; size: number; error: string; tried: boolean }
export interface Erased { count: number; bytes: number; failed: { path: string; error: string }[] }
/** A prepared move to another disk. `bytes` are copied, `size` is what the items take now. */
export interface Job {
  token: string; items: { path: string; bytes: number; size: number; files: number; dir: boolean; cloud: string | null }[];
  blocked: { path: string; reason: Refusal }[]; bytes: number; size: number; fits: boolean; disk: Disk;
}
export interface MoveTick { done: number; item: number }
export interface MoveDone { count: number; bytes: number; failed: { path: string; error: string }[]; undo: number | null; stopped: boolean }
export interface Away { ts: number; from: string; path: string; disk: string; size: number; online: boolean }
/** `comma`: the decimal sign is a comma. */
export interface ReportStyle { turkish: boolean; comma: boolean; date: string }
export interface Tick { files: number; bytes: number; denied: number; current: string }
export interface HuntTick { stage: number; done: number; total: number }
export type Condition = 'good' | 'worn' | 'failing' | 'unknown';
/** What the system reports about the computer. `null` stands for "not known". */
export interface Health {
  drive: { state: Condition; wear: number | null; hours: number | null; errors: number | null };
  /** `null` without a battery. */
  battery: { state: Condition; percent: number | null; cycles: number | null } | null;
  backup: { on: boolean | null; last: number | null };
}
/** `null` if the scan does not cover the folder. */
export interface Forgotten { downloads: Item[] | null; screenshots: Item[] | null }
/** Something that starts with the computer. `icon` is a key for `appIcon`. */
export interface Starter { name: string; icon: string | null; background: boolean }
export type Target = { type: 'disk'; mount: string } | { type: 'home' } | { type: 'pick' } | { type: 'again' } | { type: 'dropped' };

type Args = Record<string, unknown>;
export const inApp = '__TAURI_INTERNALS__' in window;

/** In a plain browser (`npm run ui`), the dev build returns mock data. */
async function call<T>(cmd: string, args: Args = {}, onTick?: (t: never) => void): Promise<T> {
  if (import.meta.env.DEV && !inApp) {
    const { mock } = await import('./mock');
    return (await mock(cmd, args, onTick as (t: unknown) => void)) as T;
  }
  if (onTick) {
    const ch = new Channel<never>();
    ch.onmessage = onTick;
    args = { ...args, onTick: ch };
  }
  return invoke<T>(cmd, args);
}

export const api = {
  bootstrap: () => call<Boot>('bootstrap'),
  disks: () => call<Disk[]>('list_disks'),
  saveSettings: (settings: Settings) => call<void>('save_settings', { settings }),
  unlock: (id: string) => call<boolean>('unlock', { id }),
  /** Raises stored counters to these values. */
  tally: (values: Record<string, number>) => call<void>('tally', { values }),
  scan: (target: Target, onTick: (t: Tick) => void) => call<boolean>('scan', { target }, onTick),
  cancel: () => call<void>('cancel'),
  overview: () => call<Overview>('overview'),
  search: (query: Query) => call<{ items: Item[]; more: number }>('search', { query }),
  recall: () => call<boolean>('recall'),
  folder: (id: number) => call<{ items: Item[]; more: number }>('folder', { id }),
  nodeInfo: (id: number) => call<{ item: Item; crumbs: [number, string][] }>('node_info', { id }),
  bigBoys: (kind: Kind | null) => call<Item[]>('big_boys', { kind }),
  forgotten: (months: number) => call<Forgotten>('forgotten', { months }),
  startupList: () => call<Starter[]>('startup_list'),
  openStartupSettings: () => call<void>('open_startup_settings'),
  /** Asks where to save the picture. False if the user cancels. */
  saveCard: (png: Uint8Array) => (inApp ? invoke<boolean>('save_card', png) : call<boolean>('save_card')),
  fossils: (years: number) => call<Item[]>('fossils', { years }),
  suggestions: () => call<Suggestion[]>('suggestions'),
  findClones: (minMb: number, onTick: (t: HuntTick) => void) => call<Army[]>('find_clones', { minMb }, onTick),
  findLooks: (onTick: (t: HuntTick) => void) => call<Looks>('find_looks', {}, onTick),
  thumb: (id: number) => call<ArrayBuffer>('thumb', { id }),
  preview: (id: number) => call<void>('preview', { id }),
  makePlan: (ids: number[], groups: Groups, scan: number) => call<Plan>('make_plan', { ids, groups, scan }),
  undoList: () => call<Undoable[]>('undo_list'),
  undoBatch: (ts: number) => call<Restored>('undo_batch', { ts }),
  glanceApps: () => call<Glance[]>('glance_apps'),
  appIcon: (path: string) => call<ArrayBuffer>('app_icon', { path }),
  listApps: (fresh: boolean, onTick: (t: HuntTick) => void) => call<Apps>('list_apps', { fresh }, onTick),
  planApps: (keys: number[]) => call<Plan>('plan_apps', { keys }),
  uninstallApp: (key: number) => call<boolean>('uninstall_app', { key }),
  uninstallState: () => call<Removal>('uninstall_state'),
  uninstallRest: () => call<Part[]>('uninstall_rest'),
  openAppSettings: () => call<void>('open_app_settings'),
  revealPart: (key: number) => call<void>('reveal_part', { key }),
  keep: (id: number, skip: boolean, scan: number) => call<Keep[]>('keep', { id, skip, scan }),
  unkeep: (path: string) => call<Keep[]>('unkeep', { path }),
  acceptKeep: () => call<void>('accept_keep'),
  localSnapshots: () => call<number>('local_snapshots'),
  health: () => call<Health>('health'),
  openBackupSettings: () => call<void>('open_backup_settings'),
  takeVisit: () => call<Visit | null>('take_visit'),
  glance: () => call<Glimpse>('glance'),
  glanceFit: (height: number, open: boolean) => call<void>('glance_fit', { height, open }),
  glanceScan: (onTick: (bytes: number) => void) => call<void>('glance_scan', {}, onTick),
  glanceClose: () => call<void>('glance_close'),
  glanceGo: (page: Visit) => call<void>('glance_go', { page }),
  setTexts: (texts: Record<string, string>) => call<void>('set_texts', { texts }),
  setWatch: (on: boolean) => call<void>('set_watch', { on }),
  executePlan: (token: string, onTick: (t: [number, number]) => void) => call<Outcome>('execute_plan', { token }, onTick),
  reveal: (id: number) => call<void>('reveal', { id }),
  basket: (ids: number[], scan: number) => call<Basket>('basket', { ids, scan }),
  toiletSize: () => call<number | null>('toilet_size'),
  toiletMixed: () => call<boolean>('toilet_mixed'),
  toiletOpen: () => call<void>('toilet_open'),
  toiletFlush: () => call<void>('toilet_flush'),
  history: () => call<Weigh>('weight_history'),
  saveReport: (format: 'html' | 'csv' | 'json', priv: boolean, style: ReportStyle) => call<boolean>('save_report', { format, private: priv, style }),
  makeRoom: (bytes: number) => call<Room>('make_room', { bytes }),
  eraseOurs: (batches: number[], onTick: (n: number) => void) => call<Erased>('erase_ours', { batches }, onTick),
  moveTargets: () => call<Disk[]>('move_targets'),
  planMove: (ids: number[], scan: number, mount: string) => call<Job>('plan_move', { ids, scan, mount }),
  executeMove: (token: string, onTick: (t: MoveTick) => void) => call<MoveDone>('execute_move', { token }, onTick),
  movedList: () => call<Away[]>('moved_list'),
  revealMoved: (index: number) => call<void>('reveal_moved', { index }),
  places: () => call<Place[]>('places'),
  openPlace: (id: number) => call<void>('open_place', { id }),
  access: () => call<Access>('access'),
  setPieces: (only: string[] | null) => call<void>('set_pieces', { only }),
  checkUpdate: () => call<string | null>('check_update'),
  openIssues: () => call<void>('open_issues'),
  versions: () => call<string>('versions'),
  noteError: (code: string) => call<void>('note_error', { code }),
  installUpdate: (onTick: (news: UpdateNews) => void) => call<void>('install_update', {}, onTick),
  openReleases: () => call<void>('open_releases'),
  openPrivacySettings: (page: 'disk' | 'finder') => call<void>('open_privacy_settings', { page }),
};
