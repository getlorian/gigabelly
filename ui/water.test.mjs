// Bullies the water in the toilet and fails if it ever turns spiky or does not calm down.
import { rmSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'vite';
const at = (p) => fileURLToPath(new URL(p, import.meta.url));
const out = at('./node_modules/.water');
await build({ configFile: false, root: at('.'), logLevel: 'error', build: { ssr: at('./src/lib/water.ts'), outDir: out, emptyOutDir: true, rollupOptions: { output: { entryFileNames: 'water.js' } } } });
const { Water } = await import(pathToFileURL(`${out}/water.js`));
rmSync(out, { recursive: true, force: true });

/** Greatest height and slope of the waves. */
function look(w) {
  let top = 0, steep = 0;
  for (let a = -0.9; a < 0.91; a += 0.05) for (let b = -0.9; b < 0.91; b += 0.05) {
    if (a * a + b * b > 0.85) continue;
    const h = w.height(a, b);
    // NaN must not slip through a comparison.
    if (!Number.isFinite(h)) return [Infinity, Infinity];
    top = Math.max(top, Math.abs(h));
    steep = Math.max(steep, Math.abs(w.height(a + 0.05, b) - h) / (0.05 * 50));
  }
  return [top, steep];
}
const blocks = (w) => [[-20, 5], [20, -20], [12, 24]].map(([x, y]) => ({ x, y, z: w.size.z, vx: 0, vy: 0, vz: 0, turn: 0, spin: 0, size: 1, big: 1, fill: '', sunk: false }));
let failed = 0;
for (const [name, seconds, act] of [
  ['left alone for ten minutes', 600, () => {}],
  ['one click', 8, (w, f) => f === 0 && w.splash(0.2, 0.2, 190, 6)],
  ['ten clicks a second', 10, (w, f) => f % 6 === 0 && w.splash(Math.sin(f) * 0.7, Math.cos(f * 1.7) * 0.6, 190, 6)],
  ['sixty clicks a second on one spot', 20, (w) => w.splash(0.1, 0.2, 190, 6)],
  ['clicking and stirring', 10, (w, f) => { w.press(0.6 * Math.sin(f / 7), 0.5 * Math.cos(f / 9), 70, 0.12); if (f % 4 === 0) w.splash(0.8, 0.3, 190, 6); }],
  ['clicking while it flushes', 9, (w, f) => { if (f === 0) w.flush = 0; if (f === 200) w.open = true; if (f % 5 === 0) w.splash(0.3, 0.3, 190, 6); }],
]) {
  const w = new Water(0.4);
  w.floaters = blocks(w);
  let steepest = 0;
  for (let f = 0; f < seconds * 60; f++) {
    act(w, f);
    w.run(1 / 60, 0.4);
    // The whirlpool itself is steep on purpose.
    if (f % 5 === 0 && w.swirl < 0.01) steepest = Math.max(steepest, look(w)[1]);
  }
  for (let f = 0; f < 360; f++) w.run(1 / 60, 0.4);
  const [height, slope] = look(w);
  const good = steepest < 2.5 && height < 3 && slope < 0.2;
  if (!good) failed++;
  console.log(good ? 'ok    ' : 'FAILED', name.padEnd(36), `steepest ${steepest.toFixed(2)}, six seconds later: height ${height.toFixed(2)}, slope ${slope.toFixed(2)}`);
}
process.exit(failed ? 1 : 0);
