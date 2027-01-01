import assert from 'node:assert/strict'
import { test } from 'node:test'
import { grown, named, pagesIn } from '../src/pdf/pages.ts'

test('a page keeps its number while it changes and moves', () => {
  const keys = (...k: number[]) => k.map((key) => ({ key }))
  const a = named([], keys(1, 2, 3))
  assert.equal(new Set(a.map((p) => p.id)).size, 3)
  const ids = a.map((p) => p.id)
  const edited = named(a, keys(1, 9, 3))
  assert.deepEqual(edited.map((p) => p.id), ids, 'the second page changed')
  const moved = named(edited, keys(9, 3, 1))
  assert.deepEqual(moved.map((p) => p.id), [ids[1], ids[2], ids[0]])
  const fewer = named(moved, keys(9, 1))
  assert.deepEqual(fewer.map((p) => p.id), [ids[1], ids[0]])
  const more = named(fewer, keys(9, 20, 1))
  assert.deepEqual([more[0].id, more[2].id], [ids[1], ids[0]])
  assert.ok(!ids.includes(more[1].id), 'a page that was added is new')
})

test('page ranges', () => {
  assert.deepEqual(pagesIn('1-3, 8', 10), [0, 1, 2, 7])
  assert.deepEqual(pagesIn('9-', 10), [8, 9])
  assert.deepEqual(pagesIn(' 2 – 4 ,3, 1', 10), [1, 2, 3, 0])
  assert.deepEqual(pagesIn('3 5 7', 10), [2, 4, 6])
  for (const bad of ['', ' , ', '0', '11', '5-3', 'a', '1-2-3', '-4', '1.5']) assert.equal(pagesIn(bad, 10), null, bad)
})

test('a corner goes by both directions', () => {
  assert.equal(grown([100, 50], [0, 0]), 1)
  assert.equal(grown([100, 50], [100, 50]), 2)
  assert.ok(grown([100, 50], [0, 50]) > 1.15, 'straight down counts too')
  assert.ok(grown([100, 50], [-40, 0]) < 0.75)
  assert.equal(grown([100, 50], [-500, -500]), 0.05)
})
