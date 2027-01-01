import assert from 'node:assert/strict'
import { test } from 'node:test'
import { back, tones } from '../src/photo/tone.ts'

test('the preview is as light as the saved photo', () => {
  // The same numbers as light_changes_as_the_preview_says in photos.rs.
  const at = (exposure: number, brightness: number, contrast: number, v: number) => tones({ exposure, brightness, contrast })[v]
  assert.deepEqual([at(0, 0, 0, 77), at(1, 0, 0, 100), at(-1, 0, 0, 100), at(0, 50, 0, 100), at(0, 0, 50, 100), at(0, 0, -50, 100), at(0.5, -20, 30, 180)], [77, 138, 71, 151, 79, 111, 218])
  assert.deepEqual([...tones({ exposure: 0, brightness: 0, contrast: 0 })], Array.from({ length: 256 }, (_, i) => i))
})
test('the brush lands on the same spot however the photo is turned', () => {
  // The way the photo is drawn: mirrored first, then turned clockwise.
  const show = ([u, v]: [number, number], flip: boolean, turn: number) => { let [x, y] = [flip ? 1 - u : u, v]; for (let i = 0; i < turn; i++) [x, y] = [1 - y, x]; return [x, y] as [number, number] }
  for (const flip of [false, true]) for (const turn of [0, 1, 2, 3]) {
    const [u, v] = back(show([0.2, 0.7], flip, turn), flip, turn)
    assert.ok(Math.abs(u - 0.2) < 1e-9 && Math.abs(v - 0.7) < 1e-9, `${flip} ${turn}: ${u} ${v}`)
  }
})
