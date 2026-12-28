// Writes THIRD_PARTY_LICENSES.txt, the license texts that ship inside the packages.
// Run it after changing a dependency: npm run licenses
import { execFileSync } from 'node:child_process'
import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const TARGETS = ['aarch64-apple-darwin', 'x86_64-apple-darwin', 'x86_64-pc-windows-msvc', 'x86_64-unknown-linux-musl', 'aarch64-unknown-linux-musl']
// Linked into the programs without being a dependency in Cargo.lock. musl is only in the Linux command.
const LINKED = [
  { name: 'Rust standard library', version: 'stable', terms: 'MIT OR Apache-2.0', url: 'https://github.com/rust-lang/rust', authors: ['The Rust Project contributors'], texts: [] },
  { name: 'musl', version: '1.2', terms: 'MIT', url: 'https://musl.libc.org', authors: ['2005-2020 Rich Felker, et al.'], texts: [] },
]
const read = (path) => readFileSync(path, 'utf8').replace(/^\uFEFF/, '').replace(/\r\n?/g, '\n').replace(/[ \t]+$/gm, '').trim()

/** License files in `dir`. If the terms are a choice that includes MIT, only the MIT file. */
function texts(dir, terms) {
  const files = readdirSync(dir, { withFileTypes: true })
    .filter((f) => f.isFile() && /^(licen[cs]e|copying|notice|unlicense)/i.test(f.name) && !/\.(rs|html|spdx)$/i.test(f.name))
    .map((f) => f.name).sort()
  const mit = files.filter((f) => /mit/i.test(f))
  const choice = /\bMIT\b/.test(terms) && /\bOR\b|\//.test(terms) && !/\bAND\b/.test(terms)
  return (choice && mit.length ? mit : files).map((f) => read(join(dir, f)))
}

function crates() {
  const found = new Map()
  for (const target of TARGETS) {
    const meta = JSON.parse(execFileSync('cargo', ['metadata', '--locked', '--format-version', '1', '--filter-platform', target], { cwd: root, maxBuffer: 1 << 28 }))
    const packages = new Map(meta.packages.map((p) => [p.id, p]))
    const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]))
    // Only the command is released for Linux.
    const queue = meta.workspace_members.filter((id) => !target.includes('linux') || packages.get(id).name === 'gigabelly-cli')
    const seen = new Set(queue)
    while (queue.length) {
      const id = queue.pop()
      const p = packages.get(id)
      if (p.source) found.set(id, { name: p.name, version: p.version, terms: p.license ?? 'see text', url: p.repository ?? `https://crates.io/crates/${p.name}`, authors: p.authors, dir: dirname(p.manifest_path) })
      for (const d of nodes.get(id).deps) {
        // A null kind is a normal dependency. Build and test dependencies are not shipped.
        if (d.dep_kinds.some((k) => k.kind === null) && !seen.has(d.pkg)) { seen.add(d.pkg); queue.push(d.pkg) }
      }
    }
  }
  return [...found.values()]
}

function npm() {
  const { dependencies } = JSON.parse(read(join(root, 'ui/package.json')))
  // Svelte is a development dependency, but its runtime is compiled into the interface.
  return [...Object.keys(dependencies), 'svelte'].map((name) => {
    const dir = join(root, 'ui/node_modules', name)
    if (!existsSync(dir)) throw new Error(`${name} is not installed, run npm run setup`)
    const p = JSON.parse(read(join(dir, 'package.json')))
    return { name, version: p.version, terms: p.license, url: (p.repository?.url ?? p.homepage ?? '').replace(/^git\+|\.git$/g, ''), authors: [], dir }
  })
}

const list = [...npm(), ...crates(), ...LINKED].sort((a, b) => a.name.localeCompare(b.name, 'en') || a.version.localeCompare(b.version, 'en'))
for (const p of list) p.texts ??= texts(p.dir, p.terms)

// Some crates name a license but do not include its text.
const standard = (id, heading) => list.filter((p) => p.terms === id).flatMap((p) => p.texts).find((t) => heading.test(t.slice(0, 200)))
const all = list.flatMap((p) => p.texts)
const apache = all.find((t) => /^Apache License\s+Version 2\.0/.test(t) && t.includes('END OF TERMS AND CONDITIONS'))
const mpl = standard('MPL-2.0', /Mozilla Public License/)
const mitBody = all.find((t) => /Permission is hereby granted, free of charge/.test(t) && /^(The )?MIT License/.test(t))
const mit = mitBody?.slice(mitBody.indexOf('Permission is hereby granted'))
const missing = []
for (const p of list.filter((p) => !p.texts.length)) {
  const owner = p.authors.length ? p.authors.map((a) => a.replace(/\s*<.*>/, '')).join(', ') : `The ${p.name} authors`
  const sibling = list.find((o) => o.url === p.url && o.terms === p.terms && o.texts.length)
  if (sibling) p.texts = sibling.texts
  else if (/\bMIT\b/.test(p.terms) && mit) p.texts = [`MIT License\n\nCopyright (c) ${owner}\n\n${mit}`]
  else if (/Apache-2\.0/.test(p.terms) && apache) p.texts = [apache]
  else if (/MPL-2\.0/.test(p.terms) && mpl) p.texts = [mpl]
  else missing.push(`${p.name} ${p.version} (${p.terms})`)
}
if (missing.length) throw new Error(`No license text for:\n${missing.join('\n')}`)

const groups = new Map()
for (const p of list) for (const t of p.texts) groups.set(t, [...(groups.get(t) ?? []), p])
const line = '='.repeat(80)
const out = [
  'GigaBelly is licensed under the GPL-3.0. It contains the fonts and libraries below,',
  'which keep their own licenses. The source code of each is at the address given.',
  '', ...list.map((p) => `${p.name} ${p.version} | ${p.terms} | ${p.url}`),
  ...[...groups].flatMap(([t, users]) => ['', line, `Used by: ${users.map((p) => `${p.name} ${p.version}`).join(', ')}`, line, '', t]),
]
writeFileSync(join(root, 'THIRD_PARTY_LICENSES.txt'), out.join('\n') + '\n')
console.log(`${list.length} packages, ${groups.size} texts`)
