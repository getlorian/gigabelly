/** Counters behind the achievements. The backend stores them and never lowers one. */
import { IN_BYTES, LIST, type Stat } from './achievements';
import { api, type Outcome } from './api';
import { clock, dayOf, weekOf } from './clock';
import { app, gigabyte, unlock, type View } from './state.svelte';

const tally = () => app.boot!.saved.tally;
export function valueOf(stat: Stat): number {
  if (stat === 'cleaned') return app.boot!.saved.cleaned;
  if (stat === 'days') return dayOf(clock()) - (tally().first_day ?? dayOf(clock()));
  return tally()[stat] ?? 0;
}
export const goalOf = ([stat, n]: readonly [Stat, number]) => (IN_BYTES.has(stat) ? n * gigabyte() : n);

export function checkGoals() {
  for (const [id, a] of LIST) if (a.goal && valueOf(a.goal[0]) >= goalOf(a.goal)) unlock(id);
}
function save(values: Record<string, number>) {
  Object.assign(tally(), values);
  api.tally(values).catch(console.warn);
  checkGoals();
}
export function add(stat: Stat, by = 1) {
  if (by > 0) save({ [stat]: valueOf(stat) + Math.round(by) });
}
/** Counts a day or week once. An earlier one, after the clock was set back, does not count. */
function once(stat: Stat, period: number) {
  if ((tally()[`${stat}_last`] ?? 0) < period) save({ [stat]: valueOf(stat) + 1, [`${stat}_last`]: period });
}

export function started() {
  if (tally().first_day === undefined) {
    // Versions without counters stored only the dates of the achievements.
    const known = Object.values(app.boot!.saved.achievements).map((ts) => dayOf(new Date(ts * 1000)));
    save({ first_day: Math.min(dayOf(clock()), ...known) });
  } else checkGoals();
}
export function scanned() {
  once('weeks', weekOf(clock()));
  add('files', app.overview?.files ?? 0);
  checkDisk();
  if (clock().getMonth() === 0 && clock().getDate() === 1) unlock('new_year');
}
export function flushed() {
  once('flush_days', dayOf(clock()));
}
/** `view` is the page the items were chosen on. `dev` is the size of developer files. `uninstalled` means the app itself was removed. */
export function cleaned(o: Outcome, view: View, dev: number, groups: string, uninstalled: boolean) {
  if (!o.count) return;
  const now = clock();
  if (o.bytes >= gigabyte()) once('clean_days', dayOf(now));
  if (o.bytes >= 25 * gigabyte()) unlock('big_gulp');
  if (now.getDay() === 5 && now.getDate() === 13) unlock('friday_13');
  if (groups === 'clones') add('clones', o.bytes);
  if (groups === 'looks') add('photos', o.count);
  if (view === 'fossils') add('fossils', o.count);
  add('dev', dev);
  if (uninstalled) add('apps');
  checkGoals();
}
/** Looks at the system disk, which is always the first one. */
export function checkDisk() {
  const first = app.boot!.disks[0];
  // `disks` is not refreshed by a scan.
  const d = app.overview?.disk?.mount === first?.mount ? app.overview?.disk : first;
  if (!d?.total) return;
  const full = d.used / d.total;
  if (full >= 0.9 && !tally().was_full) save({ was_full: 1 });
  if (full <= 0.7 && tally().was_full) unlock('comeback');
  if (Math.floor(d.free / gigabyte()) === 69) unlock('nice');
  if (Math.floor(full * 1000) === 420) unlock('answer');
}
