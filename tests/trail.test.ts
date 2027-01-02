import assert from 'node:assert/strict'
import { test } from 'node:test'
import { Trail, type Place } from '../src/lib/trail.ts'

const at = (view: string, clip: string | null = null): Place => ({ view, clip })
const all = () => true
const walk = (...places: Place[]) => { const t = new Trail<string>(); for (const p of places) t.visit(p); return t }

test('a clip goes back to all clips, then to the page before', () => {
  const t = walk(at('convert'), at('clips'), at('clips', 'a'))
  assert.deepEqual([t.back(all), t.back(all), t.back(all)], [at('clips'), at('convert'), null])
  assert.deepEqual([t.forward(all), t.forward(all), t.forward(all)], [at('clips'), at('clips', 'a'), null])
})
test('a clip opened from another page still goes back to all clips', () => {
  const t = walk(at('record'), at('clips', 'a'))
  assert.deepEqual([t.back(all), t.back(all)], [at('clips'), at('record')])
  // Even when it's the first thing there is.
  assert.deepEqual(walk(at('clips', 'a')).back(all), at('clips'))
})
test('going through clips one by one is one step, and so is a new name', () => {
  const t = walk(at('convert'), at('clips'), at('clips', 'a'), at('clips', 'b'), at('clips', 'b renamed'))
  assert.deepEqual([t.back(all), t.forward(all), t.back(all), t.back(all)], [at('clips'), at('clips', 'b renamed'), at('clips'), at('convert')])
})
test('closing a clip another way counts as going back', () => {
  const t = walk(at('convert'), at('clips'), at('clips', 'a'), at('clips'))
  assert.deepEqual(t.back(all), at('convert'))
  assert.deepEqual([t.forward(all), t.forward(all)], [at('clips'), at('clips', 'a')])
})
test('deleted clips are passed over', () => {
  const t = walk(at('clips'), at('clips', 'a'), at('convert'), at('history'))
  const there = (p: Place) => p.clip !== 'a'
  assert.deepEqual([t.back(there), t.back(there), t.back(there)], [at('convert'), at('clips'), null])
  const closed = walk(at('clips'), at('clips', 'a'), at('clips'))
  assert.equal(closed.forward(there), null)
})
test('going somewhere new forgets what was ahead', () => {
  const t = walk(at('convert'), at('compress'), at('photo'))
  t.back(all)
  t.visit(at('compress')) // what the page says once it has gone there
  t.visit(at('settings'))
  assert.equal(t.forward(all), null)
  assert.deepEqual([t.back(all), t.back(all), t.back(all)], [at('compress'), at('convert'), null])
})
test('it remembers so much and no more', () => {
  const t = new Trail<string>()
  for (let i = 0; i < 500; i++) t.visit(at(i % 2 ? 'convert' : 'compress'))
  let n = 0
  while (t.back(all)) n++
  assert.equal(n, 50)
})
