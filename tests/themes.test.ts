import assert from 'node:assert/strict'
import { test } from 'node:test'
import { contrast } from '../src/look/colour.ts'
import { palette, faults, WORN, type Frame, type Tone } from '../src/look/palette.ts'
import { BLENDS, COLOURED, FOR_OLED, QUIET, RETIRED, THEMES, type ThemeId } from '../src/look/themes.ts'
import type { Pack } from '../src/look/pack.ts'
import { own, Sheet } from './css.ts'
import { isWorld } from '../src/look/worlds/worlds.ts'
import { CURATED } from './tools/packs.ts'

const TONES: Tone[] = ['light', 'slate', 'dark', 'oled'], FRAMES: Frame[] = ['quiet', 'tinted', 'deep']

test('every theme can be read in every mode', () => {
  for (const id of Object.keys(THEMES) as ThemeId[]) for (const tone of TONES) for (const frame of FRAMES) for (const more of [false, true]) {
    assert.deepEqual(faults(palette(THEMES[id], tone, { frame, more }), more), [], `${id} ${tone} ${frame}${more ? ' with more contrast' : ''}`)
  }
})
test('so can any accent someone picks', () => {
  let n = 7
  const dice = () => (n = (n * 16807) % 2147483647) / 2147483647
  for (let i = 0; i < 1500; i++) {
    const accent = `#${Math.floor(dice() * 0xffffff).toString(16).padStart(6, '0')}`, ids = Object.keys(THEMES) as ThemeId[]
    const id = ids[Math.floor(dice() * ids.length)], tone = TONES[i % 4]
    assert.deepEqual(faults(palette(THEMES[id], tone, { accent })), [], `${accent} on ${id} ${tone}`)
  }
})
test('every theme is offered once, and retired ones lead somewhere', () => {
  assert.deepEqual([...QUIET, ...COLOURED, ...BLENDS, ...FOR_OLED].sort(), Object.keys(THEMES).sort())
  for (const r of Object.values(RETIRED)) assert.ok(r.theme in THEMES)
})

// What the looks make of those colours, read from the stylesheets themselves. Colours are worked out as a browser does, so this is what's on screen.
const LOOKS = ['glass', 'plain', 'paper', 'deck', 'clay', 'pixel', 'glow']
const APP = own('App.svelte'), KEYS = own('lib/Keys.svelte')
const worst = (front: string[], back: string[]) => Math.min(...front.flatMap((f) => back.map((b) => contrast(f, b))))

/** Everything in one look, mode and theme that's harder to see than it should be. */
function unseen(look: string, tone: Tone, id: ThemeId, more: boolean, pack?: Pack) {
  const theme = THEMES[id], p = palette(theme, tone, { frame: 'deep', more, accent: pack?.pour, own: pack?.colours[tone] }), [h, h2, c] = theme.frame
  const css = new Sheet({ look, tone, mode: tone === 'light' ? 'light' : 'dark' }, { ...Object.fromEntries(WORN.map((k) => [`--${k}`, p[k]])), '--h': `${h}`, '--h2': `${h2}`, '--c': `${c / 0.066}`, '--gloss': 'none' })
  const wrong: string[] = []
  const want = (what: string, ratio: number, front: string[], back: string[]) => { const got = worst(front, back); if (got < ratio) wrong.push(`${what}: ${got.toFixed(2)}, needs ${ratio}`) }
  /** A colour written in a sheet, on each of these. */
  const ink = (colour: string, back: string[]) => back.map((b) => css.on(colour, b))
  const text = (what: string, ratio: number, colour: string, back: string[]) => back.forEach((b) => want(what, ratio, ink(colour, [b]), [b]))
  const page = [p.bg, p.surface]

  // ---- the sidebar, lit corners and all. A world draws its own, and that's measured on photographs of it
  if (!isWorld(look)) {
    const nav = look === 'glass' && tone === 'oled' ? ['#000000'] : css.over(css.get('nav', /^background$/, APP)!, [p.bg])
    const face = (state: string, on: string[]) => css.over(css.get(`nav .tray button${state}`, /^background$/) ?? css.get(`nav button${state}`, /^background$/, APP)!, on)
    const slot = css.over(css.get('.tray', /^background$/, APP)!, nav)
    text('a tool', 4.5, 'var(--on-glass-soft)', face('', slot))
    text('a tool under the mouse', 4.5, 'var(--on-glass)', face(':hover', slot))
    text('a heading', 4.5, 'var(--on-glass-soft)', slot)
    const studio = css.over(css.get('.studio', /^background$/, APP)!, nav)
    text('clips and record', 4.5, 'var(--on-glass)', face('', studio))
    const hint = css.get('.handy', /^color$/, KEYS)!, cap = tone === 'oled' ? ['#17181b'] : css.over(css.get('kbd', /^background$/, KEYS)!, studio)
    text('a shortcut that’s off', 4.5, hint, studio)
    text('a shortcut', 4.5, hint, nav)
    text('its keys', 4.5, 'var(--on-glass)', cap)
    for (const k of ['save', 'flag']) text(`its ${k} icon`, 3, css.get(`button :global(.${k})`, /^color$/, KEYS)!, studio)
    text('the record dot in its ring', 3, css.get('button :global(.rec)', /^color$/, KEYS)!, css.over(css.get('button :global(.rec)', /^stroke$/, KEYS)!, studio))
    // In Plain and Deck the accent is only a mark beside the name, and the last layer is what's behind it.
    const mark = look === 'plain' || look === 'deck', fill = css.get('nav::before', /^background$/, APP) ?? 'var(--pour)'
    text('the tool that’s open', 4.5, css.get('nav .tray button.here', /^color$/) ?? css.get('nav button.here', /^color$/, APP)!, css.over(mark ? fill.slice(fill.lastIndexOf('color-mix')) : fill, slot))
    if (look === 'glow') text('its outline', 3, /(var\(--[\w-]+\))/.exec(css.get('nav::before', /^box-shadow$/)!)![1], slot)
  }

  // ---- buttons and switches
  const border = (on: string) => /((var|color-mix|oklch)\([^]*\))$/.exec(css.get(on, /^border(-color)?$/)!)![1]
  for (const on of ['.btn', 'select']) text(`the edge of ${on}`, 3, border(on), page)
  const ring = /inset 0 0 0 [\d.]+px (var\(--\w+\))$/.exec(css.get('.switch', /^box-shadow$/)!)?.[1], off = css.over(css.get('.switch', /^background$/)!, page)
  if (ring) text('a switch that’s off', 3, ring, page)
  else text('a switch that’s off', 3, css.get('.switch', /^background$/)!, page)
  text('its knob', 3, css.get('.switch::after', /^background$/)!, off)
  text('a button that can’t be used', 4.5, css.get('.btn:disabled', /^color$/)!, css.over(css.get('.btn:disabled', /^background$/)!, page))
  text('a bare one', 4.5, css.get('.btn:disabled', /^color$/)!, page)
  text('a picture on one', 3, css.get('.btn.icon:disabled', /^color$/)!, page)
  text('the keyboard’s ring', 3, 'var(--focus)', page)
  // The window's own buttons, while another window is in front.
  text('the window’s buttons', 3, 'var(--soft)', page)
  return wrong
}
for (const more of [false, true]) test(`every look can be read in every mode and theme${more ? ', with more contrast too' : ''}`, () => {
  const wrong: string[] = []
  for (const look of LOOKS) for (const tone of TONES) for (const id of Object.keys(THEMES) as ThemeId[]) wrong.push(...unseen(look, tone, id, more).map((w) => `${look} ${tone} ${id}: ${w}`))
  assert.deepEqual(wrong, [])
})
for (const pack of CURATED) test(`${pack.name} can be read in every mode and theme, in the look it changes`, () => {
  const wrong: string[] = []
  for (const more of [false, true]) for (const tone of TONES) for (const id of Object.keys(THEMES) as ThemeId[]) wrong.push(...unseen(pack.base, tone, id, more, pack).map((w) => `${tone} ${id}: ${w}`))
  assert.deepEqual([...new Set(wrong)], [])
})
