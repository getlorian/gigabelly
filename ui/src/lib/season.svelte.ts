/** Snow season: the date range and the user setting. */
import { clock } from './clock';

/** Season bounds as [month, day], inclusive. Repeats every year. */
const FROM = [12, 15] as const;
const TO = [1, 15] as const;
const KEY = 'snow';

const inSeason = () => {
  const d = clock();
  const day = (d.getMonth() + 1) * 100 + d.getDate();
  // The season spans the new year.
  return day >= FROM[0] * 100 + FROM[1] || day <= TO[0] * 100 + TO[1];
};
const wanted = () => {
  try { return localStorage.getItem(KEY) !== 'off'; } catch { return true; }
};
export const winter = $state({ here: inSeason(), on: wanted() });

export function toggleSnow() {
  winter.on = !winter.on;
  try { localStorage.setItem(KEY, winter.on ? 'on' : 'off'); } catch { /* The setting then lasts until the window closes. */ }
}
/** Rechecks the season every minute, since the app may stay open for weeks. */
export function watchSeason() {
  const timer = setInterval(() => (winter.here = inSeason()), 60_000);
  return () => clearInterval(timer);
}

/** Elements snow can lie on. The uppermost one on the page gets it. */
export const ledges = new Set<HTMLElement>();
export function ledge(el: HTMLElement) {
  ledges.add(el);
  return () => void ledges.delete(el);
}
