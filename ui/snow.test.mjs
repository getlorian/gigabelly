// Digs, rolls and throws snow. Fails if snow appears from nowhere, never comes to rest or the ball gets lost.
import { rmSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'vite';
const at = (p) => fileURLToPath(new URL(p, import.meta.url));
const out = at('./node_modules/.snow');
await build({ configFile: false, root: at('.'), logLevel: 'error', build: { ssr: at('./src/lib/snow.ts'), outDir: out, emptyOutDir: true, rollupOptions: { output: { entryFileNames: 'snow.js' } } } });
const { Ball, BIGGEST, Drift, STEP } = await import(pathToFileURL(`${out}/snow.js`));
rmSync(out, { recursive: true, force: true });
let failed = 0;
const check = (name, ok, more = '') => { if (!ok) failed++; console.log(`${ok ? 'ok  ' : 'FAIL'} ${name} ${more}`); };
const sum = (d) => d.h.reduce((a, b) => a + b, 0) * STEP;
const top = (d) => Math.max(...d.h);
const fine = (d) => d.h.every((v) => Number.isFinite(v) && v >= -0.01);
const wait = (d, s) => { for (let i = 0; i < s * 120; i++) d.step(1 / 120); };
const lying = () => { const d = new Drift(); d.resize(600); d.settle(); return d; };

const fresh = new Drift(); fresh.resize(600);
wait(fresh, 5); const early = top(fresh); wait(fresh, 25);
check('grows slowly and then stops', early > 1 && early < 8 && top(fresh) > 12 && top(fresh) < 22 && fine(fresh), `${early.toFixed(1)} then ${top(fresh).toFixed(1)} px`);
const d = lying(); const before = d.at(300);
d.carve(300, 1, 13, 0.7); wait(d, 1);
check('a hollow stays for a while', d.at(300) < before * 0.6 && fine(d), `${before.toFixed(1)} to ${d.at(300).toFixed(1)}`);
wait(d, 120); check('and fills up again', d.at(300) > before * 0.8);
const r = lying(); const all = sum(r); const ball = new Ball(100, 90);
for (let x = 100; x < 500; x += 6) ball.mass += r.carve(x, 1.5, Math.max(9, ball.r), 0);
check('rolling only moves snow', Math.abs(sum(r) + ball.mass - all) < 1 && ball.r > 14 && ball.r <= BIGGEST, `ball of ${ball.r.toFixed(1)} px`);
const edge = { x: 0, y: 400, w: 600 }, room = { w: 600, h: 800 };
const fly = (b) => { for (let i = 0; i < 1200; i++) { const e = b.step(1 / 120, r, edge, room); if (e || b.state === 'lying') return e ?? 'lying'; } return 'lost'; };
const thrown = Object.assign(new Ball(250, 150), { mass: ball.mass, vx: 60, state: 'flying' });
check('falls apart on the snow', fly(thrown) === 'snow');
const flat = r.at(thrown.x); r.mound(thrown.x, thrown.mass); wait(r, 1);
check('and leaves a mound', r.at(thrown.x) > flat + 10 && top(r) < 90 && fine(r), `${flat.toFixed(1)} to ${r.at(thrown.x).toFixed(1)}`);
const h = lying(); const pulled = new Ball(100, 396); pulled.mass = 40; let sunk = 0, off = 0;
for (let i = 0; i < 6 * 120; i++) {
  const x = 300 - 200 * Math.cos(i / 60), was = pulled.x;
  pulled.follow(x, 412 + 10 * Math.sin(i / 9), 1 / 120, h, edge);
  pulled.mass = Math.min(5000, pulled.mass + h.carve(pulled.x, 1.5, Math.max(9, pulled.size * 0.8), 0));
  if (i > 60) { sunk = Math.max(sunk, pulled.y + pulled.size - edge.y); if (!pulled.low) off++; }
}
check('held low it rolls to and fro on top of the box', sunk < 2 && off < 10 && pulled.size > 20, `${sunk.toFixed(1)} px into it, off the snow ${off} times, ball ${pulled.size.toFixed(1)} px`);
for (let i = 0; i < 60; i++) pulled.follow(300, 200, 1 / 120, h, edge);
check('pulled up it comes along', Math.abs(pulled.y - 200) < 6);
const put = Object.assign(new Ball(520, 0), { mass: 900, state: 'flying' }); put.y = edge.y - r.at(520) - put.r * 0.72 - 3;
check('put down gently it stays a ball', fly(put) === 'lying');
check('past the edge it drops to the floor', fly(Object.assign(new Ball(300, 430), { mass: 900, state: 'flying' })) === 'floor');
const c = new Drift(); c.resize(600, 22); c.settle();
check('follows round corners', c.base(0) === 22 && c.base(300) === 0 && c.at(2) === 0 && c.top(4) < 0 && c.top(100) > 8, `${c.top(4).toFixed(1)} at the corner`);
const e2 = { x: 0, y: 400, w: 600 };
const roll = Object.assign(new Ball(100, 380), { state: 'rolled' });
for (let x = 100; x < 760; x += 4) { const got = c.carve(x, 2.5, 13, roll.mass < 2400 ? 0 : 0.55); if (roll.mass < 2400) roll.mass += got; roll.age = 0; roll.roll(x, 1 / 60, c, e2); }
check('rolled past the end it stays on the box', roll.x < 590 && roll.y < 400, `at ${roll.x.toFixed(0)}`);
roll.state = 'lying'; const had = sum(c) + roll.mass;
for (let i = 0; i < 8 * 120; i++) roll.step(1 / 120, c, e2, room);
check('keeps its shape for a while', roll.r > 12, `${roll.r.toFixed(1)} px`);
let kept = 0;
for (let i = 0; i < 14 * 120 && roll.mass > 1; i++) { roll.step(1 / 120, c, e2, room); kept = i / 120; }
check('then spreads where it lies', roll.mass <= 1 && c.at(roll.x) > 12 && top(c) < 45 && Math.abs(sum(c) - had) < had * 0.05 && fine(c), `after ${(8 + kept).toFixed(0)} s, ${c.at(roll.x).toFixed(1)} px high`);
const thin = new Drift(0.34); thin.resize(600, 16); wait(thin, 30);
check('only a thin layer where it should be thin', top(thin) > 4 && top(thin) < 7.5 && fine(thin), `${top(thin).toFixed(1)} px`);
thin.h.fill(0); thin.pass(12); const half = top(thin); thin.pass(600);
check('goes on while nobody watches', half > 2 && half < 4 && top(thin) < 7.5, `${half.toFixed(1)} then ${top(thin).toFixed(1)} px`);
const o = lying(); o.resize(480); check('survives a narrower window', o.h.length === 121 && fine(o));
process.exit(failed ? 1 : 0);
