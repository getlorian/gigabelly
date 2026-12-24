/**
 * A tiny camera for drawing solid things as SVG. You look from a little above
 * and to the side. x runs along the thing's width, y towards its front, z up.
 */
const TURN = (36 * Math.PI) / 180;
const DOWN = (34 * Math.PI) / 180;
const [ct, st, cd, sd] = [Math.cos(TURN), Math.sin(TURN), Math.cos(DOWN), Math.sin(DOWN)];

export type Point = [x: number, y: number];
export const see = (x: number, y: number, z: number): Point => [x * ct + y * st, (y * ct - x * st) * sd - z * cd];

/** A horizontal slice: half width, half length, place along y, height, and how boxy (2 = oval). */
export interface Slice { w: number; l: number; y: number; z: number; box?: number }

const STEPS = 60;
const ring = ({ w, l, y, z, box = 2 }: Slice): Point[] =>
  Array.from({ length: STEPS }, (_, i) => {
    const a = (i / STEPS) * 2 * Math.PI;
    const round = (v: number) => Math.sign(v) * Math.abs(v) ** (2 / box);
    return see(w * round(Math.cos(a)), y + l * round(Math.sin(a)), z);
  });
const line = (p: Point[]) => `M${p.map(([x, y]) => `${x.toFixed(1)} ${y.toFixed(1)}`).join('L')}Z`;
export const slice = (s: Slice) => line(ring(s));

/** The smallest rounded shape around some points, always drawn the same way round. */
function around(points: Point[]): Point[] {
  const p = [...points].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const half = (from: Point[]) => {
    const out: Point[] = [];
    for (const c of from) {
      while (out.length > 1) {
        const [a, b] = [out.at(-2)!, out.at(-1)!];
        if ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) > 0) break;
        out.pop();
      }
      out.push(c);
    }
    return out.slice(0, -1);
  };
  return [...half(p), ...half(p.reverse())];
}

/** What slices stacked on each other cover, smoothly joined, from the lowest up. */
export function stack(slices: Slice[]): string {
  const all: Slice[] = [];
  const mix = (a: number, b: number, c: number, d: number, t: number) =>
    0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3);
  for (let i = 0; i < slices.length - 1; i++) {
    const near = [i - 1, i, i + 1, i + 2].map((k) => slices[Math.min(slices.length - 1, Math.max(0, k))]!);
    for (let k = 0; k < 6; k++) {
      const by = (f: 'w' | 'l' | 'y' | 'z') => mix(near[0]![f], near[1]![f], near[2]![f], near[3]![f], k / 6);
      all.push({ w: by('w'), l: by('l'), y: by('y'), z: by('z'), box: near[1]!.box });
    }
  }
  all.push(slices.at(-1)!);
  const rings = all.map(ring);
  return rings.slice(1).map((r, i) => line(around([...rings[i]!, ...r]))).join('');
}

/** Puts a flat drawing (x right, y down) on the front of something, `z` being its height there. */
export const onFront = (x: number, y: number, z: number) => {
  const [e, f] = see(x, y, z);
  return `matrix(${ct} ${-st * sd} 0 ${cd} ${e} ${f})`;
};

/** Lays a flat drawing on the floor: x to its right, y towards the front. */
export const onFloor = `matrix(${ct} ${-st * sd} ${st} ${ct * sd} 0 0)`;
