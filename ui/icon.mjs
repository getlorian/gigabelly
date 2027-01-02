// Generates the app icons from the mascot component, so that the two stay identical.
// Also writes the brand color to the CSS of the HTML report, which cannot read brand.ts.
import { execFileSync } from 'node:child_process';
import { copyFileSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { build } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

const at = (p) => fileURLToPath(new URL(p, import.meta.url));
const out = at('./node_modules/.icon');
const icons = at('../src-tauri/icons');
const load = async (file, name) => {
  await build({ configFile: false, root: at('.'), logLevel: 'error', plugins: [svelte({ configFile: false })], build: { ssr: at(file), outDir: out, emptyOutDir: false, rollupOptions: { output: { entryFileNames: `${name}.js` } } } });
  return import(pathToFileURL(`${out}/${name}.js`));
};
rmSync(out, { recursive: true, force: true });
const { default: Belly } = await load('./src/mascot/Belly.svelte', 'belly');
const { textOnLight } = await load('./src/brand.ts', 'brand');
const { render } = await import('svelte/server');

/** `edge` is the margin around the tile and `width` is Belly's width on it, both on a 1024 canvas. */
function draw(file, { edge, width, tiny }) {
  const height = (width * 1180) / 1260;
  const belly = render(Belly, { props: { fullness: 0.8, mood: 'snacking', tiny } }).body.replace(/<!--.*?-->/gs, '').trim()
    // Crops to the mascot, without the margin it reserves for flying hats.
    .replace(/ viewBox="[^"]*"/, ' viewBox="0 -10 1260 1180"').replace(/ style="[^"]*"/, '')
    .replace(/^<svg /, `<svg x="${(1024 - width) / 2}" y="${505 - height / 2}" width="${width}" height="${height}" `);
  if (!belly.startsWith('<svg x=')) throw new Error('the mascot is not an SVG any more');
  const tile = 1024 - 2 * edge;
  writeFileSync(file, `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">
<defs><linearGradient id="bg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fffdf8"/><stop offset="1" stop-color="#ebe3d3"/></linearGradient></defs>
<rect x="${edge}" y="${edge}" width="${tile}" height="${tile}" rx="${Math.round(tile * 0.226)}" fill="url(#bg)"/>
${belly}
</svg>
`);
}
/** Belly alone, as large as fits. The hat is lighter than usual, to stand out on a dark taskbar. */
function drawTray(file) {
  const belly = render(Belly, { props: { fullness: 0.8, mood: 'snacking', tiny: true } }).body.replace(/<!--.*?-->/gs, '').trim()
    .replace(/^<svg [^>]*>/, '<svg xmlns="http://www.w3.org/2000/svg" viewBox="53 45 1160 1160">')
    .replace(/<ellipse data-ground[^>]*>(<\/ellipse>)?/, '')
    .replace(/<linearGradient id="[^"]*-(dome|cuff)".*?<\/linearGradient>/gs, (hat) => hat.replace(/(?<=stop-color="#)\w{6}/g, (shade) => shade.replace(/../g, (c) => (parseInt(c, 16) + 52).toString(16))));
  writeFileSync(file, `${belly}\n`);
}
/** Belly alone for the widget, which cannot run the component. Every size of the body has the same scale. */
function drawWidget(file, fullness) {
  const belly = render(Belly, { props: { fullness, mood: 'snacking' } }).body.replace(/<!--.*?-->/gs, '').trim()
    .replace(/^<svg [^>]*>/, '<svg xmlns="http://www.w3.org/2000/svg" viewBox="-130 -310 1520 1520">')
    .replace(/<ellipse data-ground[^>]*>(<\/ellipse>)?/, '');
  writeFileSync(file, `${belly}\n`);
}
const tauriIcon = (source, ...rest) => execFileSync('npx', ['tauri', 'icon', source, ...rest], { cwd: at('..'), stdio: 'ignore', shell: process.platform === 'win32' });

draw(`${icons}/source.svg`, { edge: 100, width: 720, tiny: false });
draw(`${icons}/source-small.svg`, { edge: 56, width: 930, tiny: true });
// All sizes for macOS and Windows. The phone icons it also generates are removed.
tauriIcon('src-tauri/icons/source.svg');
tauriIcon('src-tauri/icons/source-small.svg', '-o', 'ui/node_modules/.icon/small');
drawTray(`${out}/tray.svg`);
tauriIcon('ui/node_modules/.icon/tray.svg', '-o', 'ui/node_modules/.icon/tray', '-p', '32');
copyFileSync(`${out}/tray/32x32.png`, `${icons}/tray-windows.png`);
for (const percent of [15, 40, 70, 90, 100]) {
  drawWidget(`${out}/widget.svg`, percent / 100);
  tauriIcon('ui/node_modules/.icon/widget.svg', '-o', 'ui/node_modules/.icon/widget', '-p', '384');
  copyFileSync(`${out}/widget/384x384.png`, at(`../src-tauri/widget/belly-${percent}.png`));
}
for (const phone of ['android', 'ios']) rmSync(`${icons}/${phone}`, { recursive: true, force: true });

// Sizes up to 64 px use the simpler, larger drawing.
const small = `${out}/small`;
for (const file of readdirSync(small).filter((f) => f.endsWith('.png'))) {
  if (readFileSync(`${small}/${file}`).readUInt32BE(16) <= 64) copyFileSync(`${small}/${file}`, `${icons}/${file}`);
}

/** An .icns is a list of [type, length, picture]. */
function chunks(file) {
  const data = readFileSync(file);
  const list = [];
  for (let i = 8; i < data.length; i += data.readUInt32BE(i + 4)) list.push([data.toString('latin1', i, i + 4), data.subarray(i, i + data.readUInt32BE(i + 4))]);
  return list;
}
const SMALL = ['is32', 's8mk', 'il32', 'l8mk', 'ic11', 'ic12'];
const tiny = new Map(chunks(`${small}/icon.icns`));
const icns = Buffer.concat([Buffer.alloc(8), ...chunks(`${icons}/icon.icns`).map(([type, data]) => (SMALL.includes(type) ? tiny.get(type) : data))]);
icns.write('icns', 0, 'latin1');
icns.writeUInt32BE(icns.length, 4);
writeFileSync(`${icons}/icon.icns`, icns);

/** An .ico is a table of 16-byte entries, then the pictures. Width 0 means 256. */
function entries(file) {
  const data = readFileSync(file);
  return Array.from({ length: data.readUInt16LE(4) }, (_, i) => {
    const head = Buffer.from(data.subarray(6 + 16 * i, 22 + 16 * i));
    return { head, picture: data.subarray(head.readUInt32LE(12), head.readUInt32LE(12) + head.readUInt32LE(8)) };
  });
}
const little = new Map(entries(`${small}/icon.ico`).map((e) => [e.head[0], e]));
const ico = entries(`${icons}/icon.ico`).map((e) => (e.head[0] > 0 && e.head[0] <= 64 ? little.get(e.head[0]) : e));
let offset = 6 + 16 * ico.length;
for (const { head, picture } of ico) {
  head.writeUInt32LE(offset, 12);
  offset += picture.length;
}
writeFileSync(`${icons}/icon.ico`, Buffer.concat([Buffer.from([0, 0, 1, 0, ico.length, 0]), ...ico.map((e) => e.head), ...ico.map((e) => e.picture)]));

writeFileSync(at('../crates/core/src/brand.css'), `:root{--brand:${textOnLight()}}\n`);
rmSync(out, { recursive: true, force: true });
