/** Dev only overrides from the URL hash in `npm run ui`, e.g. `#now=2026-12-31T23:59:45` or `#idle=4`. */
export const wish = (key: string) => (import.meta.env.DEV ? new URLSearchParams(location.hash.slice(1)).get(key) : null);
export const shift = wish('now') ? new Date(wish('now')!).getTime() - Date.now() : 0;
export const clock = () => new Date(Date.now() + shift);

/** Days since 1970 in local time. */
export const dayOf = (d: Date) => Math.floor(Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()) / 86_400_000);
/** Weeks since 1970, starting on Monday. January 1, 1970 was a Thursday. */
export const weekOf = (d: Date) => Math.floor((dayOf(d) + 3) / 7);
