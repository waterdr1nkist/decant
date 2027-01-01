import assert from 'node:assert/strict'
import { test } from 'node:test'
import { tooMuch } from '../src/lib/quota.ts'

const clip = (n: number, size = 10, more = {}) => ({ path: `${n}.mp4`, size, at: n, taken: '2027-01-01T00:00:00', title: 'Game', ...more })
const gone = (all: ReturnType<typeof clip>[], most: number, stars: string[] = [], fresh: string[] = []) => tooMuch(all, most, (c) => stars.includes(c.path), fresh).map((c) => c.path)

test('the oldest go first, and only as many as it takes', () => {
  assert.deepEqual(gone([clip(3), clip(1), clip(2)], 30), [])
  assert.deepEqual(gone([clip(3), clip(1), clip(2)], 15), ['1.mp4', '2.mp4'])
})
test('starred clips stay and are not counted', () => assert.deepEqual(gone([clip(1, 90), clip(2), clip(3)], 15, ['1.mp4']), ['2.mp4']))
test('other videos and the newest clip are never touched', () => {
  assert.deepEqual(gone([clip(1, 90, { taken: null }), clip(2, 90, { title: '' }), clip(3)], 5, [], ['3.mp4']), [])
})
