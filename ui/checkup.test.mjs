// Checks how the health report is judged.
import { rmSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'vite';
const at = (p) => fileURLToPath(new URL(p, import.meta.url));
const out = at('./node_modules/.checkup');
await build({ configFile: false, root: at('.'), logLevel: 'error', build: { ssr: at('./src/lib/checkup.ts'), outDir: out, emptyOutDir: true, rollupOptions: { output: { entryFileNames: 'checkup.js' } } } });
const { checkup } = await import(pathToFileURL(`${out}/checkup.js`));
rmSync(out, { recursive: true, force: true });

let failed = 0;
const NOW = 1_800_000_000;
const check = (name, { drive = 'good', battery = 'good', on = true, last = NOW - 86_400, space = 'fine' }, want) => {
  const r = checkup({ drive: { state: drive }, battery: battery && { state: battery }, backup: { on, last } }, space, NOW);
  const got = `${r.all}: ${r.parts.map((p) => `${p.part} ${p.level}`).join(', ')}`;
  const ok = got === want;
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name} ${got}`);
};
check('all well', {}, 'good: drive good, backup good, battery good, space good');
check('desktop', { battery: null }, 'good: drive good, backup good, space good');
check('no backup', { on: false, last: null }, 'hint: drive good, backup hint, battery good, space good');
check('old backup', { last: NOW - 40 * 86_400 }, 'hint: drive good, backup hint, battery good, space good');
check('backup without a date', { last: null }, 'good: drive good, backup good, battery good, space good');
check('failing disk', { drive: 'failing', on: false }, 'bad: drive bad, backup hint, battery good, space good');
check('broken battery', { battery: 'failing' }, 'hint: drive good, backup good, battery hint, space good');
check('silent disk', { drive: 'unknown', on: null, space: null }, 'unknown: drive unknown, backup unknown, battery good');
check('full disk', { space: 'full' }, 'hint: drive good, backup good, battery good, space hint');
process.exit(failed ? 1 : 0);
