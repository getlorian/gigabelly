/** Names the app a cache or log folder belongs to. */
import { api, type Item } from './api';

const PROFILE_PARTS = ['Cache', 'Code Cache', 'GPUCache'];
let names = $state.raw<ReadonlyMap<string, string> | null>(null);
let asked = false;

/** App names by bundle id, in lower case. Null until loaded; stays null if that fails. */
export function appNames() {
  if (!asked) {
    asked = true;
    api.glanceApps().then((g) => (names = new Map(g.filter((x) => x.id).map((x) => [x.id.toLowerCase(), x.name]))), console.warn);
  }
  return names;
}

/** Returns the folder name if the app is unknown. */
export function ownerName(d: Item, names: ReadonlyMap<string, string> | null): string {
  const known = names?.get(d.name.toLowerCase());
  if (known) return known;
  const place = d.place.split(/[\\/]/);
  // Browser profiles: ".../Slack/Cache" or ".../Chrome/User Data/Default/Cache".
  if (PROFILE_PARTS.includes(d.name)) {
    const data = place.lastIndexOf('User Data');
    const app = data > 0 ? place[data - 1] : place.at(-1);
    if (app) return `${app} (${d.name})`;
  }
  return d.name;
}
