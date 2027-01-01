import assert from 'node:assert/strict'
import { test } from 'node:test'
import { described, joined, list, type Past } from '../src/lib/past.ts'

const item = (id: number, name = 'a'): Past => ({ id, at: id, tool: 'convert', name, outputs: [`C:\\${name}.jpg`] })

test('a history from before it had a file is brought along', () => {
  const old = [item(3), item(1)], file = [item(4), item(3)]
  assert.deepEqual(joined([item(5)], old, file).map((p) => p.id), [5, 4, 3, 1])
  assert.deepEqual(joined(old, []), old)
  assert.equal(joined(Array.from({ length: 500 }, (_, i) => item(i))).length, 300)
})
test('what cannot be read is left out', () => {
  assert.deepEqual(list(null), [])
  assert.deepEqual(list('{"a":1}'), [])
  assert.deepEqual(list('[1, null, {"id":1}]'), [])
  assert.deepEqual(list('not json'), [])
  assert.equal(list(JSON.stringify([item(1), { id: 2 }])).length, 1)
})
test('repeating gives the row all it needs to try again', () => {
  const file = { kind: 'image' as const, size: 12, targets: ['jpg', 'webp'] }
  assert.deepEqual(described({ kind: 'convert', src: 'C:\\a.png', target: 'webp', quality: 80, model: '' }, file), { detail: { path: 'C:\\a.png', url: undefined, kind: 'image', size: 12, targets: ['jpg', 'webp'] }, target: 'webp', part: null })
  // One that was translated is in another language again, and can still become anything else.
  const film = described({ kind: 'convert', src: 'C:\\film.srt', target: 'srt', to: 'es', quality: 80, model: '' }, { kind: 'subtitle', size: 12, targets: ['vtt', 'txt'] })
  assert.deepEqual([film.target, film.detail.targets], ['srt:es', ['vtt', 'txt', 'srt:es', 'srt:fr', 'srt:de']])
  const d = { url: 'https://a.b/c', audio: null, maxHeight: null, subtitles: false, part: [60, null] as [number, number | null] }
  assert.deepEqual(described({ kind: 'download', options: d }), { detail: { path: undefined, url: 'https://a.b/c' }, target: 'mp4', part: [60, null] })
  assert.equal(described({ kind: 'download', options: { ...d, audio: 'm4a' } }).target, 'm4a')
  assert.equal(described({ kind: 'album', srcs: ['C:\\a.png'] }).target, 'pdf')
  assert.equal(described({ kind: 'compress', src: 'C:\\a.mp4', options: { targetMb: 5, quality: 50, hevc: false, maxHeight: null, gpu: false } }, { kind: 'video', size: 9, targets: [] }).detail.size, 9)
})
