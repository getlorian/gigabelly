// Checks which periods the summary card offers.
import { rmSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'vite';
const at = (p) => fileURLToPath(new URL(p, import.meta.url));
const out = at('./node_modules/.summary');
await build({ configFile: false, root: at('.'), logLevel: 'error', build: { ssr: at('./src/lib/summary.ts'), outDir: out, emptyOutDir: true, rollupOptions: { output: { entryFileNames: 'summary.js' } } } });
const { periods } = await import(pathToFileURL(`${out}/summary.js`));
rmSync(out, { recursive: true, force: true });

let failed = 0;
const day = (s) => Date.parse(`${s}T12:00:00Z`) / 1000;
const check = (name, first, now, cleaned, cleaned_in, want) => {
  const tally = first ? { first_day: Math.floor(day(first) / 86_400) } : {};
  const got = periods({ cleaned, cleaned_in, tally }, day(now)).map((p) => `${p.year ?? 'all'} ${p.bytes}`).join(', ');
  const ok = got === want;
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}: ${got}`);
};
check('nothing yet', '2026-12-25', '2027-01-02', 0, {}, '');
check('first year', '2027-02-01', '2027-06-01', 50, {}, '2027 50');
check('from an earlier version', '2026-12-25', '2027-01-02', 50, {}, 'all 50');
check('both', '2026-12-25', '2027-06-01', 80, { 2027: 30 }, '2027 30, all 80');
check('new year', '2027-02-01', '2028-01-05', 80, { 2027: 80 }, '2027 80');
check('later', '2026-12-25', '2028-01-05', 100, { 2027: 30, 2028: 20 }, '2028 20, 2027 30, all 100');
check('start unknown', null, '2027-06-01', 40, {}, 'all 40');
process.exit(failed ? 1 : 0);
