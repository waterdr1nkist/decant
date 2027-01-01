import assert from 'node:assert/strict'
import { test } from 'node:test'
import { columns, inSight, place, type Sizes } from '../src/clips/grid.ts'

const S: Sizes = { columns: 4, row: 200, gap: 14, head: 40, foot: 24 }
const mounted = (all: [number, number][]) => all.reduce((n, [a, b]) => n + b - a, 0)

test('groups follow one another, and an unfinished row is as tall as a full one', () => {
  assert.deepEqual(place([{ count: 9, titled: true }, { count: 1, titled: true }], S), [{ at: 40, tall: 628, count: 9 }, { at: 732, tall: 200, count: 1 }])
  assert.deepEqual(place([{ count: 4, titled: false }], S), [{ at: 0, tall: 200, count: 4 }])
  assert.equal(place([{ count: 0, titled: false }], S)[0].tall, 0)
})
test('everything that is in sight is there, wherever it is scrolled to', () => {
  const groups = place([{ count: 300, titled: true }, { count: 7, titled: true }, { count: 900, titled: true }], S), end = groups[2].at + groups[2].tall
  for (let top = 0; top < end; top += 97) {
    const all = inSight(groups, S, top, top + 900)
    groups.forEach((g, i) => {
      for (let n = 0; n < g.count; n += S.columns) {
        const y = g.at + (n / S.columns) * (S.row + S.gap), seen = y < top + 900 && y + S.row > top
        if (seen) assert.ok(all[i][0] <= n && all[i][1] >= Math.min(g.count, n + S.columns), `row ${n} of ${i} at ${top}`)
      }
    })
  }
})
test('a library of thousands keeps no more than 80 cards', () => {
  for (const [wide, tall] of [[1000, 700], [1900, 1000], [2500, 1100]]) {
    const s = { ...S, columns: columns(wide, 250, 14) }, groups = place([{ count: 2500, titled: true }, { count: 2500, titled: true }], s), end = groups[1].at + groups[1].tall
    for (let top = 0; top < end; top += 331) assert.ok(mounted(inSight(groups, s, top, top + tall)) <= 80 + 2 * s.columns, `${wide} ${top}`)
  }
})
test('with more than 80 in sight they are all shown', () => {
  const s = { ...S, columns: 12, row: 90 }, groups = place([{ count: 1000, titled: false }], s)
  assert.ok(mounted(inSight(groups, s, 0, 1400)) >= 12 * Math.floor(1400 / 104))
})
test('groups that are far away have none', () => {
  const groups = place([{ count: 400, titled: true }, { count: 400, titled: true }], S)
  assert.deepEqual(inSight(groups, S, 0, 600)[1], [0, 0])
  assert.deepEqual(inSight(groups, S, groups[1].at + 5000, groups[1].at + 5600)[0], [0, 0])
})
test('columns are counted as the page counts them', () => {
  assert.equal(columns(1000, 240, 14), 3)
  assert.equal(columns(1002, 240, 14), 4)
  assert.equal(columns(180, 240, 14), 1)
})
