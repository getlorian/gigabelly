export interface Circle { x: number; y: number; r: number }

/**
 * Pack circles (areas proportional to `sizes`, largest first) into w × h.
 * Each one goes to the free spot closest to the middle that touches two others.
 * Meant for a dozen or so circles, so the simple search is fast enough.
 */
export function pack(sizes: number[], w: number, h: number): Circle[] {
  if (!sizes.length || w <= 0 || h <= 0) return [];
  const radii = sizes.map((s) => Math.sqrt(s));
  const gap = radii[0]! * 0.05;
  const placed: Circle[] = [];
  // Spread sideways in a wide area, so the group takes the shape of its space.
  const stretch = Math.min(2, Math.max(0.5, w / h));
  const free = (x: number, y: number, r: number) => placed.every((c) => Math.hypot(c.x - x, c.y - y) >= c.r + r + gap * 0.999);
  for (const r of radii) {
    if (!placed.length) {
      placed.push({ x: 0, y: 0, r });
      continue;
    }
    if (placed.length === 1) {
      const d = placed[0]!.r + r + gap;
      placed.push(stretch >= 1 ? { x: d * 0.94, y: -d * Math.sqrt(1 - 0.94 ** 2), r } : { x: d * 0.34, y: d * Math.sqrt(1 - 0.34 ** 2), r });
      continue;
    }
    let best: Circle | null = null;
    let score = Infinity;
    for (let i = 0; i < placed.length; i++) {
      for (let j = i + 1; j < placed.length; j++) {
        const [a, b] = [placed[i]!, placed[j]!];
        const [ra, rb] = [a.r + r + gap, b.r + r + gap];
        const d = Math.hypot(b.x - a.x, b.y - a.y);
        if (d > ra + rb || d === 0) continue;
        const along = (ra * ra - rb * rb + d * d) / (2 * d);
        const off = Math.sqrt(Math.max(0, ra * ra - along * along));
        const [ux, uy] = [(b.x - a.x) / d, (b.y - a.y) / d];
        for (const side of [1, -1]) {
          const x = a.x + ux * along - uy * off * side;
          const y = a.y + uy * along + ux * off * side;
          const s = Math.hypot(x / stretch, y) + r * 0.5;
          if (s < score && free(x, y, r)) [best, score] = [{ x, y, r }, s];
        }
      }
    }
    if (best) placed.push(best);
  }
  const x0 = Math.min(...placed.map((c) => c.x - c.r));
  const x1 = Math.max(...placed.map((c) => c.x + c.r));
  const y0 = Math.min(...placed.map((c) => c.y - c.r));
  const y1 = Math.max(...placed.map((c) => c.y + c.r));
  const k = Math.min(w / (x1 - x0), h / (y1 - y0), Math.min(w, h) / (2.2 * radii[0]!));
  return placed.map((c) => ({ x: w / 2 + (c.x - (x0 + x1) / 2) * k, y: h / 2 + (c.y - (y0 + y1) / 2) * k, r: c.r * k }));
}
