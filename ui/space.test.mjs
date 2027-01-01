// Checks the verdict on the free space and the everyday comparisons.
import { rmSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'vite';
const at = (p) => fileURLToPath(new URL(p, import.meta.url));
const out = at('./node_modules/.space');
await build({ configFile: false, root: at('.'), logLevel: 'error', build: { ssr: at('./src/lib/space.ts'), outDir: out, emptyOutDir: true, rollupOptions: { output: { entryFileNames: 'space.js' } } } });
const { verdict, worth } = await import(pathToFileURL(`${out}/space.js`));
rmSync(out, { recursive: true, force: true });

let failed = 0;
const check = (name, got, want) => { const ok = got === want; if (!ok) failed++; console.log(`${ok ? 'ok  ' : 'FAIL'} ${name} ${got}`); };
const G = 1e9;
for (const [free, total, want] of [
  [5, 1000, 'full'], [8, 16, 'full'], [45, 1000, 'full'], [0, 0, 'full'],
  [90, 1000, 'low'], [35, 256, 'low'], [320, 4000, 'low'],
  [189, 994, 'fine'], [560, 4000, 'fine'], [60, 128, 'fine'], [600, 1000, 'plenty'],
]) check(`${free} of ${total} GB`, verdict(free * G, total * G), want);
const say = (b) => worth(b).map((w) => `${w.n} ${w.unit}`).join(', ');
check('120 GB', say(120 * G), '40000 photos, 30 hours');
check('1 GB', say(G), '300 photos, 100 songs');
check('50 MB', say(5e7), '');
process.exit(failed ? 1 : 0);
