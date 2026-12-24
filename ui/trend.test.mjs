// Checks that the forecast follows the usual growth and not single events.
import { rmSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'vite';
const at = (p) => fileURLToPath(new URL(p, import.meta.url));
const out = at('./node_modules/.trend');
await build({ configFile: false, root: at('.'), logLevel: 'error', build: { ssr: at('./src/lib/trend.ts'), outDir: out, emptyOutDir: true, rollupOptions: { output: { entryFileNames: 'trend.js' } } } });
const { daysLeft } = await import(pathToFileURL(`${out}/trend.js`));
rmSync(out, { recursive: true, force: true });

const G = 1e9;
/** One scan every `every` days with the given sizes in GB. */
const scans = (sizes, every = 7) => sizes.map((s, i) => ({ ts: 1.7e9 + i * every * 86400, size: s * G }));
let failed = 0;
const check = (name, ok, more = '') => { if (!ok) failed++; console.log(`${ok ? 'ok  ' : 'FAIL'} ${name} ${more}`); };
const near = (a, b) => Math.abs(a - b) < b * 0.05;
const steady = daysLeft(scans([100, 107, 114, 121, 128]), 100 * G);
check('steady growth', near(steady, 100), steady);
const cleaned = daysLeft(scans([100, 107, 114, 40, 47, 54]), 100 * G);
check('one cleanup changes nothing', near(cleaned, 100), cleaned);
const film = daysLeft(scans([100, 107, 114, 300, 307, 314]), 100 * G);
check('one big download changes nothing', near(film, 100), film);
check('no growth, no date', daysLeft(scans([100, 100, 100, 100, 100]), G) === Infinity);
check('shrinking, no date', daysLeft(scans([100, 90, 80, 70]), G) === Infinity);
check('too few scans', daysLeft(scans([100, 200, 300]), G) === Infinity && daysLeft([], G) === Infinity);
check('too short a time', daysLeft(scans([100, 101, 102, 103, 104], 1), G) === Infinity);
const old = [...scans([1, 2, 3, 4, 5], 1).map((p) => ({ ...p, ts: p.ts - 400 * 86400 })), ...scans([500, 507, 514, 521])];
check('old scans do not count', near(daysLeft(old, 100 * G), 100));
const disk = scans([10, 10, 10, 10]).map((p, i) => ({ ...p, used: (100 + i * 7) * G }));
check('the disk counts, not the folder', near(daysLeft(disk, 100 * G), 100));
process.exit(failed ? 1 : 0);
