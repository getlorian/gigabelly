// Signs the packages that the app installs as an update, and writes latest.json, which
// tells the app where they are. Run after release-mac.sh, with the packages of the same
// version from the GitHub workflow copied into target/release-mac/<version>.
// TAURI_SIGNING_PRIVATE_KEY_PATH: key made with `npx tauri signer generate`.
// TAURI_SIGNING_PRIVATE_KEY_PASSWORD: its password.
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const root = join(import.meta.dirname, '..');
const stop = (why) => {
  console.error(why);
  process.exit(1);
};
const version = /^version = "(.+)"/m.exec(readFileSync(join(root, 'Cargo.toml'), 'utf8'))[1];
const { pubkey } = JSON.parse(readFileSync(join(root, 'src-tauri/tauri.conf.json'), 'utf8')).plugins.updater;
const publicKey = process.env.UPDATE_PUBLIC_KEY ?? pubkey;
const dir = process.argv[2] ?? join(root, 'target/release-mac', version);
const mac = `GigaBelly_${version}_universal.app.tar.gz`;
const windows = `GigaBelly_${version}_x64-setup.exe`;

if (!publicKey) stop('plugins.updater.pubkey in tauri.conf.json is empty');
if (!process.env.TAURI_SIGNING_PRIVATE_KEY_PATH) stop('TAURI_SIGNING_PRIVATE_KEY_PATH is not set');
// Every copy of the app is told about a new release, so all packages have to be in it.
for (const name of [mac, windows]) if (!existsSync(join(dir, name))) stop(`${name} is missing in ${dir}`);
for (const name of [`belly_${version}_windows.zip`, `belly_${version}_linux_x86_64.tar.gz`, `belly_${version}_linux_aarch64.tar.gz`])
  if (!existsSync(join(dir, name))) stop(`${name} is missing in ${dir}`);

/** The id that a public key and the signatures made with it have in common. */
const keyId = (text) => Buffer.from(Buffer.from(text, 'base64').toString().split('\n')[1], 'base64').subarray(2, 10).toString('hex');
function sign(name) {
  const { status } = spawnSync('npx', ['tauri', 'signer', 'sign', '--app-version', version, join(dir, name)], { cwd: root, stdio: ['inherit', 'ignore', 'inherit'] });
  if (status !== 0) stop(`${name} was not signed`);
  const signature = readFileSync(join(dir, `${name}.sig`), 'utf8').trim();
  // The app rejects packages signed with another key, and could then never be updated again.
  if (keyId(signature) !== keyId(publicKey)) stop('The private key does not belong to the public key in tauri.conf.json');
  return { signature, url: `https://github.com/getlorian/gigabelly/releases/download/v${version}/${name}` };
}

const universal = sign(mac);
const platforms = { 'darwin-aarch64': universal, 'darwin-x86_64': universal, 'windows-x86_64': sign(windows) };
writeFileSync(join(dir, 'latest.json'), JSON.stringify({ version, platforms }, null, 2) + '\n');

const packages = readdirSync(dir).filter((name) => /\.(dmg|zip|exe|gz)$/.test(name)).sort();
const sums = packages.map((name) => `${createHash('sha256').update(readFileSync(join(dir, name))).digest('hex')}  ${name}\n`).join('');
writeFileSync(join(dir, 'SHA256SUMS'), sums);
console.log(`${sums}latest.json`);
