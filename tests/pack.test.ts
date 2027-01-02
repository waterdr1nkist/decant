// Style packs come from anybody, so most of what's here is what a pack can't do.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { contrast } from '../src/look/colour.ts'
import { dim, outline, readPack, sheet, TONES, voiceOf, type Raw } from '../src/look/pack.ts'
import { palette } from '../src/look/palette.ts'
import { THEMES, type ThemeId } from '../src/look/themes.ts'
import { CURATED, IDS, raw } from './tools/packs.ts'

const MANIFEST = { format: 1, id: 'mine', name: 'Mine' }
const make = (text: Record<string, string> = {}, more: object = {}): Raw => ({ id: 'mine', own: false, installed: false, bytes: 1, font: false, text: { 'manifest.json': JSON.stringify({ ...MANIFEST, ...more }), ...text } })
const trouble = (r: Raw) => { const p = readPack(r); return 'trouble' in p ? p.trouble : '' }
const fails = (f: () => unknown, why: RegExp, what: string) => assert.throws(f, (e: Error) => why.test(e.message) || assert.fail(`${what}: ${e.message}`), what)
const svg = (d: string, more = '') => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 48">${more}<path d="${d}"/></svg>`

test('the packs that come with Decant can be put on, and each brings colours and every sound', () => {
  assert.deepEqual(IDS, ['atlas', 'campfire', 'comic', 'deco', 'decord', 'e-ink', 'metro', 'ocean', 'parchment', 'polar', 'sakura', 'stained'])
  for (const p of CURATED) {
    assert.ok(Object.keys(p.colours).length === 4 && Object.keys(p.voice).length > 10, p.name)
    for (const tone of TONES) for (const id of Object.keys(THEMES) as ThemeId[]) { const c = palette(THEMES[id], tone, { frame: 'deep', accent: p.pour, own: p.colours[tone] }); assert.ok(contrast(c.ink, c.bg) >= 4.5 && contrast(c.soft, c.surface) >= 4.5, `${p.name} ${tone} ${id}`) }
  }
})
test('a pack with only a manifest is the look it’s based on', () => {
  const p = readPack(make())
  assert.ok(!('trouble' in p))
  assert.deepEqual([p.base, p.round, p.colours, p.voice, p.vessel, p.font], ['glass', 10, {}, {}, null, null])
})
test('a manifest says nothing that isn’t known, and nothing that could be run', () => {
  for (const more of [{ script: 'alert(1)' }, { main: 'index.js' }, { base: 'nope' }, { base: 'constructor' }, { round: 99 }, { round: 1.5 }, { icons: 'mine' }, { page: 'url(x)' }, { pour: 'red' }, { pour: '#fff;x:url(y)' }, { name: '<img src=x>' }, { name: '' }, { name: 'x'.repeat(31) }, { about: 7 }, { id: '../up' }, { name: 'a\u202eb' }, { font: 'https://x' }])
    assert.match(trouble(make({}, more)), /manifest\.json|isn’t a Decant style/, JSON.stringify(more))
  assert.match(trouble(make({}, { format: 3 })), /newer version/)
  // A world came with format 2, so an older Decant says it's too old for it instead of showing something else.
  assert.match(trouble(make({}, { base: 'ocean' })), /manifest\.json/)
  assert.equal(trouble(make({}, { format: 2, base: 'ocean', icons: 'pen' })), '')
  assert.match(trouble({ ...make(), id: 'other' }), /isn’t a Decant style/)
  for (const text of ['', '[]', 'null', '{']) assert.match(trouble({ ...make(), text: { 'manifest.json': text } }), /can’t be read/)
})
test('a style sheet can set colours and motion, and nothing else gets through', () => {
  assert.deepEqual(sheet(':root { --bg: #ABC; /* paper */ --spring: cubic-bezier(.3, 1.4, 0.6, 1) }\n:root[data-tone="dark"] { --bg: #101010; }'), {
    colours: { light: { bg: '#aabbcc' }, slate: { bg: '#aabbcc' }, dark: { bg: '#101010' }, oled: { bg: '#aabbcc' } }, motion: { spring: 'cubic-bezier(0.3, 1.4, 0.6, 1)' },
  })
  const bad = [
    ':root { --bg: url(https://example.com/x.png) }', ':root { --bg: URL("//x") }', ':root { --bg: u\\72l(x) }', '@import "https://example.com/x.css";', '@font-face { src: local(x) }', ':root { --bg: expression(alert(1)) }',
    ':root { background: #fff }', 'body { --bg: #fff }', ':root, body { --bg: #fff }', ':root:has(input[value^="a"]) { --bg: #fff }', ':root[data-tone=dark] nav { --bg: #fff }', ':root { --pour: #fff }', ':root { --bg: var(--ink) }',
    ':root { --bg: red }', ':root { --bg: #fff8 }', ':root { --bg: #fff !important }', ':root { --bg: image-set("x") }', ':root { --spring: cubic-bezier(0, 9, 1, 1) }', ':root { --spring: cubic-bezier(0, 1, 1) }', ':root { --spring: steps(9999, end) }',
    ':root[data-tone=dark] { --spring: ease }', ':root { --bg: #fff', '} :root { --bg: #fff }', ':root { --bg: #fff } <script>alert(1)</script>', ':root { --bg: oklch(0.5 9 20) }', ':root { :root { --bg: #fff } }',
  ]
  for (const css of bad) fails(() => sheet(css), /look\.css/, css)
})
test('a jar is one outline, without scripts, links or pictures', () => {
  assert.equal(outline(`<?xml version="1.0"?><!-- a cup -->\n${svg('M4 4 H36\n V44 H4 Z')}`), 'M4 4 H36 V44 H4 Z')
  const d = 'M4 4H36V44H4Z'
  const bad = [
    svg(d, '<script>alert(1)</script>'), svg(d, '<style>*{fill:url(//x)}</style>'), svg(d, '<image href="https://example.com/x.png"/>'), svg(d, '<a href="javascript:alert(1)"/>'), svg(d, '<foreignObject/>'),
    svg(d).replace('<svg', '<svg onload="alert(1)"'), svg(d).replace('<path', '<path onclick="alert(1)"'), svg(d).replace('<path', '<path style="fill:url(//x)"'), svg(d).replace('0 0 40 48', '0 0 400 480'), svg(d) + svg(d), `<!DOCTYPE svg [<!ENTITY x "y">]>${svg(d)}`,
    svg('M4 4H36V44H4'), svg('M4 4H999V44Z'), svg('M4 4 javascript Z'), svg(''), svg(`M0 0${'h1'.repeat(3000)}Z`), '', d,
  ]
  for (const s of bad) fails(() => outline(s), /vessel\.svg/, s.slice(0, 120))
})
test('sounds are numbers within reason', () => {
  assert.deepEqual(voiceOf('{"press":[["sine",440,0.2,60,{"a":2,"steps":true}]]}'), { press: [['sine', 440, 0.2, 60, { a: 2, steps: true }]] })
  for (const bad of ['{"boom":[]}', '{"__proto__x":[]}', '{"press":"x.mp3"}', '{"press":[["https://x",440,0.2,60]]}', '{"press":[["sine",440,99,60]]}', '{"press":[["sine",440,0.2,999999]]}', '{"press":[["sine",440,0.2,60,{"src":"x"}]]}', '{"press":[["sine",440,0.2,60,{"toString":1}]]}', '{"press":[["sine",null,0.2,60]]}', `{"press":[${Array(17).fill('["sine",440,0.2,60]').join()}]}`, '[]', 'x'])
    fails(() => voiceOf(bad), /voice\.json/, bad.slice(0, 80))
})
test('a pack that would be hard to read isn’t put on, and it says where', () => {
  assert.match(trouble(make({ 'look.css': ':root[data-tone=light] { --bg: #ffffff; --surface: #ffffff; --ink: #bbbbbb }' })), /too hard to read in Light/)
  assert.match(trouble(make({ 'look.css': ':root[data-tone=oled] { --bg: #000000; --surface: #111111; --soft: #444444 }' })), /too hard to read in Onyx/)
  assert.match(trouble(make({ 'look.css': ':root { --nav: #777777; --nav-ink: #808080 }' })), /too hard to read/)
  assert.equal(trouble(make({ 'look.css': ':root[data-tone=light] { --ink: #101010 }' })), '')
  assert.equal(dim({ colours: {}, pour: null }), null)
})
test('the pack in docs/PACKS.md works as it’s written there', () => {
  const doc = readFileSync(new URL('../docs/PACKS.md', import.meta.url), 'utf8'), part = (kind: string, of = 0) => [...doc.matchAll(new RegExp(`\`\`\`${kind}\\r?\\n([^]*?)\`\`\``, 'g'))][of][1]
  const p = readPack({ id: 'night-shift', own: false, installed: false, bytes: 1, font: false, text: { 'manifest.json': part('json'), 'look.css': part('css'), 'vessel.svg': part('svg'), 'voice.json': part('json', 1) } })
  assert.ok(!('trouble' in p), 'trouble' in p ? p.trouble : '')
  assert.equal(p.colours.dark?.bg, '#1d1610')
})
