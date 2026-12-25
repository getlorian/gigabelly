import { datesFor, numbersFor } from './locale';
import { app, lang, mainDisk } from './state.svelte';

const NUMBERS = numbersFor(navigator.language);
const DATES = datesFor(navigator.language);
const locale = () => (lang() === 'tr' ? 'tr-TR' : NUMBERS);
const dateLocale = () => (lang() === 'tr' ? 'tr-TR' : DATES);

/** Uses the system file manager's units: 1000 on macOS, 1024 on Windows. */
export function splitBytes(b: number): [value: string, unit: string] {
  const base = app.boot?.os === 'windows' ? 1024 : 1000;
  const units = ['B', 'KB', 'MB', 'GB', 'TB', 'PB'];
  let i = 0;
  while (b >= base && i < units.length - 1) {
    b /= base;
    i++;
  }
  const digits = i < 2 || b >= 100 ? 0 : b >= 10 ? 1 : 2;
  return [b.toLocaleString(locale(), { maximumFractionDigits: digits }), units[i]!];
}
export const bytes = (b: number) => splitBytes(b).join('\u00a0');
export const count = (n: number) => n.toLocaleString(locale());
export const decimalComma = () => (1.5).toLocaleString(locale()).includes(',');
export const percent = (f: number) =>
  (Math.floor(f * 100) / 100).toLocaleString(locale(), { style: 'percent', maximumFractionDigits: 0 });
export const date = (ts: number) =>
  new Date(ts * 1000).toLocaleDateString(dateLocale(), { year: 'numeric', month: 'short', day: 'numeric' });
export const dateTime = (ts: number) =>
  new Date(ts * 1000).toLocaleString(dateLocale(), { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' });
/** A day relative to today, such as "yesterday" or "3 days ago". */
export const daysAgo = (ts: number) => {
  const midnight = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  // Rounded, because a day can have 23 or 25 hours.
  const days = Math.round((midnight(new Date(ts * 1000)) - midnight(new Date())) / 86_400_000);
  return new Intl.RelativeTimeFormat(lang(), { numeric: days < -1 ? 'always' : 'auto' }).format(Math.min(0, days), 'day');
};
/** Shortens a home directory path: `/Users/ada/dev` becomes `~/dev`. */
export const shortPath = (p: string) => p.replace(/^(\/Users\/[^/]+|\/home\/[^/]+|[A-Z]:\\Users\\[^\\]+)(?=[\\/]|$)/, '~');
/** Full path of an item, with the separator of its system. */
export const pathOf = (i: { place: string; name: string }) => {
  const sep = i.place.includes('\\') ? '\\' : '/';
  return i.place + (i.place && !i.place.endsWith(sep) ? sep : '') + i.name;
};
/** Name of a disk. Windows disks are also told apart by their letter. */
export const diskName = (d: { name: string; mount: string }) => {
  const letter = /^[A-Z]:/.exec(d.mount)?.[0];
  return letter && d.name ? `${d.name} (${letter})` : d.name || letter || d.mount;
};
/** Display name of the scanned root: the disk name instead of "/". */
export const placeName = (root: string) => {
  const d = mainDisk();
  return d && root === d.mount ? diskName(d) : shortPath(root);
};
