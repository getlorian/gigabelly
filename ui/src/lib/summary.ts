/** Picks what the summary card can show. Kept free of texts and state, so that it can be tested. */

/** `year` is null for the whole time, which began on `since` (Unix seconds, if known). */
export interface Period { year: number | null; since: number | null; bytes: number }
interface Counted { cleaned: number; cleaned_in: Record<string, number>; tally: Record<string, number> }

const DAY = 86_400;
export const yearOf = (secs: number) => new Date(secs * 1000).getUTCFullYear();

/** Newest first. `now` in Unix seconds. */
export function periods(s: Counted, now: number): Period[] {
  const first = s.tally.first_day === undefined ? null : s.tally.first_day * DAY;
  const year = yearOf(now);
  // Years were not counted in earlier versions. In the first year, everything belongs to it.
  const counted = first !== null && yearOf(first) === year ? s.cleaned : (s.cleaned_in[year] ?? 0);
  const all: Period[] = [
    { year, since: null, bytes: counted },
    { year: year - 1, since: null, bytes: s.cleaned_in[year - 1] ?? 0 },
  ];
  // The whole time says nothing new if it is the same as a single year.
  if (!all.some((p) => p.bytes === s.cleaned)) all.push({ year: null, since: first, bytes: s.cleaned });
  return all.filter((p) => p.bytes > 0);
}
