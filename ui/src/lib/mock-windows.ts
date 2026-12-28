/**
 * Made-up Windows programs for `npm run ui`, opened with `#os=windows`.
 * `#uninstall=clean`, `declined` or `returns` changes how the uninstaller behaves.
 */
import type { AppInfo, Apps, Kind, Part, Plan, Removal } from './api';

const G = 1024 ** 3;
const DATA = 'C:\\Users\\ada\\AppData';
let key = 9000;
const program = (name: string, maker: string | null, version: string | null, gb: number, path = `C:\\Program Files\\${name}`, locked: AppInfo['locked'] = null): AppInfo => ({
  id: `m64\\${name}`, name, maker, version, used: null, locked, store: null,
  parts: [{ key: key++, what: 'program', path, size: gb * G, files: 0, risky: false }],
});
const rest = (path: string, gb: number): Part => ({ key: key++, what: 'data', path: `${DATA}\\${path}`, size: gb * G, files: 40, risky: true });
const list: Apps = {
  apps: [
    program('Blockfall Online', 'Tiny Dragon Games', '4.1', 96, 'D:\\Games\\Blockfall Online'),
    program('Pixel Painter 2027', 'Pixel Works Inc.', '27.0.1', 5.2),
    program('Loud Music', 'Loud AB', '1.2.31', 0.41, `${DATA}\\Roaming\\Loud Music`),
    program('PDF Thing (64-bit)', 'Thing Software', '11.3', 0.62),
    program('Printer Helper', 'Printers Ltd.', '9.0', 0.21),
    program('Company Agent', 'Your Workplace', '3.4', 0.08, '', 'no_remove'),
    program('Old Tool', null, null, 0, ''),
  ],
  orphans: [],
};
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
let leaving: AppInfo | null = null;
let since = 0;

/** Returns undefined for commands that are the same on every system. */
export async function windows(cmd: string, a: Record<string, unknown>, tick: (t: unknown) => void, mode: string | null): Promise<unknown> {
  const spent = Date.now() - since;
  switch (cmd) {
    case 'glance_apps': return list.apps.map((x) => ({ path: x.id, name: x.name, id: '' }));
    case 'list_apps': for (let i = 0; a.fresh && i < 7; i++) { tick({ stage: 0, done: i, total: 7 }); await wait(60); } return structuredClone(list);
    case 'uninstall_app':
      leaving = list.apps.find((x) => x.parts[0]!.key === a.key)!;
      await wait(500);
      if (leaving.name === 'Old Tool') throw 'no_uninstaller: x';
      if (leaving.name === 'Printer Helper') throw 'app_running: x';
      since = Date.now();
      return mode !== 'declined';
    case 'uninstall_state': return { open: mode === 'returns' ? spent < 1500 : spent < 6000, gone: spent > (mode === 'returns' ? 9000 : 5000) } satisfies Removal;
    case 'uninstall_rest': {
      const { name, id } = leaving!;
      list.apps = list.apps.filter((x) => x.id !== id);
      const parts = mode === 'clean' ? [] : [rest(`Local\\${name}`, 1.9), rest(`Roaming\\${name}`, 0.03)];
      if (parts.length) list.orphans = [...list.orphans, { id: name, parts }];
      await wait(400);
      return parts;
    }
    case 'plan_apps': {
      const it = list.orphans.flatMap((x) => x.parts).filter((p) => (a.keys as number[]).includes(p.key));
      const total = it.reduce((s, i) => s + i.size, 0);
      list.orphans = list.orphans.map((o) => ({ ...o, parts: o.parts.filter((p) => !it.includes(p)) })).filter((o) => o.parts.length);
      return { token: 'x', items: it.map((p) => ({ id: null, path: p.path, size: p.size, files: p.files, dir: true, kind: 'folder' as Kind, changed: false, cloud: null, sensitive: null, vault: null, unsent: null })), blocked: [], total, files: 9 } satisfies Plan;
    }
    default: return undefined;
  }
}
