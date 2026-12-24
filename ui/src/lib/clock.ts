/** Dev only overrides from the URL hash in `npm run ui`, e.g. `#now=2026-12-31T23:59:45` or `#idle=4`. */
export const wish = (key: string) => (import.meta.env.DEV ? new URLSearchParams(location.hash.slice(1)).get(key) : null);
export const shift = wish('now') ? new Date(wish('now')!).getTime() - Date.now() : 0;
export const clock = () => new Date(Date.now() + shift);
