/** What an amount of disk space means in everyday terms. */
export type Verdict = 'full' | 'low' | 'fine' | 'plenty';

const GB = 1e9;
export function verdict(free: number, total: number): Verdict {
  const part = total ? free / total : 0;
  if (free < 10 * GB || (part < 0.05 && free < 100 * GB)) return 'full';
  // From 90% on, the notification about a full disk may already have appeared.
  if (part <= 0.1 || (part <= 0.15 && free < 100 * GB)) return 'low';
  return part >= 0.5 ? 'plenty' : 'fine';
}

/** Typical sizes: a phone photo, a song and an hour of 1080p phone video. */
const SIZES = { photos: 3e6, songs: 8e6, hours: 4 * GB };
export type Unit = keyof typeof SIZES;

/** One significant digit, because the sizes are only typical. */
const round = (n: number) => {
  const step = 10 ** Math.floor(Math.log10(n));
  return Math.floor(n / step) * step;
};
/** Two comparisons for an amount of space, or none if it is too small to matter. */
export function worth(bytes: number): { unit: Unit; n: number }[] {
  if (bytes < 1e8) return [];
  const units: Unit[] = bytes >= 2 * SIZES.hours ? ['photos', 'hours'] : ['photos', 'songs'];
  return units.map((unit) => ({ unit, n: round(bytes / SIZES[unit]) }));
}
