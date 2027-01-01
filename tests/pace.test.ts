import assert from 'node:assert/strict'
import { test } from 'node:test'
import { nudge, snapTo, tiles } from '../src/edit/pace.ts'

test('sound keeps its own speed unless it is really off', () => {
  for (const off of [0, 0.02, -0.04]) assert.equal(nudge(off, 1, true), 1)
  assert.ok(nudge(0.06, 1, true) < 1 && nudge(-0.06, 1, true) > 1)
  assert.ok(nudge(0.03, 0.99, true) < 1, 'once it has begun it goes on until it is right')
  assert.equal(nudge(0.01, 0.99, true), 1)
  for (const off of [-1, -0.1, 0.1, 1]) assert.ok(Math.abs(nudge(off, 1, true) - 1) <= 0.01 + 1e-9, 'never enough to hear')
})
test('scrolling a little draws nothing new', () => {
  const seen = new Set(Array.from({ length: 100 }, (_, i) => tiles([1000 + i, 1900 + i], 50_000).join()))
  assert.ok(seen.size <= 3, [...seen].join(' | '))
  for (let i = 0; i < 3000; i += 37) { const [a, b] = tiles([i, i + 800], 2500); assert.ok(a <= Math.min(2500, i) && b >= Math.min(2500, i + 800) && a >= 0 && b <= 2500) }
  assert.deepEqual(tiles([-900, -300], 500), [0, 0])
})
test('things catch on the nearest edge within reach', () => {
  assert.equal(snapTo(5.1, [0, 5, 5.15], 0.2), 5.15)
  assert.equal(snapTo(5.5, [0, 5], 0.2), 5.5)
})
