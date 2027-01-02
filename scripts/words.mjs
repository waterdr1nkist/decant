// Finds every phrase Decant can show, and checks that each language has it.
//   npm run words             says what's missing or left over, and fails if anything is
//   npm run words -- de       lists what German still needs, ready to fill in
import { readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { parse } from 'svelte/compiler'
import { phrases, walk } from '../src/lang/wrap.js'

const under = (d, end) => readdirSync(d, { withFileTypes: true }).flatMap((f) => (f.isDirectory() ? under(join(d, f.name), end) : end.test(f.name) ? [join(d, f.name)] : []))
const found = new Map()
const add = (s, where) => {
  const key = s.replaceAll('’', "'").replace(/\s+/g, ' ').trim()
  // Names, units and code are the same in every language.
  if (!/\p{L}{2}/u.test(key.replaceAll('{}', '')) || KEEP.has(key) || CODE.test(key)) return
  if (!found.has(key)) found.set(key, where.replaceAll('\\', '/').replace(/^src\//, ''))
}
const KEEP = new Set(readFileSync('src/lang/same.txt', 'utf8').split(/\r?\n/).filter((l) => l && !l.startsWith('#')))
const CODE = /^(#version|M[\d{]|inset|Arrow|\{\}(concat|anull|amix|,\{\})|Dialogue|\.|main|input|button,|\(pre|\(forced|linear-|cubic-|oklch|rgb|translate|circle|url|@page|page: |border:|opacity:|--|<|\d* ?\{\}px|Ctrl|https?:)|="|=>|\$\{|^[a-z]+(-[a-z]+)*$|^\S+\.(exe|dll|png|txt|svelte|mp4)$/

// What's written between tags, and what's in a page's own code.
const scripts = (n, where) => {
  if (!n || typeof n !== 'object') return
  if (Array.isArray(n)) return n.forEach((x) => scripts(x, where))
  if (n.type === 'ImportDeclaration' || n.type?.startsWith('TSType') || n.type === 'TSLiteralType') return
  if (n.type === 'Literal' || n.type === 'TemplateLiteral') { phrases(n).forEach((p) => add(p, where)); if (n.type === 'Literal') return }
  for (const k in n) if (!['parent', 'metadata', 'loc'].includes(k)) scripts(n[k], where)
}
// The worlds and logos are only drawings: nothing in them is ever read.
const drawn = /[\\/](worlds|logos|extra)[\\/]/
for (const f of under('src', /\.svelte$/).filter((f) => !drawn.test(f))) {
  const page = walk(readFileSync(f, 'utf8'), (_a, _b, _c, keys) => keys.forEach((k) => add(k, f)))
  scripts(page.instance?.content, f); scripts(page.module?.content, f)
  // Choices listed in the page itself: options={[['size', 'Target size'], ['quality', 'Quality']]}.
  const lists = (n) => { if (!n || typeof n !== 'object' || n.name === 'class') return; if (Array.isArray(n)) return n.forEach(lists); if (n.type === 'ArrayExpression') scripts(n, f); for (const k in n) if (!['parent', 'metadata', 'loc'].includes(k)) lists(n[k]) }
  lists(page.fragment)
  // Handlers in the page itself can say things too: onclick={() => say('Copied')}.
  const calls = (n) => { if (!n || typeof n !== 'object') return; if (Array.isArray(n)) return n.forEach(calls); if (n.type === 'CallExpression' && ['say', 't', 'notice'].includes(n.callee.name)) scripts(n.arguments, f); if (n.type !== 'RegularElement' || n.name !== 'svg') for (const k in n) if (!['parent', 'metadata', 'css', 'instance', 'module'].includes(k)) calls(n[k]) }
  calls(page.fragment)
}
for (const f of under('src', /\.ts$/)) if (!drawn.test(f) && !/lang|icons\.ts|palette\.ts|themes\.ts|sound\.ts|voice\.ts|palette|colour\.ts|glass\.ts|also\.ts|match\.ts/.test(f.replace(/^src./, ''))) scripts(parse(`<script lang="ts">${readFileSync(f, 'utf8').replaceAll('</script', '<\\/script')}</script>`, { modern: true }).instance.content, f)

// The engine: sentences, and short notes that start with a capital.
for (const f of under('src-tauri/src', /\.rs$/)) {
  if (/tests\.rs$|main\.rs$|docs\.rs$|phones\.rs$/.test(f)) continue
  const code = readFileSync(f, 'utf8').split(/#\[cfg\(test\)\]\r?\nmod tests \{/)[0]
  for (const line of code.split('\n')) {
    if (/^\s*\/\//.test(line)) continue
    for (const [, s] of line.matchAll(/(?<!r)"((?:[^"\\]|\\.)*)"/g)) {
      const text = s.replace(/\\n/g, ' ').replace(/\\"/g, '"').replace(/\\t\{\w*\}$/, '').replace(/\{[^}]*\}/g, '{}')
      if (/^\{?\}?[\p{Lu}{]/u.test(text) && /\p{L}{2}/u.test(text.replaceAll('{}', ''))) add(text, f)
    }
  }
}

const all = [...found]
const want = process.argv[2]
const read = (l) => JSON.parse(readFileSync(`src/lang/${l}.json`, 'utf8'))
if (want === '--all') for (const [k, f] of all) console.log(`${f}\t${k}`)
else if (want) { let has = {}; try { has = read(want) } catch {} ; for (const [k, f] of all) if (!(k in has)) console.log(`${f}\t${k}`) }
else {
  let bad = 0
  for (const file of readdirSync('src/lang').filter((f) => f.endsWith('.json'))) {
    const l = file.slice(0, -5), words = read(l), wrong = []
    // American English only needs the few that are spelt differently.
    if (l !== 'en-US') for (const [k] of all) if (!(k in words)) wrong.push(`missing: ${k}`)
    const needs = new Intl.PluralRules(l).resolvedOptions().pluralCategories
    for (const [k, v] of Object.entries(words)) {
      if (!found.has(k)) wrong.push(`no longer used: ${k}`)
      const gaps = (s) => (s.match(/\{\d*\}/g) ?? []).length
      // Which of its gaps is the one that's counted.
      if (typeof v !== 'string' && 'by' in v && !(v.by >= 1 && v.by <= gaps(k))) wrong.push(`no gap ${v.by}: ${k}`)
      for (const [form, s] of typeof v === 'string' ? [['', v]] : Object.entries(v).filter(([form]) => form !== 'by')) {
        if (!s) wrong.push(`empty: ${k}`)
        if (gaps(s) !== gaps(k) && !(form === 'one' && gaps(s) === gaps(k) - 1)) wrong.push(`gaps differ: ${k} → ${s}`)
        if ((s.match(/<\/?b>/g) ?? []).length !== (k.match(/<\/?b>/g) ?? []).length) wrong.push(`bold differs: ${k} → ${s}`)
      }
      if (typeof v !== 'string') for (const c of needs) if (!(c in v) && !('other' in v)) wrong.push(`no "${c}" form: ${k}`)
    }
    console.log(`${l}: ${wrong.length ? `${wrong.length} problems` : 'complete'}`)
    wrong.slice(0, 15).forEach((w) => console.log(`  ${w}`))
    bad += wrong.length
  }
  console.log(`${all.length} phrases`)
  process.exitCode = bad ? 1 : 0
}
