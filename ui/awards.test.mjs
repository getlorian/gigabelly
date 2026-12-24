// Checks the list of achievements and the days and weeks they count.
import { rmSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'vite';
const at = (p) => fileURLToPath(new URL(p, import.meta.url));
const out = at('./node_modules/.awards');
rmSync(out, { recursive: true, force: true });
const load = async (name) => {
  await build({ configFile: false, root: at('.'), logLevel: 'error', build: { ssr: at(`./src/lib/${name}.ts`), outDir: out, emptyOutDir: false, rollupOptions: { output: { entryFileNames: `${name}.js` } } } });
  return import(pathToFileURL(`${out}/${name}.js`));
};
const { LIST } = await load('achievements');
const { dayOf, weekOf } = await load('clock');
rmSync(out, { recursive: true, force: true });

let failed = 0;
const check = (name, ok, more = '') => { if (!ok) failed++; console.log(`${ok ? 'ok  ' : 'FAIL'} ${name} ${more}`); };
// The same rule as `is_key` in store.rs. Other ids would never be saved.
const bad = LIST.filter(([id]) => !/^[a-z0-9_]{1,32}$/.test(id));
check('ids can be stored', !bad.length, bad.map(([id]) => id));
check('texts in both languages', LIST.every(([, a]) => a.name.every(Boolean) && a.how.every(Boolean)));
for (const l of [0, 1]) check('no name twice', new Set(LIST.map(([, a]) => a.name[l])).size === LIST.length);
const goals = LIST.filter(([, a]) => a.goal).map(([, a]) => a.goal.join());
check('no goal twice', new Set(goals).size === goals.length);

const day = (m, d, h = 12) => new Date(2026, m - 1, d, h);
check('a week starts on Monday', weekOf(day(12, 20, 23)) + 1 === weekOf(day(12, 21, 0)) && weekOf(day(12, 21)) === weekOf(day(12, 27)));
check('a day lasts from midnight to midnight', dayOf(day(12, 24, 0)) === dayOf(day(12, 24, 23)) && dayOf(day(12, 24, 23)) + 1 === dayOf(day(12, 25, 0)));
check('a year has 365 days', dayOf(new Date(2027, 0, 1)) - dayOf(new Date(2026, 0, 1)) === 365);
process.exit(failed ? 1 : 0);
