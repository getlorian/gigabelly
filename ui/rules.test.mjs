// Checks that every cleanup rule of the engine is explained in both languages.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
const read = (p) => readFileSync(fileURLToPath(new URL(p, import.meta.url)), 'utf8');
const engine = read('../crates/core/src/rules.rs');
const texts = read('./src/lib/i18n.ts').split('export const RULES')[1].split('export const ruleText')[0];

const ids = new Set([
  ...[...engine.matchAll(/", "([a-z_]+)", (?:Dev|Junk), /g)].map((m) => m[1]),
  ...[...engine.matchAll(/=> \("([a-z_]+)", (?:Safe|Careful|Info)\)/g)].map((m) => m[1]),
  ...[...engine.matchAll(/add\("([a-z_]+)"/g)].map((m) => m[1]),
  ...[...engine.matchAll(/\("[^"]+", "([a-z_]+)"\)/g)].map((m) => m[1]),
]);
let failed = 0;
const check = (name, ok, more = '') => { if (!ok) failed++; console.log(`${ok ? 'ok  ' : 'FAIL'} ${name} ${more}`); };
check('rules were found', ids.size >= 23, ids.size);
const pair = String.raw`\['(?:[^'\\]|\\.)+', '(?:[^'\\]|\\.)+'\]`;
for (const id of ids) {
  const entry = texts.match(new RegExp(`\\n  ${id}: \\{\\n([\\s\\S]*?)\\n  \\},`))?.[1] ?? '';
  check(id, ['name', 'what', 'after'].every((k) => new RegExp(`${k}: ${pair}`).test(entry)));
}
process.exit(failed ? 1 : 0);
