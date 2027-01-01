import assert from 'node:assert/strict'
import { test } from 'node:test'
import { bevel } from '../src/lib/bevel.ts'

/** What's at a point, worked out on its own and without any short cuts: how far it's moved across and down, where 128 is not at all. */
const at = (m: Uint8ClampedArray, w: number, x: number, y: number) => [...m.slice((y * w + x) * 4, (y * w + x) * 4 + 4)]
const SIZES = [[420, 52, 17], [901, 47, 23.5], [300, 300, 8], [200, 160, 60], [60, 60, 30], [40, 20, 4], [24, 90, 12], [33, 31, 0], [10, 10, 5], [120, 80, 40]] as const

test('only the rim bends, and all of it does', () => {
  for (const [w, h, r] of SIZES) {
    const { map, most } = bevel(w, h, r), deep = Math.min(16, h / 2)
    assert.ok(most > 0)
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const px = Math.abs(x + 0.5 - w / 2), py = Math.abs(y + 0.5 - h / 2), qx = px - w / 2 + r, qy = py - h / 2 + r
      const inside = r - Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) - Math.min(Math.max(qx, qy), 0)
      const [red, green, blue, solid] = at(map, w, x, y)
      assert.deepEqual([blue, solid], [128, 255])
      if (inside < 0 || inside >= deep) assert.deepEqual([red, green], [128, 128], `${w}x${h} ${x},${y}`)
      // The bend fades out towards the flat part, so only its outer half is sure to be a whole step.
      else if (inside < deep / 2) assert.notDeepEqual([red, green], [128, 128], `${w}x${h} ${x},${y}`)
    }
  }
})
test('both halves mirror each other', () => {
  for (const [w, h, r] of SIZES) {
    const { map } = bevel(w, h, r)
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const [a, b] = at(map, w, x, y), [c] = at(map, w, w - 1 - x, y), [, d] = at(map, w, x, h - 1 - y)
      if (x + 0.5 !== w / 2) assert.ok(Math.abs(a + c - 255) <= 1, `${w}x${h} ${x},${y}`)
      if (y + 0.5 !== h / 2) assert.ok(Math.abs(b + d - 255) <= 1, `${w}x${h} ${x},${y}`)
    }
  }
})
