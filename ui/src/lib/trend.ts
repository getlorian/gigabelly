/** Estimates when a disk is full from earlier scans. */
export interface Point { ts: number; size: number; used?: number }

const DAY = 86400;
const WINDOW = 120 * DAY;

/**
 * Typical growth in bytes per day, or 0 if unknown. This is the median of the rates between
 * neighbouring scans, weighted by time, so a single cleanup or download does not decide it.
 */
export function pace(points: Point[]): number {
  const recent = points.filter((p) => p.ts >= (points.at(-1)?.ts ?? 0) - WINDOW);
  // Usage of the whole disk is better than the scanned folder, but old scans did not record it.
  const known = recent.filter((p) => p.used);
  const p = known.length >= 4 ? known.map((x) => ({ ts: x.ts, size: x.used! })) : recent;
  if (p.length < 4 || p.at(-1)!.ts - p[0]!.ts < 7 * DAY) return 0;
  const steps = p.slice(1).map((b, i) => ({ time: b.ts - p[i]!.ts, rate: (b.size - p[i]!.size) / Math.max(1, b.ts - p[i]!.ts) }))
    .sort((a, b) => a.rate - b.rate);
  let half = steps.reduce((s, x) => s + x.time, 0) / 2;
  const middle = steps.find((x) => (half -= x.time) <= 0);
  return Math.max(0, (middle?.rate ?? 0) * DAY);
}

/** Days until `free` bytes are used up, or infinity. */
export const daysLeft = (points: Point[], free: number) => {
  const rate = pace(points);
  return rate > 0 ? free / rate : Infinity;
};
