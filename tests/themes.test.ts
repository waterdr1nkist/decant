import assert from 'node:assert/strict'
import { test } from 'node:test'
import { palette, faults, type Frame, type Tone } from '../src/look/palette.ts'
import { BLENDS, COLOURED, FOR_OLED, QUIET, RETIRED, THEMES, type ThemeId } from '../src/look/themes.ts'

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
