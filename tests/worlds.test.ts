// The worlds are styles with a layout, scenery and drawings of their own. This holds each to what the app needs from it, and keeps one from leaking into another:
// a sheet that was fetched once stays on the page after somebody has changed to another style.
import assert from 'node:assert/strict'
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { test } from 'node:test'
import { waveBox, type LogoArt } from '../src/look/logo.ts'
import { LOGOS } from '../src/look/logos/index.ts'
import { WORLD_IDS, WORLDS, type World } from '../src/look/worlds/worlds.ts'
import { CURATED } from './tools/packs.ts'

const home = new URL('../src/look/worlds/', import.meta.url), text = (f: string) => readFileSync(new URL(f, home), 'utf8')
const ICONS = Object.keys(JSON.parse(text('icons/brush.json')).draw).sort(), MARKS = JSON.parse(text('marks.json'))
const closed = (d: string) => /^\s*M/.test(d) && /z\s*$/i.test(d) && !/NaN|undefined|Infinity/.test(d)

/** What stands at the left edge of a sheet: its rules, and the at-rules round them. */
function tops(css: string) {
  const out: string[] = []
  let deep = 0, now = ''
  for (const c of css.replace(/\/\*[^]*?\*\//g, '')) {
    if (c === '{') { if (!deep++) { out.push(now.trim().replace(/\s+/g, ' ')); now = '' } }
    else if (c === '}') { deep--; now = '' }
    else if (c === ';' && !deep) { out.push(now.trim()); now = '' }
    else if (!deep) now += c
  }
  assert.equal(deep, 0, 'a bracket is missing')
  return out
}

test('every world is in a pack that comes with Decant, and the other way round', () => {
  assert.deepEqual(CURATED.map((p) => p.base).sort(), [...WORLD_IDS].sort())
  for (const p of CURATED) { const w = WORLDS[p.base as keyof typeof WORLDS] as World; assert.deepEqual([p.round, p.name], [w.round, w.name]); assert.ok(p.pour && Object.keys(p.colours).length === 4 && Object.keys(p.voice).length > 10, p.name) }
})
for (const id of WORLD_IDS) {
  const w = WORLDS[id] as World
  test(`${w.name} has all its drawings`, () => {
    const d = JSON.parse(text(`icons/${w.icons}.json`))
    assert.deepEqual(Object.keys(d.draw).sort(), ICONS)
    for (const [name, svg] of Object.entries<string>(d.draw)) assert.ok(svg && !/NaN|undefined|<script|href|url\(http/i.test(svg), name)
    const marks = w.marks ?? MARKS[id]
    for (const k of ['min', 'max', 'back', 'shut']) assert.ok(marks?.[k]?.d || marks?.[k]?.f || marks?.[k]?.l, k)
    assert.ok(closed(w.vessel.d), 'its jar')
    for (const look of ['light', 'dark']) assert.ok(existsSync(new URL(`pictures/${id === 'eink' ? 'e-ink' : id}-${look}.webp`, home)), `a picture, ${look}`)
  })
  test(`${w.name}’s sheet keeps to itself`, () => {
    const sheets = readdirSync(home).filter((f) => f === `${id}.css` || f === `${id}.art.css`)
    assert.ok(sheets.includes(`${id}.css`))
    for (const f of sheets) {
      const css = text(f)
      for (const on of tops(css)) assert.match(on, new RegExp(`^(@import |@(keyframes|property|container|counter-style) -*${id}-|@(media|supports|container)|(:root)?\\[data-look='${id}'\\]|:root\\[data-look='${id}'\\])`), `${f}: ${on.slice(0, 90)}`)
      // The build turns the first of these into nothing at all, and the page may not fetch the second.
      assert.doesNotMatch(css, /border-image:\s*none/, f); assert.doesNotMatch(css, /url\(\s*['"]?(https?:)?\/\//, f)
    }
  })
}

const logos: [string, LogoArt][] = [...Object.entries(LOGOS), ...await Promise.all(WORLD_IDS.map(async (id): Promise<[string, LogoArt]> => [id, (await import(`../src/look/worlds/${id}.logo.ts`)).default]))]
test('every style draws the whole name, and a D that the liquid can rise in', () => {
  const drawn = new Set<string>()
  for (const [id, l] of logos) {
    const [w, h] = l.box
    assert.ok(w > 20 && h > 20 && w / h > 0.5 && w / h < 1.4, `${id}: the D is ${w} x ${h}`)
    assert.ok(l.wide / h > 2.4 && l.wide / h < 6, `${id}: the name is ${(l.wide / h).toFixed(1)} times as wide as it’s high`)
    assert.ok(closed(l.inside), `${id}: where its liquid is`)
    for (const svg of [l.front, l.letters, l.back ?? '', l.tile ?? '']) { assert.doesNotMatch(svg, /NaN|undefined|<script|<text|<image|<foreignObject|https?:|on\w+=/i, id); assert.ok(svg.length < 60_000, `${id}: ${svg.length} characters`) }
    // What's named in a drawing has to say whose it is: the name is on the page more than once.
    for (const [, name] of (l.front + l.letters + (l.back ?? '') + (l.tile ?? '')).matchAll(/ id="([^"]*)"/g)) assert.ok(name.includes('{id}'), `${id}: ${name}`)
    assert.ok(!drawn.has(l.letters), `${id} has another style’s letters`)
    drawn.add(l.letters)
    if ((l.wave?.high ?? 36) > 0) {
      const wb = waveBox(l), long = l.wave?.long ?? 400
      assert.ok(wb.pad >= long, `${id}: wave pad ${wb.pad} < wavelength ${long}`)
    }
  }
})

/** Every class an element in this markup can have. */
function classes(markup: string) {
  const all = new Set<string>()
  for (const [, plain, sum, , direct] of markup.matchAll(/class="([^"]*)"|class=\{((\[|\{).*?[\]}])\}|class:([\w-]+)/g)) {
    if (direct) all.add(direct)
    for (const word of (plain ?? '').replace(/\{[^}]*\}/g, ' ').split(/\s+/)) all.add(word)
    for (const [, name] of (sum ?? '').matchAll(/[{,]\s*([a-z][\w-]*)(?=\s*[:,}])/g)) all.add(name)
    for (const [, words] of (sum ?? '').matchAll(/'([^']*)'/g)) for (const word of words.split(/\s+/)) all.add(word)
  }
  all.delete('')
  return all
}
// The styles draw the bar with the tools by its class names. A page with the same name would be drawn, moved or hidden with it, as the editor's track names once were.
test('no page shares a class name with the bar the tools are on', () => {
  const src = new URL('../src/', import.meta.url), file = (name: string) => readFileSync(new URL(name, src), 'utf8')
  const app = file('App.svelte'), bar = classes(app.slice(app.indexOf('<button data-tool='), app.indexOf('</nav>')) + file('lib/Keys.svelte').split('<style>')[0])
  // These mean the same thing wherever they are.
  const everywhere = new Set(['btn', 'glide', 'fill', 'here', 'num', 'clip', 'live', 'on', 'caps', 'sign', 'lg', 'new'])
  assert.ok(['tray', 'files', 'group', 'head', 'scroll', 'seek', 'last', 'handy', 'own'].every((name) => bar.has(name)), [...bar].join(' '))
  const clashes = readdirSync(src, { recursive: true, encoding: 'utf8' }).map((f) => f.replaceAll('\\', '/')).filter((f) => f.endsWith('.svelte') && f !== 'App.svelte' && f !== 'lib/Keys.svelte' && !f.startsWith('look/'))
    .flatMap((f) => [...classes(file(f).split('<style>')[0])].filter((c) => bar.has(c) && !everywhere.has(c)).map((c) => `${f}: ${c}`))
  assert.deepEqual(clashes, [])
})
