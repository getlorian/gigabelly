// Throws the mascot in all directions and fails if it leaves the window or does not return home.
import { rmSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'vite';
const at = (p) => fileURLToPath(new URL(p, import.meta.url));
const out = at('./node_modules/.fling');
await build({ configFile: false, root: at('.'), logLevel: 'error', build: { ssr: at('./src/lib/fling.ts'), outDir: out, emptyOutDir: true, rollupOptions: { output: { entryFileNames: 'fling.js' } } } });
const { Fling } = await import(pathToFileURL(`${out}/fling.js`));
rmSync(out, { recursive: true, force: true });

const room = { w: 1180, h: 780 };
const homes = { corner: { x: 76, y: 640, w: 92 }, page: { x: 620, y: 44, w: 176 } };
let failed = 0;
const check = (name, ok, more = '') => { if (!ok) failed++; console.log(`${ok ? 'ok  ' : 'FAIL'} ${name} ${more}`); };
for (const [where, home] of Object.entries(homes)) {
  for (const wait of [0, 0.5]) {
    const f = new Fling();
    f.enter(home, wait);
    let t = 0, first = 0, low = 0;
    for (; t < 9 && f.phase === 'flying'; t += 1 / 240) {
      f.step(1 / 240, home, room);
      if (!first && f.jolt.n) first = t;
      low = Math.max(low, f.spot.y - Fling.middle(home).y);
    }
    const off = Math.hypot(f.spot.x - Fling.middle(home).x, f.spot.y - Fling.middle(home).y);
    check(`${where}: falls in after ${wait} s`, f.phase === 'rest' && t < 4 && off < 1.5 && low < 10, `lands at ${first.toFixed(2)} s, stands at ${t.toFixed(2)} s, ${off.toFixed(1)} px off, ${low.toFixed(1)} px too low`);
  }
  const hand = { x: home.x + home.w / 2, y: home.y + home.w / 2 };
  const tug = new Fling();
  tug.grab(hand, home);
  tug.move({ x: hand.x + home.w * 0.2, y: hand.y - home.w * 0.2 });
  tug.step(1 / 240, home, room);
  check(`${where}: a small pull only stretches the mascot`, tug.phase === 'stuck' && tug.pull.x > 0.15 && Math.abs(tug.at.x - home.x - home.w * 0.505) < 1e-9);
  tug.drop();
  check(`${where}: and lets him snap back`, tug.phase === 'rest' && !tug.pull.x);
  for (const [name, x, y] of [['right', 3000, 0], ['left', -3000, -200], ['up', 100, -3000], ['down', 0, 3000], ['dropped', 0, -1000]]) {
    const f = new Fling();
    f.grab(hand, home);
    f.step(1 / 240, home, room);
    for (let i = 1; i <= 30; i++) { f.move({ x: hand.x + (x * i) / 240, y: hand.y + (y * i) / 240 }); for (let k = 0; k < 2; k++) f.step(1 / 240, home, room); }
    f.drop();
    let t = 0, inside = true;
    const seen = new Set();
    for (; t < 20 && f.phase !== 'rest'; t += 1 / 240) {
      f.step(1 / 240, home, room);
      seen.add(f.phase);
      if (!Number.isFinite(f.at.x + f.at.y + f.tilt) || Math.abs(f.tilt) > 1.7) inside = false;
      if (t > 0.5 && f.phase !== 'home' && (f.spot.x < 0 || f.spot.x > room.w || f.spot.y > room.h || Math.abs(f.stretch) > 0.5)) inside = false;
    }
    const lifted = seen.has('flying');
    check(`${where}: ${name}`, inside && t < 14 && lifted, `home after ${t.toFixed(1)} s, ${f.jolt.n} bumps`);
  }
}
process.exit(failed ? 1 : 0);
