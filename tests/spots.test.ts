import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { Area } from '../src/lib/api.ts'
import { cover, erasures, flick, hideAll, plain, showAll, shown, tag, type Hidden } from '../src/photo/spots.ts'
import { back } from '../src/photo/tone.ts'

/** Whether the brush gets to a place, the way hide() in photos.rs works it out. */
function hit(s: { points: [number, number][]; size: number }, x: number, y: number, w: number, h: number) {
  const r = (Math.min(1, s.size) * Math.min(w, h)) / 2 + 0.01
  return s.points.some(([ax, ay], i) => {
    const [bx, by] = s.points[i + 1] ?? [ax, ay], dx = (bx - ax) * w, dy = (by - ay) * h, px = x - ax * w, py = y - ay * h
    const k = Math.max(0, Math.min(1, (px * dx + py * dy) / Math.max(1e-9, dx * dx + dy * dy)))
    return Math.hypot(px - k * dx, py - k * dy) <= r
  })
}
test('all of a box is covered, corners too, whatever its shape', () => {
  const boxes: [Area, number, number][] = [
    [{ x: 0.1, y: 0.2, w: 0.1, h: 0.2 }, 4000, 3000], [{ x: 0.05, y: 0.5, w: 0.9, h: 0.02 }, 1920, 1080], [{ x: 0.5, y: 0.1, w: 0.01, h: 0.8 }, 800, 1600],
    [{ x: 0, y: 0, w: 1, h: 1 }, 3000, 2000], [{ x: 0.2, y: 0, w: 0.6, h: 1 }, 1000, 1000], [{ x: 0, y: 0, w: 1, h: 0.9 }, 500, 2000], [{ x: 0.3, y: 0.3, w: 0.001, h: 0.001 }, 4000, 3000],
  ]
  for (const [a, w, h] of boxes) {
    const s = cover(a, w, h, false)
    assert.ok(s.size > 0 && s.size <= 1, JSON.stringify(a))
    for (let i = 0; i <= 20; i++) for (let j = 0; j <= 20; j++) assert.ok(hit(s, (a.x + (a.w * i) / 20) * w, (a.y + (a.h * j) / 20) * h, w, h), `${JSON.stringify(a)} ${i} ${j}`)
  }
  // And not much more than that: a line of text leaves the one under it alone.
  const line = cover({ x: 0.1, y: 0.5, w: 0.5, h: 0.03 }, 1000, 1000, false)
  assert.ok(!hit(line, 300, 545, 1000, 1000) && !hit(line, 80, 515, 1000, 1000))
})
test('a page of text only needs a few widths of brush', () => {
  const sizes = Array.from({ length: 100 }, (_, i) => cover({ x: 0.1, y: i / 100, w: 0.5, h: 0.008 + (i % 10) * 0.0002 }, 2000, 3000, true).size)
  assert.ok(new Set(sizes).size <= 3)
})
const A: Area[] = [{ x: 0.1, y: 0.1, w: 0.2, h: 0.2 }, { x: 0.6, y: 0.1, w: 0.05, h: 0.05 }, { x: 0.3, y: 0.7, w: 0.1, h: 0.1 }]
const painted: Hidden = { points: [[0.5, 0.5]], size: 0.1, pixels: true }
test('one that was found is switched off and on by itself', () => {
  const all = hideAll([painted], 'faces', A, 1000, 800, false), ids = (h: readonly Hidden[]) => h.map((s) => s.spot).sort()
  assert.deepEqual(ids(all), ['faces 0', 'faces 1', 'faces 2', undefined])
  const less = flick(all, 'faces', 1, A[1], 1000, 800, false)
  assert.deepEqual(ids(less), ['faces 0', 'faces 2', undefined])
  assert.deepEqual(ids(flick(less, 'faces', 1, A[1], 1000, 800, false)), ids(all))
  // Faces and text don't get in each other's way, and what was painted by hand stays.
  const both = hideAll(all, 'text', A.slice(0, 1), 1000, 800, true)
  assert.deepEqual(ids(showAll(both, 'faces')), [tag('text', 0), undefined])
  assert.equal(hideAll(both, 'faces', A, 1000, 800, false).length, both.length, 'hiding all of them again adds nothing')
  assert.equal(all[0], painted)
})
test('the engine only gets what it knows', () => {
  for (const s of plain(hideAll([painted], 'faces', A, 1000, 800, false))) assert.deepEqual(Object.keys(s), ['points', 'size', 'pixels'])
  // Only a stroke of the eraser says so, and never what it was found by.
  assert.deepEqual(plain([{ ...painted, erase: 'ai', spot: 'x' }, painted]).map((s) => s.erase), ['ai', undefined])
})
test('what was erased is worked out in turn, without what’s hidden', () => {
  const a: Hidden = { ...painted, erase: 'ai' }, b: Hidden = { ...painted, erase: 'basic' }, hide = [painted, a, { ...painted }, b]
  assert.deepEqual(erasures(hide), [a, b])
  // By which one it is, not by what it's like: two can be the same.
  assert.equal(erasures(hide)[0], a)
  assert.deepEqual(erasures(hide, a), [a])
  assert.deepEqual(erasures(hide, b), [a, b])
  // Hiding and showing faces leaves every stroke of the eraser the one it was.
  const more = hideAll(hide, 'faces', A, 1000, 800, false)
  assert.ok([a, b].every((s, i) => erasures(more)[i] === s && erasures(showAll(more, 'faces'))[i] === s))
})
test('boxes are where the photo is, however it’s turned', () => {
  const a = { x: 0.1, y: 0.2, w: 0.3, h: 0.1 }
  for (const flip of [false, true]) for (let turn = 0; turn < 4; turn++) {
    const s = shown(a, flip, turn)
    // Every corner of it on screen leads back to a corner in the photo.
    for (const [x, y] of [[s.x, s.y], [s.x + s.w, s.y + s.h]] as [number, number][]) {
      const [u, v] = back([x, y], flip, turn)
      assert.ok([a.x, a.x + a.w].some((q) => Math.abs(q - u) < 1e-9) && [a.y, a.y + a.h].some((q) => Math.abs(q - v) < 1e-9), `${flip} ${turn}`)
    }
  }
})
