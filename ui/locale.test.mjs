// Checks that numbers and dates follow the region of the user.
import { rmSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'vite';
const at = (p) => fileURLToPath(new URL(p, import.meta.url));
const out = at('./node_modules/.locale');
await build({ configFile: false, root: at('.'), logLevel: 'error', build: { ssr: at('./src/lib/locale.ts'), outDir: out, emptyOutDir: true, rollupOptions: { output: { entryFileNames: 'locale.js' } } } });
const { datesFor, numbersFor } = await import(pathToFileURL(`${out}/locale.js`));
rmSync(out, { recursive: true, force: true });

let failed = 0;
const check = (name, got, want) => { const ok = got === want; if (!ok) failed++; console.log(`${ok ? 'ok  ' : 'FAIL'} ${name} ${got}`); };
const number = (l) => (1234567.5).toLocaleString(numbersFor(l));
const date = (l) => new Date(2026, 11, 24).toLocaleDateString(datesFor(l), { year: 'numeric', month: 'short', day: 'numeric' });
check('US number', number('en-US'), '1,234,567.5');
check('German number', number('de-DE'), '1.234.567,5');
check('Arabic number uses 0 to 9', /^[\d.,٬٫]+$/.test(number('ar-EG')), true);
check('US date', date('en-US'), 'Dec 24, 2026');
check('language without a region', date('en'), 'Dec 24, 2026');
for (const l of ['en-GB', 'de-DE', 'de', 'fr-FR', 'tr-TR']) check(`${l} date`, date(l), '24 Dec 2026');
process.exit(failed ? 1 : 0);
