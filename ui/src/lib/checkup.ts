/** Judges the health report. Kept free of texts and state, so that it can be tested. */
import type { Health } from './api';
import type { Verdict } from './space';

/** `hint`: worth a look. `bad`: data is at risk. */
export type Level = 'good' | 'hint' | 'bad' | 'unknown';
export type Part = 'drive' | 'battery' | 'backup' | 'space';
const OLD_BACKUP = 30 * 86_400;
const LEVELS = { good: 'good', worn: 'hint', failing: 'bad', unknown: 'unknown' } as const;

export const isOld = (last: number | null, now: number) => last !== null && now - last > OLD_BACKUP;

/** `now` in Unix seconds. Computers without a battery get no row for it. */
export function checkup(h: Health, space: Verdict | null, now: number): { all: Level; parts: { part: Part; level: Level }[] } {
  const { on, last } = h.backup;
  const parts: { part: Part; level: Level }[] = [
    { part: 'drive', level: LEVELS[h.drive.state] },
    { part: 'backup', level: on === null ? 'unknown' : on && !isOld(last, now) ? 'good' : 'hint' },
  ];
  // A weak battery is a nuisance, but does not endanger any files.
  if (h.battery) parts.push({ part: 'battery', level: h.battery.state === 'failing' ? 'hint' : LEVELS[h.battery.state] });
  if (space) parts.push({ part: 'space', level: space === 'full' || space === 'low' ? 'hint' : 'good' });
  const any = (l: Level) => parts.some((p) => p.level === l);
  const all = any('bad') ? 'bad' : any('hint') ? 'hint' : h.drive.state === 'unknown' ? 'unknown' : 'good';
  return { all, parts };
}
