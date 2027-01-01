import assert from 'node:assert/strict'
import { test } from 'node:test'
import { Shelf, turns } from '../src/lib/shelf.ts'

const settled = () => new Promise((r) => setTimeout(r))

test('what is on screen is never thrown away', async () => {
  const freed: string[] = []
  const s = new Shelf<string>(2, (x) => freed.push(x))
  const held = s.take('a', async () => 'a')
  for (const k of ['b', 'c', 'd']) s.take(k, async () => k).done()
  await settled()
  assert.deepEqual(freed, ['b', 'c'])
  assert.equal(s.size, 2)
  held.done()
  held.done() // twice does nothing
  s.take('e', async () => 'e').done()
  await settled()
  assert.deepEqual(freed, ['b', 'c', 'a'])
})
test('the one used last stays longest', async () => {
  const freed: string[] = []
  const s = new Shelf<string>(2, (x) => freed.push(x))
  for (const k of ['a', 'b', 'a', 'c']) s.take(k, async () => k).done()
  await settled()
  assert.deepEqual(freed, ['b'])
})
test('a failure is tried again', async () => {
  const s = new Shelf<string>(5, () => {})
  let n = 0
  const go = () => s.take('a', async () => { if (!n++) throw new Error('offline'); return 'made' }).made
  await assert.rejects(go())
  assert.equal(await go(), 'made')
  assert.equal(await go(), 'made')
  assert.equal(n, 2)
})
test('out of date pictures are made anew, and freed once nobody shows them', async () => {
  const freed: string[] = []
  const s = new Shelf<string>(5, (x) => freed.push(x))
  const old = s.take('a', async () => 'old')
  s.forget((k) => k === 'a')
  await settled()
  assert.deepEqual(freed, [])
  const now = s.take('a', async () => 'new')
  assert.equal(await now.made, 'new')
  old.done()
  await settled()
  assert.deepEqual(freed, ['old'])
  assert.equal(s.size, 1)
})
test('a few at a time, the newest first', async () => {
  const began: number[] = []
  const inTurn = turns(1)
  await Promise.all([1, 2, 3].map((n) => inTurn(async () => { began.push(n); await settled() })))
  assert.deepEqual(began, [1, 3, 2])
})
