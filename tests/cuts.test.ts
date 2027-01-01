import assert from 'node:assert/strict'
import { test } from 'node:test'
import { merge, pauses, sentences, slice, span, spread, srt, type Range } from '../src/edit/cuts.ts'

const clip = (id: number, start: number, end: number) => ({ id, path: `${id}.mp4`, start, end })
const word = (from: number, to: number, text = 'word') => ({ from, to, text })
const cut = (clips: ReturnType<typeof clip>[], gone: Range[]) => { let n = 100; return slice(clips, gone, () => n++) }
const long = (c: { start: number; end: number }[]) => c.reduce((n, x) => n + x.end - x.start, 0)

test('ranges that touch become one', () => assert.deepEqual(merge([[5, 6], [1, 2], [2, 3], [5.5, 5.8], [9, 8]]), [[1, 3], [5, 6]]))
test('a line is cut out of the middle of a clip', () => {
  assert.deepEqual(cut([clip(1, 10, 20)], [[2, 4]]), [clip(1, 10, 12), { ...clip(1, 14, 20), id: 100 }])
})
test('the start, the end and a whole clip can go', () => {
  assert.deepEqual(cut([clip(1, 0, 5)], [[0, 2]]), [clip(1, 2, 5)])
  assert.deepEqual(cut([clip(1, 0, 5)], [[3, 9]]), [clip(1, 0, 3)])
  assert.deepEqual(cut([clip(1, 0, 5), clip(2, 0, 5)], [[0, 5]]), [clip(2, 0, 5)])
})
test('many ranges over many clips come out in one go', () => {
  const was = [clip(1, 0, 10), clip(2, 100, 110)], now = cut(was, [[1, 2], [3, 4], [9, 12], [15, 16]])
  assert.deepEqual(now.map((c) => [c.path, c.start, c.end]), [['1.mp4', 0, 1], ['1.mp4', 2, 3], ['1.mp4', 4, 9], ['2.mp4', 102, 105], ['2.mp4', 106, 110]])
  assert.equal(new Set(now.map((c) => c.id)).size, now.length, 'every part has a number of its own')
  assert.equal(long(now), 20 - 6)
  assert.deepEqual(was, [clip(1, 0, 10), clip(2, 100, 110)], 'what it was given is not changed')
})
test('crumbs are swept up, and nothing changes without a cut', () => {
  assert.deepEqual(cut([clip(1, 0, 5)], [[0.02, 4.98]]), [])
  const c = [clip(1, 0, 5)]
  assert.equal(cut(c, [[7, 8]])[0], c[0])
})
test('long pauses are found where the words are, in the time of the edit', () => {
  const words = [word(0, 1), word(1.5, 2), word(4, 5), word(9, 10)]
  assert.deepEqual(pauses([{ start: 0, end: 12, words }]), [[2.2, 3.8], [5.2, 8.8]])
  // The same file from its fourth second, after a clip that nobody listened to.
  const [a] = pauses([{ start: 0, end: 7, words: null }, { start: 4, end: 12, words }])
  assert.deepEqual(a.map((v) => +v.toFixed(6)), [7 + 1.2, 7 + 4.8])
  assert.deepEqual(pauses([{ start: 0, end: 5, words: [word(0, 1)] }, { start: 20, end: 25, words: [word(24, 25)] }]), [], 'the quiet between two clips is not a pause')
  assert.deepEqual(pauses([{ start: 0, end: 5, words: [word(0, 1), word(2.2, 3)] }]), [], '1.2 seconds is not longer than 1.2 seconds')
})
test('subtitles have the format players expect', () => {
  assert.equal(srt([{ from: 1, to: 3.5, text: ' Hello. ' }, { from: 3, to: 3723.5, text: 'Bye' }, { from: 9, to: 10, text: ' ' }]),
    '1\r\n00:00:01,000 --> 00:00:03,000\r\nHello.\r\n\r\n2\r\n00:00:03,000 --> 01:02:03,500\r\nBye\r\n\r\n')
})
test('a pause across a split is still a pause, but not one between two files', () => {
  const words = [{ from: 0, to: 1, text: 'a' }, { from: 5, to: 6, text: 'b' }]
  assert.deepEqual(pauses([{ start: 0, end: 3, words }, { start: 3, end: 6, words }]), pauses([{ start: 0, end: 6, words }]))
  assert.equal(pauses([{ start: 0, end: 3, words }, { start: 3, end: 6, words: [...words] }]).length, 0)
  assert.equal(pauses([{ start: 0, end: 3, words }, { start: 4, end: 6, words }]).length, 0)
})
test('a slow clip is on for longer, and a cut takes out the right part of its file', () => {
  const slow = { ...clip(1, 10, 20), speed: 0.5 }, fast = { ...clip(2, 0, 10), speed: 2 }
  assert.deepEqual([span(slow), span(fast), span(clip(3, 1, 3))], [20, 5, 2])
  assert.deepEqual(cut([slow, fast], [[4, 8], [21, 22]]), [{ ...slow, end: 12 }, { ...slow, id: 100, start: 14 }, { ...fast, end: 2 }, { ...fast, id: 101, start: 4 }])
})
test('quiet is as long as it lasts on screen', () => {
  const words = [word(0, 1), word(2, 3)]
  assert.deepEqual(pauses([{ start: 0, end: 4, words }]), [], 'one second isn’t enough')
  assert.deepEqual(pauses([{ start: 0, end: 4, speed: 0.5, words }]), [[2.2, 3.8]], 'but at half speed it’s two')
})

test('captions are translated by the sentence, and each keeps its time', () => {
  const w = (from: number, to: number, text: string) => ({ from, to, text })
  const words = [w(1, 1.4, 'Hello'), w(1.4, 2, 'there.'), w(2, 2.5, 'Look'), w(2.5, 3, 'at'), w(3.2, 4, 'this'), w(5, 6, 'now')]
  // The end of a sentence, and a pause longer than a breath.
  assert.deepEqual(sentences(words), [{ start: 1, end: 2, text: 'Hello there.' }, { start: 2, end: 4, text: 'Look at this' }, { start: 5, end: 6, text: 'now' }])
  assert.deepEqual(sentences([]), [])
  const said = spread('  ¡Hola a   todos! ', 1, 2)
  assert.deepEqual(said.map((x) => x.text), ['¡Hola', 'a', 'todos!'])
  assert.equal(said[0].from, 1)
  assert.ok(Math.abs(said.at(-1)!.to - 2) < 1e-9)
  // Nothing between them, and longer words for longer.
  assert.ok(said.every((x, i) => x.to > x.from && (!i || x.from === said[i - 1].to)))
  assert.ok(said[2].to - said[2].from > said[1].to - said[1].from)
  assert.deepEqual(spread(' ', 1, 2), [])
})
