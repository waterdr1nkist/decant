import assert from 'node:assert/strict'
import { test } from 'node:test'
import { squeeze } from '../src/edit/room.ts'

const edit = (id: number, words: number) => ({ id, clips: 2, words: words ? { 'C:\\talk.mp4': Array.from({ length: words }, (_, i) => ({ from: i, to: i + 1, text: 'word' })) } : {} as Record<string, unknown> })

test('edits that fit are left alone', () => {
  const all = [edit(3, 10), edit(2, 10), edit(1, 0)]
  assert.deepEqual(squeeze(all), all)
})
test('the oldest transcripts go first, and no edit does', () => {
  const all = [edit(3, 500), edit(2, 500), edit(1, 500)], one = JSON.stringify(all[0]).length
  const kept = squeeze(all, one * 2 + 200)
  assert.deepEqual(kept.map((d) => d.id), [3, 2, 1])
  assert.deepEqual(kept.map((d) => Object.keys(d.words).length), [1, 1, 0])
  assert.equal(Object.keys(all[2].words).length, 1, 'the list it was given is not changed')
})
test('one edit too long for the space is still kept', () => {
  const [d] = squeeze([edit(1, 5000)], 1000)
  assert.equal(d.id, 1)
  assert.deepEqual(d.words, {})
})
