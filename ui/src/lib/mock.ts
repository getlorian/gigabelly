/** Mock data for `npm run ui`. Never part of a production build. */
import type { Apps, Army, Keep, Part, Query, What, Boot, Disk, Glimpse, Item, Job, Room, Kind, Looks, Overview, Settings, Suggestion, Basket } from './api';

const q = new URLSearchParams(location.hash.slice(1));
const G = 1e9;
const settings: Settings = {
  lang: (q.get('lang') as Settings['lang']) ?? 'auto', theme: (q.get('theme') as Settings['theme']) ?? 'system',
  jokes: q.get('jokes') !== '0', appetite: 'normal', mascot: 'belly', watch: q.has('watch'), every: 'week', alert: 90, updates: true,
};
const total = 994 * G;
const used = total * (Number(q.get('full') ?? 81) / 100);
const disk = { name: 'Macintosh HD', mount: '/', fs: 'apfs', total, used, free: total - used, removable: false };
const disks = q.has('places') ? [disk, { name: 'Backup', mount: '/Volumes/Backup', fs: 'apfs', total: 2000 * G, used: 1310 * G, free: 690 * G, removable: true }] : [disk];
const now = Date.now() / 1000;
const day = 86400;
let id = 1;
const mk = (name: string, place: string, gb: number, kind: Kind, days = 40, locked: Item['locked'] = null): Item => ({
  id: id++, name, place, size: gb * G, files: kind === 'folder' ? Math.round(gb * 4100) : 1, mtime: now - days * day, kind, dir: kind === 'folder', locked,
});
const H = '/Users/ada';
const files = [
  mk('Interview_final_FINAL.mov', `${H}/Movies/Wedding`, 48.2, 'media', 900), mk('Docker.raw', `${H}/Library/Containers/com.docker.docker/Data/vms/0/data`, 41.6, 'other', 1),
  mk('llama-70b-q4.gguf', `${H}/.lmstudio/models`, 39.9, 'code', 120), mk('Windows11.vmdk', `${H}/Virtual Machines`, 34.1, 'archive', 420),
  mk('backup-2014.zip', `${H}/Documents/Old Mac`, 22.7, 'archive', 4400), mk('Xcode_16.xip', `${H}/Downloads`, 8.1, 'archive', 300),
  mk('IMG_archive.psd', `${H}/Pictures`, 4.4, 'image', 1900), mk('debug.log', `${H}/Library/Logs`, 3.8, 'doc', 2), mk('libsystem.dylib', '/usr/lib', 1.2, 'app', 90, 'system'),
];
const downloads = [
  files.find((f) => f.name === 'Xcode_16.xip')!, mk('Holiday 2025', `${H}/Downloads`, 5.6, 'folder', 210), mk('ubuntu-24.04.iso', `${H}/Downloads`, 5.1, 'archive', 400),
  mk('lecture-03.mp4', `${H}/Downloads`, 1.9, 'media', 130), mk('zoom-setup.pkg', `${H}/Downloads`, 0.09, 'archive', 520), mk('Invoice (4).pdf', `${H}/Downloads`, 0.01, 'doc', 190),
];
const shots = [420, 300, 210, 150, 120].map((d, i) => mk(`Screenshot ${i + 1}.png`, `${H}/Desktop`, 0.004 - i * 0.0005, 'image', d));
const suspects = [
  mk('node_modules', `${H}/dev/tiny-button`, 61.4, 'folder'), files[0]!, files[1]!, mk('Caches', `${H}/Library`, 33.8, 'folder', 1, 'essential'), files[2]!, mk('Downloads', H, 27.3, 'folder', 1, 'essential'),
];
const kinds = ([['media', 214], ['code', 171], ['archive', 122], ['image', 84], ['app', 71], ['other', 52], ['doc', 21]] as [Kind, number][]).map(([kind, s]) => ({ kind, size: s * G, files: s * 900 }));
const overview: Overview = { scan: Math.round(now - Number(q.get('age') ?? 0) * 3600), root: q.has('home') ? H : '/', whole_disk: !q.has('home'), size: 735 * G, files: 3_412_889, folders: 512_204, denied: 214, skipped: 0, balance: null, disk, kinds, suspects };
overview.balance = { found: overview.size, shared: 96 * G, unseen: used - 735 * G + 96 * G + 31 * G, spare: 31 * G, used };

const top = [
  mk('Movies', H, 214, 'folder', 9), mk('dev', H, 141, 'folder', 1), mk('Library', H, 122, 'folder', 0, 'essential'), mk('Documents', H, 61, 'folder', 3, 'essential'),
  mk('Pictures', H, 44, 'folder', 30, 'essential'), files[3]!, mk('Downloads', H, 27.3, 'folder', 1, 'essential'), files[4]!,
];
const sug = (rule: string, menu: 'dev' | 'junk', risk: Suggestion['risk'], d: Item[]): Suggestion => ({ rule, menu, risk, size: d.reduce((s, i) => s + i.size, 0), items: d.map((i) => i.id), details: d, refill: rule === 'app_cache' ? { size: 4.1 * G, since: now - 24 * day } : null });
const suggestions = [
  sug('node_modules', 'dev', 'safe', [suspects[0]!, mk('node_modules', `${H}/dev/blog`, 1.3, 'folder')]), sug('xcode_derived', 'dev', 'safe', [mk('DerivedData', `${H}/Library/Developer/Xcode`, 38, 'folder')]),
  sug('ai_models', 'dev', 'careful', [mk('models', `${H}/.lmstudio`, 71, 'folder')]), sug('docker', 'dev', 'info', [mk('vms', `${H}/Library/Containers/com.docker.docker/Data`, 41.6, 'folder')]),
  sug('app_cache', 'junk', 'safe', [mk('com.spotify.client', `${H}/Library/Caches`, 9.4, 'folder'), mk('Google', `${H}/Library/Caches`, 6.1, 'folder')]), sug('logs', 'junk', 'safe', [mk('CrashLogs', `${H}/Library/Logs`, 3.9, 'folder')]),
  sug('installers', 'junk', 'careful', [files[5]!]), sug('phone_backup', 'junk', 'careful', [mk('00008110-A', `${H}/Library/Application Support/MobileSync/Backup`, 57, 'folder')]),
];
const armies: Army[] = [
  { size: 12.4 * G, waste: 24.8 * G, files: [mk('trip.mov', `${H}/Movies`, 12.4, 'media', 700), mk('trip copy.mov', `${H}/Desktop`, 12.4, 'media', 300), mk('trip (1).mov', `${H}/Downloads`, 12.4, 'media', 200)] },
  { size: 2.1 * G, waste: 2.1 * G, files: [mk('album.zip', `${H}/Music`, 2.1, 'archive', 1500), mk('album.zip', `${H}/Downloads`, 2.1, 'archive', 1200)] },
];
const looks: Army[] = [4, 3, 2].map((n, g) => {
  const f = Array.from({ length: n }, (_, i) => mk(`IMG_${3560 + g * 40 + i}.HEIC`, `${H}/Pictures/${2024 + g}`, 0.004 - i * 0.0006, 'image', 200 + g * 90));
  return { size: f[0]!.size, waste: f.slice(1).reduce((s, i) => s + i.size, 0), files: f };
});
/** A generated photo. All members of a group share the same landscape. */
async function picture(id: number): Promise<ArrayBuffer> {
  const g = looks.findIndex((a) => a.files.some((f) => f.id === id));
  const c = new OffscreenCanvas(320, 240);
  const x = c.getContext('2d')!;
  const sky = x.createLinearGradient(0, 0, 0, 240);
  sky.addColorStop(0, ['#f2a65a', '#6aa9e9', '#33415c'][g] ?? '#999');
  sky.addColorStop(1, ['#772f1a', '#e9f1f7', '#979dac'][g] ?? '#555');
  x.fillStyle = sky;
  x.fillRect(0, 0, 320, 240);
  x.fillStyle = '#0006';
  x.beginPath();
  x.ellipse(160 + (id % 4) * 6, 250, 210, 90, 0, 0, 7);
  x.fill();
  return (await c.convertToBlob()).arrayBuffer();
}
/** A generated app icon. */
async function badge(path: string): Promise<ArrayBuffer> {
  const n = path.split('/').at(-1)!;
  const c = new OffscreenCanvas(160, 160);
  const x = c.getContext('2d')!;
  x.fillStyle = `hsl(${(n.length * 47 + n.charCodeAt(0) * 13) % 360} 62% 52%)`;
  x.beginPath();
  x.roundRect(15, 15, 130, 130, 30);
  x.fill();
  x.fillStyle = '#fff';
  x.beginPath();
  x.arc(80, 80, 30, 0, 7);
  x.fill();
  return (await c.convertToBlob()).arrayBuffer();
}
let key = 1;
const part = (what: What, path: string, gb: number, risky = false): Part => ({ key: key++, what, path, size: gb * G, files: 40, risky });
const L = `${H}/Library`;
const apps: Apps = {
  apps: [
    { id: 'com.valve.steam', name: 'Steam', maker: null, version: null, store: null, used: now - 12 * day, locked: null, parts: [part('app', '/Applications/Steam.app', 0.9), part('data', `${L}/Application Support/Steam`, 88, true), part('cache', `${L}/Caches/Steam`, 0.2)] },
    { id: 'com.spotify.client', name: 'Spotify', maker: null, version: null, store: null, used: now - day, locked: null, parts: [part('app', '/Applications/Spotify.app', 0.45), part('cache', `${L}/Caches/com.spotify.client`, 5.9), part('data', `${L}/Application Support/Spotify`, 0.9, true), part('state', `${L}/Saved Application State/com.spotify.client.savedState`, 0.0001)] },
    { id: 'Steam:7', name: 'Blockfall Online', maker: null, version: null, store: 'Steam', used: now - 200 * day, locked: null, parts: [part('program', `${L}/Application Support/Steam/steamapps/common/Blockfall Online`, 64), part('app', `${H}/Applications/Blockfall Online.app`, 0.0001)] },
    { id: 'com.apple.imovieapp', name: 'iMovie', maker: null, version: null, store: null, used: now - 700 * day, locked: 'admin', parts: [part('app', '/Applications/iMovie.app', 3.9)] },
    { id: 'org.old.thing', name: 'Old Thing', maker: null, version: null, store: null, used: null, locked: null, parts: [part('app', '/Applications/Old Thing.app', 0.3)] },
  ],
  orphans: [{ id: 'com.forgotten.editor', parts: [part('data', `${L}/Application Support/com.forgotten.editor`, 1.4, true), part('cache', `${L}/Caches/com.forgotten.editor`, 0.6, true)] }],
};
let since = 0;
const keep: Keep[] = q.has('keep') ? [{ path: `${H}/Documents/Thesis`, skip: false }, { path: `${H}/Movies/Wedding`, skip: true }] : [];
const all = () => [...files, ...downloads, ...shots, ...top, ...suspects, ...suggestions.flatMap((s) => s.details), ...armies.flatMap((a) => a.files), ...looks.flatMap((a) => a.files)];
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
let stop = false;
let pending: number[] = [];
let freed = 0;
let refused: Item[] = [];
const removed = new Set<number>();
/** `#past=3` starts with that many undoable cleanups. */
let past = Array.from({ length: Number(q.get('past') ?? 0) }, (_, i) => ({ ts: Math.round(now - (i + 1) * 1.3 * day), count: 2 + i, bytes: (3.1 + i * 2.7) * G }));
let trash = 18.4 * G;
const other: Disk = { name: 'Backup', mount: '/Volumes/Backup', fs: 'exfat', total: 2000 * G, free: (q.get('usb') === 'small' ? 1 : 640) * G, used: 1360 * G, removable: true };
let carried = { count: 0, bytes: 0 };

export async function mock(cmd: string, a: Record<string, unknown>, tick: (t: unknown) => void): Promise<unknown> {
  // `#fail=toilet_flush:finder_denied` makes that command fail with that error.
  const [broken, ...word] = (q.get('fail') ?? '').split(':');
  if (cmd === broken) {
    await new Promise((r) => setTimeout(r, Number(q.get('slow') ?? 0)));
    throw word.join(':');
  }
  if (q.get('os') === 'windows') {
    const { windows } = await import('./mock-windows');
    const r = await windows(cmd, a, tick, q.get('uninstall'));
    if (r !== undefined) return r;
  }
  switch (cmd) {
    case 'bootstrap': return { saved: { settings, achievements: { spit_100: now - 9 * day, nice: now - 2 * day }, tally: { first_day: Math.floor(now / day) - 80, weeks: 7, clean_days: 4, photos: 36, files: 6_200_000 }, cleaned: 212 * G, cleaned_in: q.has('years') ? { [new Date(now * 1000).getUTCFullYear()]: 84 * G } : {}, last_open: q.has('first') ? 0 : now - day, keep, keep_lost: q.has('lost') }, disks, os: q.get('os') ?? 'macos', version: '0.13.1', now, rescued: q.has('rescued'), update: q.has('update') ? '0.14.0' : null, updated: q.has('updated') } satisfies Boot;
    case 'list_disks': return disks;
    case 'versions': return 'GigaBelly 0.13.0\nmacos 26.4 (aarch64)';
    case 'places': return Array.from({ length: q.has('places') ? 3 : 1 }, (_, i) => ({ id: overview.scan - i * 7000, root: ['/', '/Volumes/Backup', '/Users/ada'][i]!, size: [735, 1310, 402][i]! * G, online: i !== 1 })).reverse();
    // `#ask=1` shows the question about permissions, `#update=1` a newer version, `#first=1` the first start.
    case 'access': return { full: !q.has('ask'), asked: !q.has('ask'), pieces: ['Desktop', 'Documents', 'Downloads', 'Pictures', 'Movies', 'Music', 'Library', '*'], only: null };
    case 'check_update': await wait(500); return null;
    case 'install_update':
      tick({ version: '0.14.1' });
      for (let i = 0; i <= 100; i += 4) { await wait(60); tick({ download: i }); }
      tick('wait'); await wait(900); tick('install'); await wait(900);
      return;
    case 'unlock': return true;
    case 'tally': return;
    case 'cancel': stop = true; return;
    case 'scan': {
      stop = false;
      const steps = q.has('slow') ? 400 : 15;
      for (let i = 1; i <= steps && !stop; i++) {
        tick({ files: i * 8531, bytes: i * 1.9 * G, denied: 0, current: `${H}/Library/Application Support/Steam/steamapps/common/${i}` });
        await wait(60);
      }
      return !stop;
    }
    case 'overview': return overview;
    case 'search': {
      const f = a.query as Query;
      const age = (i: Item) => (now - i.mtime) / day;
      return { more: 0, items: all().filter((i, n, l) => l.findIndex((x) => x.id === i.id) === n && i.name.toLowerCase().includes(f.text.toLowerCase())
        && i.size >= f.min_mb * 1e6 && (!f.kind || i.kind === f.kind) && (!f.days || (!i.dir && (f.days > 0 ? age(i) > f.days : age(i) < -f.days)))) };
    }
    case 'folder': return { items: a.id ? top.map((i) => ({ ...i, id: i.id + 1000 * ((a.id as number) + 1), size: i.size * 0.29 })) : top, more: 38 };
    case 'node_info': {
      const item = all().find((i) => i.id === a.id) ?? { ...mk('clip.mov', `${H}/Movies`, 3.2, 'media'), id: a.id as number, ...(a.id ? {} : { size: 735 * G, files: 3_412_889 }) };
      return { item, crumbs: a.id ? [[0, '/'], [2, 'Users'], [a.id, item.name]] : [[0, '/']] };
    }
    case 'big_boys': return files.filter((f) => !a.kind || f.kind === a.kind);
    // `#forgotten=none`, `outside` or `shots` (screenshots only).
    case 'forgotten': {
      const f = q.get('forgotten');
      const old = (l: Item[]) => (f === 'none' ? [] : l.filter((x) => now - x.mtime > (a.months as number) * 30 * day));
      return { downloads: f === 'outside' ? null : f === 'shots' ? [] : old(downloads), screenshots: f === 'outside' ? null : old(shots) };
    }
    // `#startup=none`.
    case 'startup_list': return q.get('startup') === 'none' ? [] : [
      { name: 'Docker', icon: '/Applications/Docker.app', background: true }, { name: 'Redis', icon: null, background: true },
      { name: 'Spotify', icon: '/Applications/Spotify.app', background: q.get('os') !== 'windows' }, { name: 'Steam', icon: '/Applications/Steam.app', background: q.get('os') !== 'windows' },
    ];
    case 'open_startup_settings': return null;
    case 'save_card': return true;
    case 'fossils': return files.filter((f) => now - f.mtime > (a.years as number) * 365 * day);
    case 'suggestions': return suggestions;
    case 'find_clones': for (let i = 0; i < 20; i++) { tick({ stage: Math.min(2, i >> 2), done: i * G, total: 20 * G }); await wait(50); } return armies;
    case 'find_looks': for (let i = 0; i < 20; i++) { tick({ stage: 0, done: i * 90, total: 1800 }); await wait(50); } return { groups: looks, unread: q.get('os') === 'windows' ? 128 : 0 } satisfies Looks;
    case 'thumb': return picture(a.id as number);
    case 'undo_list': return past;
    case 'accept_keep': return;
    case 'undo_batch': removed.clear(); past = past.filter((u) => u.ts !== a.ts); await wait(300); return q.has('taken') ? { count: 1, bytes: freed, failed: [{ path: `${H}/Library/Caches/Google`, error: 'undo_taken: x' }] } : { count: 2, bytes: freed, failed: [] };
    case 'uninstall_app': since = Date.now(); await wait(300); if (q.get('uninstall') === 'missing') throw 'no_store'; return true;
    case 'uninstall_state': { const gone = Date.now() - since > 5000; return { gone, open: !gone }; }
    case 'uninstall_rest': { const g = apps.apps.find((x) => x.store)!; apps.apps = apps.apps.filter((x) => x !== g); return g.parts.slice(1); }
    case 'glance': {
      const seen = q.has('scan');
      return {
        settings, os: q.get('os') ?? 'macos', disk: disks[0]!, others: q.has('disks') ? disks.slice(1, 3) : [], busy: false,
        scanned: seen ? now - 2 * day : null, size: 500 * G, more: seen ? 14.2 * G : 0, spare: seen ? 18.4 * G : null,
        grown: seen ? [['Docker', 8.1 * G], ['Xcode', 3.6 * G], ['Downloads', 1.2 * G]] : [],
      } satisfies Glimpse;
    }
    case 'glance_scan': {
      for (let i = 1; i <= 100; i++) {
        (tick as (n: unknown) => void)(i * 5 * G);
        await wait(60);
      }
      return;
    }
    case 'glance_apps': return apps.apps.map((x) => ({ path: x.store ? x.id : x.parts[0]!.path, name: x.name, id: x.id }));
    case 'app_icon': return badge(a.path as string);
    case 'list_apps': for (let i = 0; a.fresh && i < 10; i++) { tick({ stage: 0, done: i, total: 10 }); await wait(Number(q.get('slow') ?? 50)); } return apps;
    case 'plan_apps': {
      const it = [...apps.apps, ...apps.orphans].flatMap((x) => x.parts).filter((p) => (a.keys as number[]).includes(p.key));
      freed = it.reduce((s, i) => s + i.size, 0);
      return { token: 'x', items: it.map((p) => ({ id: null, path: p.path, size: p.size, files: p.files, dir: true, kind: 'folder' as Kind, changed: false, cloud: null, sensitive: null, vault: null, unsent: null })), blocked: [], total: freed, files: 9 };
    }
    case 'keep': { const i = all().find((x) => x.id === a.id)!; keep.push({ path: `${i.place}/${i.name}`, skip: a.skip as boolean }); return [...keep]; }
    case 'unkeep': keep.splice(keep.findIndex((k) => k.path === a.path), 1); return [...keep];
    case 'local_snapshots': return 12;
    // `#health=bad`, `off`, `desktop` or `unknown`.
    case 'health': {
      await wait(400);
      const h = q.get('health');
      if (h === 'unknown') return { drive: { state: 'unknown', wear: null, hours: null, errors: null }, battery: null, backup: { on: null, last: null } };
      return {
        drive: h === 'bad' ? { state: 'failing', wear: 96, hours: 31_240, errors: 14 } : { state: 'good', wear: 3, hours: 2140, errors: 0 },
        battery: h === 'desktop' ? null : h === 'off' ? { state: 'worn', percent: 74, cycles: 912 } : { state: 'good', percent: 94, cycles: 110 },
        backup: h === 'off' || h === 'bad' ? { on: false, last: null } : { on: true, last: now - day },
      };
    }
    case 'open_backup_settings': return null;
    case 'basket': {
      const items = all().filter((x, i, l) => (a.ids as number[]).includes(x.id) && l.findIndex((y) => y.id === x.id) === i).sort((x, y) => y.size - x.size);
      return { items, size: items.reduce((s, i) => s + i.size, 0), gone: [] } satisfies Basket;
    }
    case 'make_plan': {
      await wait(Number(q.get('slow') ?? 0));
      pending = a.ids as number[];
      freed = all().filter((x, i, l) => pending.includes(x.id) && l.findIndex((y) => y.id === x.id) === i).reduce((s, i) => s + i.size, 0);
      const it = all().filter((x, i, l) => pending.includes(x.id) && l.findIndex((y) => y.id === x.id) === i);
      return { token: 'x', items: it.map((i, n) => ({ id: i.id, path: `${i.place}/${i.name}`, size: i.size, files: i.files, dir: i.dir, kind: i.kind, changed: q.has('age') && i.dir, cloud: q.get('cloud') === 'all' || (q.has('cloud') && i.kind === 'media') ? 'iCloud' : null, sensitive: q.has('private') ? (['browser', 'passwords', 'wallet', 'photos', 'messages', 'notes'] as const)[n] ?? null : null, vault: q.has('private') && n === 1 ? 'Family.kdbx' : null, unsent: q.has('unsent') && !n ? i.name : null })), blocked: [{ path: `${H}/.ssh`, reason: 'secrets' }], total: it.reduce((s, i) => s + i.size, 0), files: it.reduce((s, i) => s + i.files, 0) };
    }
    // `#stuck=1` leaves everything but the caches of apps where it is.
    case 'execute_plan': {
      const plan = all().filter((x, i, l) => pending.includes(x.id) && l.findIndex((y) => y.id === x.id) === i);
      const stays = q.has('stuck') ? plan.filter((i) => !i.place.endsWith('/Caches')) : [];
      let sum = 0;
      for (const [n, i] of plan.entries()) {
        if (!stays.includes(i)) sum += i.size;
        await wait(Number(q.get('slow') ?? 60));
        tick([n + 1, sum]);
      }
      if (stays.length) {
        refused = stays;
        pending = pending.filter((i) => !stays.some((x) => x.id === i));
        freed = sum;
      }
      pending.forEach((i) => removed.add(i));
      refused = refused.filter((i) => !removed.has(i.id));
      const ts = Math.round(Date.now() / 1000); past = [{ ts, count: 2, bytes: freed }, ...past]; return { count: 2, undo: ts, moved: pending, bytes: freed, files: 10, failed: stays.map((i) => ({ path: `${i.place}/${i.name}`, error: 'in_use: x' })) };
    }
    case 'toilet_size': return trash;
    // `#own=1`: nothing in the trash but the app's own items.
    case 'toilet_mixed': return !q.has('own');
    case 'erase_ours': {
      const ours = past.filter((u) => (a.batches as number[]).includes(u.ts));
      for (let i = 1; i <= 5; i++) { tick(i); await wait(120); }
      past = [];
      const gone = ours.reduce((s, u) => s + u.bytes, 0);
      trash = Math.max(0, trash - gone);
      return { count: ours.length, bytes: gone, failed: q.has('taken') ? [{ path: `${H}/Movies/Wedding`, error: 'copy_away: x' }] : [] };
    }
    case 'make_room': {
      await wait(200);
      const picked: Suggestion[] = [];
      let size = 0;
      const open = suggestions.filter((s) => s.risk === 'safe' && !s.details.some((d) => refused.includes(d) || removed.has(d.id)));
      for (const s of open) {
        if (size >= (a.bytes as number)) break;
        picked.push(s);
        size += s.size;
      }
      return { picked, size, yours: suggestions.filter((s) => s.risk === 'careful'), stuck: refused.map((i) => ({ id: i.id, path: `${i.place}/${i.name}`, size: i.size, error: 'in_use: x', tried: true })) } satisfies Room;
    }
    // `#usb=1` connects a second disk, `#usb=small` a full one.
    case 'move_targets': return q.has('usb') ? [other] : [];
    case 'plan_move': {
      await wait(300);
      const it = all().filter((x, i, l) => (a.ids as number[]).includes(x.id) && l.findIndex((y) => y.id === x.id) === i);
      const size = it.reduce((s, i) => s + i.size, 0);
      carried = { count: it.length, bytes: size };
      return { token: 'm', items: it.map((i) => ({ path: `${i.place}/${i.name}`, bytes: i.size, size: i.size, files: i.files, dir: i.dir, cloud: q.has('cloud') ? 'iCloud' : null })), blocked: [{ path: `${H}/dev/app/node_modules`, reason: 'fixed' }], bytes: size, size, fits: q.get('usb') !== 'small', disk: other } satisfies Job;
    }
    case 'execute_move': {
      stop = false;
      const steps = q.has('slow') ? 300 : 20;
      for (let i = 0; i <= steps && !stop; i++) { tick({ done: (carried.bytes * 2 * i) / steps, item: Math.min(carried.count - 1, Math.floor((i / steps) * carried.count)) }); await wait(60); }
      return stop ? { count: 0, bytes: 0, failed: [], undo: null, stopped: true } : { ...carried, failed: [], undo: 1, stopped: false };
    }
    case 'moved_list': return q.has('usb') ? [{ ts: now - day, from: `${H}/Movies/Wedding`, path: '/Volumes/Backup/GigaBelly/Movies/Wedding', disk: 'Backup', size: 41 * G, online: true }, { ts: now - 9 * day, from: `${H}/VMs/old.img`, path: '/Volumes/Red/GigaBelly/VMs/old.img', disk: 'Red', size: 22 * G, online: false }] : [];
    // `#slow=3000` delays the reply, as Finder does with a full trash.
    case 'toilet_flush': {
      const [start, ms] = [trash, Number(q.get('slow') ?? 0)];
      for (let i = 1; i <= 20; i++) { await wait(ms / 20); trash = start * (1 - i / 20); }
      return;
    }
    case 'weight_history': { const r = { root: '/', points: q.has('new') ? [] : [610, 640, 632, 688, 701, 735].map((s, i) => ({ ts: now - (5 - i) * 9 * day, size: s * G, files: 3e6 + i * 1e5, used: (s + 70) * G })), changes: [{ path: `${H}/Library/Containers/com.docker.docker/Data/vms`, name: 'Docker', id: top[0]!.id, before: 40 * G, after: 58 * G }, { path: `${H}/Movies`, name: 'Movies', id: top[1]!.id, before: 80 * G, after: 86.2 * G }, { path: `${H}/Downloads`, name: 'Downloads', id: null, before: 31 * G, after: 27.3 * G }] };
      // `#calm`: nothing grew.
      return { ...r, recent: q.has('new') || q.has('calm') ? null : { since: now - 9 * day, more: 34 * G, grown: r.changes.filter((c) => c.after > c.before) } };
    }
    case 'save_report': return true;
    default: return null;
  }
}
/** `#view=map&scan=1` opens a page directly, for screenshots. */
export const scenario = { view: q.get('view'), scanned: q.has('scan') };
