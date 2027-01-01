// Collects the licence text of every library compiled into Decant,
// so the installer can carry the notices those licences ask for.
import { execFileSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const texts = new Map() // licence text -> the packages that use it
const missing = []

function add(name, licence, dir) {
  const files = readdirSync(dir).filter((f) => /^(licen[cs]e|copying|notice|unlicense|ofl)/i.test(f) && !/\.(rs|js|ts)$/.test(f))
  let found = false
  for (const f of files) {
    try {
      const text = readFileSync(join(dir, f), 'utf8').replace(/\r\n/g, '\n').trim()
      texts.set(text, [...(texts.get(text) ?? []), `${name} (${licence})`])
      found = true
    } catch { /* a folder of licences, or a link that didn't survive packaging */ }
  }
  if (!found) missing.push(`${name} (${licence})`)
}

const meta = JSON.parse(execFileSync('cargo', ['metadata', '--manifest-path', join(root, 'src-tauri/Cargo.toml'), '--format-version', '1',
  '--filter-platform', 'x86_64-pc-windows-msvc'], { encoding: 'utf8', maxBuffer: 1 << 28 }))
for (const p of meta.packages) if (p.source) add(`${p.name} ${p.version}`, p.license ?? 'see its repository', dirname(p.manifest_path))

for (const name of ['svelte', '@lucide/svelte', '@fontsource-variable/familjen-grotesk', '@fontsource-variable/nunito', '@fontsource-variable/literata', '@fontsource-variable/exo-2', '@fontsource-variable/pixelify-sans', '@fontsource/jersey-15', '@tauri-apps/api', '@tauri-apps/plugin-dialog', '@tauri-apps/plugin-opener']) {
  const dir = join(root, 'node_modules', name)
  if (!existsSync(dir)) continue
  const p = JSON.parse(readFileSync(join(dir, 'package.json'), 'utf8'))
  add(`${p.name} ${p.version}`, p.license, dir)
}

const out = join(root, 'src-tauri/tools/licenses')
mkdirSync(out, { recursive: true })
// Programs whose download doesn't include the full text of their licence.
for (const f of readdirSync(join(root, 'scripts/notices'))) copyFileSync(join(root, 'scripts/notices', f), join(out, f))
const parts = [...texts].map(([text, who]) => `${who.join('\n')}\n\n${text}`)
if (missing.length) parts.push(`These libraries name their licence but ship no copy of its text:\n\n${missing.join('\n')}`)
writeFileSync(join(out, 'Libraries.txt'), parts.join(`\n\n${'='.repeat(78)}\n\n`))
console.log(`${texts.size} licence texts, ${missing.length} libraries without one`)
