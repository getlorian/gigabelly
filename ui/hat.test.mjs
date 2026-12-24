// Checks that the hat never turns over and always ends up seated, however hard the head is shaken.
import { rmSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'vite';
const at = (p) => fileURLToPath(new URL(p, import.meta.url));
const out = at('./node_modules/.hat');
await build({ configFile: false, root: at('.'), logLevel: 'error', build: { ssr: at('./src/mascot/hat.ts'), outDir: out, emptyOutDir: true, rollupOptions: { output: { entryFileNames: 'hat.js' } } } });
const { limitHat, moveHat, seated } = await import(pathToFileURL(`${out}/hat.js`));
rmSync(out, { recursive: true, force: true });

const DEG = 180 / Math.PI;
/** The head as drawn, moved by (x, y) and turned by `turn` degrees around its middle. */
function head(x, y, turn) {
  const [c, s] = [Math.cos(turn / DEG), Math.sin(turn / DEG)];
  const p = (px, py) => ({ x: 415 + x + (px - 415) * c - (py - 443) * s, y: 443 + y + (px - 415) * s + (py - 443) * c });
  const m = p(400, 350);
  return { a: p(150, 598), b: p(680, 288), x: m.x, y: m.y, turn, scale: 1 };
}
const angle = (hat, h) => { const d = hat.a - h.turn; return d - 360 * Math.round(d / 360); };
// Fixed seed, so that a failure can be repeated.
let seed = 7;
const random = (a, b) => { seed = (seed * 16807) % 2147483647; return a + (seed / 2147483647) * (b - a); };
const dt = 1 / 120;
let failed = 0;
const check = (name, ok, more) => { if (!ok) failed++; console.log(`${ok ? 'ok  ' : 'FAIL'} ${name} ${more}`); };

for (const grip of [1, 6]) {
  let worst = 0, end = 0, unseated = 0;
  for (let run = 0; run < 200; run++) {
    const [ax, ay, at_, f] = [random(0, 420), random(0, 260), random(0, 30), random(6, 30)];
    let last = head(0, 0, 0);
    let hat = seated(last);
    for (let i = 1; i < 120 * 6; i++) {
      const t = i * dt;
      const k = t < 3 ? Math.min(1, t * 4) : Math.max(0, 1 - (t - 3) * 3);
      const h = head(ax * k * Math.sin(f * t), ay * k * Math.sin(f * 1.3 * t), at_ * k * Math.sin(f * 0.8 * t));
      // Bumps against the edges of the window, as in Belly.svelte.
      if (t < 3 && i % 70 === 0) hat = { ...hat, vx: hat.vx + random(-1100, 1100), vy: hat.vy - random(0, 1100), va: hat.va + random(-400, 400), on: false };
      moveHat(hat, last, h, dt, grip);
      limitHat(hat, last, h, dt);
      last = h;
      worst = Math.max(worst, Math.abs(angle(hat, h)));
    }
    end = Math.max(end, Math.abs(angle(hat, last)));
    if (!hat.on || Math.hypot(hat.x - last.x, hat.y - last.y) > 25) unseated++;
  }
  check(`grip ${grip}: never turns over`, worst < 75, `${worst.toFixed(0)} degrees at most`);
  check(`grip ${grip}: sits straight afterwards`, end < 6 && !unseated, `${end.toFixed(1)} degrees, ${unseated} of 200 not seated`);
}
// An upside-down hat, however it got there, recovers.
const h = head(0, 0, 0);
const over = { ...seated(h), a: 178, y: h.y + 20 };
for (let i = 0; i < 360; i++) { moveHat(over, h, h, dt); limitHat(over, h, h, dt); }
check('recovers from upside down', over.on && Math.abs(angle(over, h)) < 6, `${angle(over, h).toFixed(1)} degrees`);
process.exit(failed ? 1 : 0);
