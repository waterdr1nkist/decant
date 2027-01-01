import assert from 'node:assert/strict'
import { test } from 'node:test'
import { plain, score } from '../src/lib/match.ts'

const best = (typed: string, names: [string, string?][]) => names.map(([n, a]) => [n, score(typed, n, a)] as const).filter(([, s]) => s !== null).sort((a, b) => b[1]! - a[1]!).map(([n]) => n)

test('the start of a name comes before the middle of one', () => {
  assert.deepEqual(best('com', [['Remove comments'], ['Compress'], ['Telecom']]), ['Compress', 'Remove comments', 'Telecom'])
})
test('a name comes before other words for the same thing', () => {
  assert.deepEqual(best('style', [['Glass', 'style look'], ['Style']]), ['Style', 'Glass'])
})
test('words can come in any order, and every one has to be there', () => {
  assert.notEqual(score('pdf edit', 'Edit PDF'), null)
  assert.equal(score('pdf photo', 'Edit PDF'), null)
})
test('accents and capitals make no difference', () => {
  assert.notEqual(score('einfugen', 'Dateien oder Link EINFÜGEN'), null)
  assert.notEqual(score('é', 'Telecharger'), null)
  assert.equal(plain("Don’t stop: the_file (2).MP4"), 'dont stop the file 2 .mp4')
})
test('letters left out still find it, but last', () => {
  assert.deepEqual(best('cmprs', [['Compress'], ['Clips']]), ['Compress'])
  assert.ok(score('cmprs', 'Compress')! < score('press', 'Compress')!)
})
test('other alphabets work', () => {
  assert.notEqual(score('сжать', 'Сжать видео'), null)
  assert.notEqual(score('圧縮', '動画を圧縮'), null)
})
test('nothing typed fits everything', () => { assert.notEqual(score('', 'Anything'), null) })
