// A style that comes in has to end up covering the whole window, or its last frame would jump.
import assert from 'node:assert/strict'
import test from 'node:test'
import { comesIn } from '../src/look/entrances.ts'
import type { LookId } from '../src/look/looks.ts'
import { WORLD_IDS } from '../src/look/worlds/worlds.ts'

const ALL = ['glass', 'plain', 'paper', 'deck', 'clay', 'pixel', 'glow', ...WORLD_IDS] as LookId[]
const numbers = (s: string) => (s.match(/-?[\d.]+/g) ?? []).map(Number)
/** Whether a point is inside an outline, by counting how many of its sides are crossed on the way out. */
function within(outline: string, x: number, y: number) {
  const n = numbers(outline), p = Array.from({ length: n.length / 2 }, (_, i) => [n[i * 2], n[i * 2 + 1]])
  let odd = false
  for (let i = 0, j = p.length - 1; i < p.length; j = i++) if (p[i][1] > y !== p[j][1] > y && x < ((p[j][0] - p[i][0]) * (y - p[i][1])) / (p[j][1] - p[i][1]) + p[i][0]) odd = !odd
  return odd
}

test('every style covers the window by the end, wherever it was picked and whatever the window’s size', () => {
  for (const look of ALL) for (const [w, h] of [[1180, 780], [520, 440], [3440, 1440], [700, 1300]]) for (const [x, y] of [[0, 0], [w, h], [w * 0.6, h * 0.5]]) {
    const { steps } = comesIn(look, { x, y, w, h }), end = steps.at(-1)!
    if (end.startsWith('inset')) { assert.ok(numbers(end).every((v) => v === 0), `${look}: ${end}`); continue }
    const corners = [[1, 1], [w - 1, 1], [1, h - 1], [w - 1, h - 1]]
    if (end.startsWith('circle')) { const r = numbers(end)[0], [cx, cy] = end.includes('50%') ? [w / 2, h / 2] : [x, y]; assert.ok(corners.every(([a, b]) => Math.hypot(a - cx, b - cy) <= r + 1), look); continue }
    for (const [a, b] of corners) assert.ok(within(end, a, b), `${look} leaves a corner at ${a}, ${b} of ${w} x ${h}`)
  }
})
test('each step can turn into the next', () => {
  for (const look of ALL) { const { steps, ms } = comesIn(look, { x: 300, y: 200, w: 1180, h: 780 }); assert.ok(steps.length > 1 && ms <= 700, look); assert.equal(new Set(steps.map((s) => numbers(s).length + s.split('(')[0])).size, 1, look) }
})
