// Checks which paths the "What is this?" sheet recognizes, and that problem reports carry no file names.
import { rmSync, readFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'vite';
const at = (p) => fileURLToPath(new URL(p, import.meta.url));
const out = at('./node_modules/.about');
const load = async (name) => {
  await build({ configFile: false, root: at('.'), logLevel: 'error', build: { ssr: at(`./src/lib/${name}.ts`), outDir: out, emptyOutDir: false, rollupOptions: { output: { entryFileNames: `${name}.js` } } } });
  return import(pathToFileURL(`${out}/${name}.js`));
};
const { KNOWN, lookup, around } = await load('about');
const { errorCode } = await load('errorcode');
rmSync(out, { recursive: true, force: true });

let failed = 0;
const check = (name, ok, more = '') => { if (!ok) failed++; console.log(`${ok ? 'ok  ' : 'FAIL'} ${name} ${more}`); };
const texts = readFileSync(at('./src/lib/i18n.ts'), 'utf8').split('export const RULES')[1].split('export const ruleText')[0];
check('rules exist', KNOWN.every(([, k]) => !k.rule || texts.includes(`\n  ${k.rule}: {`)));
check('texts in both languages', KNOWN.every(([, k]) => k.rule || [k.what, k.after].every((p) => p.length === 2 && p.every(Boolean))));
const says = (path, word) => { const k = lookup(path); check(path, k && (k.rule === word || k.what?.[0].includes(word)), JSON.stringify(k)?.slice(0, 60)); };
says('/Users/ada/Library', 'settings and data');
says('/Users/ada/Library/Caches/com.spotify.client', 'app_cache');
says('/Users/ada/Library/Caches/JetBrains/IntelliJIdea2026.1', 'ide_history');
says('/Users/ada/Library/Caches/pypoetry/virtualenvs/app-py3.12', 'venv');
says('/Users/ada/Library/Caches/ms-playwright', 'test_browsers');
says('/Users/ada/Library/Caches/JetBrains', 'several programs');
says('/Users/ada/Library/Application Support/MobileSync/Backup/00008110-A', 'phone_backup');
says('/Users/ada/Library/Application Support/Slack', 'one app');
says('/Users/ada/Library/Containers/com.docker.docker/Data/vms/0/data/Docker.raw', 'docker');
says('/Users/ada/Library/Containers/com.docker.docker', 'docker');
says('/Users/ada/dev/blog/node_modules', 'node_modules');
says('/Users/ada/.cargo/git', 'pkg_cache');
says('/Users/ada/.gradle/wrapper/dists', 'pkg_cache');
says('/Users/ada/.pub-cache/hosted', 'pkg_cache');
says('/Users/ada/Library/Android/sdk/system-images/android-36', 'android_images');
says('C:\\Users\\ada\\AppData\\Local\\Android\\Sdk\\system-images', 'android_images');
says('/Users/ada/.rustup/toolchains/stable-aarch64-apple-darwin', 'rust_toolchains');
says('/Users/ada/miniconda3/pkgs', 'conda_pkgs');
says('C:\\Users\\ada\\AppData\\Local\\miniconda3\\envs\\ml', 'venv');
says('/Library', 'share');
says('C:\\Users\\ada\\AppData\\Local', 'settings and data');
says('C:\\pagefile.sys', 'memory');
says('C:\\Windows', 'Windows itself');
for (const p of ['/', '/Users/ada', '/Users/ada/dev/blog', '/Users/Shared/Library', '/Users/ada/notes.xyz', 'C:\\']) check(`unknown: ${p}`, !lookup(p));
check('names the folder around', around('/Users/ada/Library/Application Support/Slack/Storage/x')?.path === '/Users/ada/Library/Application Support/Slack');
check('nothing around', around('/Users/ada/dev/blog') === null);
const codes = [
  ['denied: /Users/ada/secret.txt: Permission denied (os error 13)', 'denied 13'], ['no_scan', 'no_scan'],
  ['/Users/ada/secret.txt failed', 'unknown'], ['Finder got an error (-1712)', 'unknown -1712'], [new TypeError('x is /Users/ada'), 'TypeError'],
];
for (const [e, want] of codes) check(`code: ${want}`, errorCode(e) === want, errorCode(e));
process.exit(failed ? 1 : 0);
