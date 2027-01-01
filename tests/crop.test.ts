import assert from 'node:assert/strict'
import { test } from 'node:test'
import { boxFor, LEAST, onItsSide, pull, ratioOf, slide, SHAPES, type Shape } from '../src/lib/crop.ts'

const near = (a: number, b: number) => assert.ok(Math.abs(a - b) < 1e-9, `${a} is not ${b}`)

test('a shape stays locked when the picture is turned', () => {
  assert.equal(onItsSide('4:5'), '5:4')
  assert.equal(onItsSide('16:9'), '9:16')
  assert.equal(onItsSide('1:1'), '1:1')
  assert.equal(onItsSide('free'), 'free')
  for (const s of Object.keys(SHAPES) as Shape[]) if (ratioOf(s)) {
    assert.equal(onItsSide(onItsSide(s)), s, `${s} comes back after two turns`)
    near(ratioOf(s)! * ratioOf(onItsSide(s))!, 1)
  }
})
test('a turned crop has the turned shape', () => {
  // A 4:5 box on a 3000 by 2000 photo, and the same box after a quarter turn, as bench.svelte.ts does it.
  const c = boxFor('4:5', 3000, 2000, null)!, r = { x: 1 - c.y - c.h, y: c.x, w: c.h, h: c.w }
  near((r.w * 2000) / (r.h * 3000), ratioOf(onItsSide('4:5'))!)
})
test('an edge moves alone, and what is opposite stays', () => {
  const f = { x: 0.2, y: 0.3, w: 0.4, h: 0.4 }
  const e = pull(f, 1, 0, 0.1, 0.5)
  near(e.x, 0.2); near(e.w, 0.5); near(e.y, 0.3); near(e.h, 0.4)
  const n = pull(f, 0, -1, 0.5, -0.1)
  near(n.y, 0.2); near(n.y + n.h, 0.7); near(n.w, 0.4)
})
test('an edge of a fixed shape grows both ways from the middle', () => {
  const f = { x: 0.3, y: 0.3, w: 0.4, h: 0.4 }, r = pull(f, 1, 0, 0.1, 0, 1)
  near(r.x, 0.3); near(r.w, 0.5); near(r.h, 0.5); near(r.y + r.h / 2, 0.5)
})
test('it never leaves the picture, gets too small or loses its shape', () => {
  const boxes = [{ x: 0, y: 0, w: 1, h: 1 }, { x: 0.92, y: 0.92, w: 0.08, h: 0.08 }, { x: 0, y: 0.5, w: 0.3, h: 0.2 }, { x: 0.97, y: 0.1, w: 0.03, h: 0.5 }]
  for (const f of boxes) for (const dx of [-1, 0, 1]) for (const dy of [-1, 0, 1]) for (const m of [-3, -0.05, 0, 0.05, 3]) for (const k of [null, 0.5, 1, 1.7]) {
    if (!dx && !dy) continue
    const r = pull(f, dx, dy, m, -m, k), say = JSON.stringify({ f, dx, dy, m, k, r })
    assert.ok(r.x >= 0 && r.y >= 0 && r.x + r.w <= 1 + 1e-9 && r.y + r.h <= 1 + 1e-9, say)
    assert.ok(r.w > 0 && r.h > 0, say)
    if (k) near(r.w / r.h, k)
    else { if (dx) assert.ok(r.w >= Math.min(LEAST, f.w) - 1e-9, say); if (dy) assert.ok(r.h >= Math.min(LEAST, f.h) - 1e-9, say) }
  }
  assert.deepEqual(slide({ x: 0.5, y: 0.5, w: 0.5, h: 0.5 }, 1, -1), { x: 0.5, y: 0, w: 0.5, h: 0.5 })
})
