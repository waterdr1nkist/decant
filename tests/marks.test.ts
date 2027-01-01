import assert from 'node:assert/strict'
import { test } from 'node:test'
import { around, nearest, next, placed } from '../src/clips/marks.ts'

const marks = [{ at: 4 }, { at: 12.5, auto: true }, { at: 30 }]
test('the next marker is the first one ahead, and after the last it is the first again', () => {
  assert.equal(next(marks, 0)?.at, 4)
  assert.equal(next(marks, 5)?.at, 12.5)
  assert.equal(next(marks, 30)?.at, 4)
  assert.equal(next([], 3), undefined)
})
test('standing on a marker goes on to the one after it', () => {
  assert.equal(next(marks, 4)?.at, 12.5)
  assert.equal(next(marks, 3.98)?.at, 12.5) // video only stops on whole frames
})
test('the nearest marker can be behind', () => {
  assert.equal(nearest(marks, 6)?.at, 4)
  assert.equal(nearest(marks, 11)?.at, 12.5)
  assert.equal(nearest(marks, 99)?.at, 30)
  assert.equal(nearest([], 1), undefined)
})
test('ten seconds each way, as far as the clip goes', () => {
  assert.deepEqual(around(30, 0, 60), [20, 40])
  assert.deepEqual(around(4, 0, 60), [0, 14])
  assert.deepEqual(around(55, 0, 60), [45, 60])
})
test('in an edit a marker moves with its piece, and is gone if that part was cut', () => {
  const of = (path: string) => (path === 'a.mp4' ? marks : [])
  const clips = [{ id: 1, path: 'b.mp4', start: 0, end: 8 }, { id: 2, path: 'a.mp4', start: 10, end: 20 }, { id: 3, path: 'a.mp4', start: 0, end: 5 }]
  assert.deepEqual(placed(clips, [0, 8, 18], of), [{ at: 10.5, auto: true, clip: 2, inFile: 12.5 }, { at: 22, auto: undefined, clip: 3, inFile: 4 }])
})
