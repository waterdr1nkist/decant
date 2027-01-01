import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { apart, INTO, spoken } from '../src/lib/tongues.ts'

test('the languages are the ones the translator has', () => {
  const engine = /const PAIRS[^=]*= &?\[(.+)\];/.exec(readFileSync('src-tauri/src/translate.rs', 'utf8'))![1]
  assert.deepEqual([...INTO], [...engine.matchAll(/\("(\w+)"/g)].map((m) => m[1]))
})
test('text stays the kind of file it is, and speech becomes subtitles', () => {
  assert.deepEqual(spoken('Film.SRT', 'subtitle'), ['srt:es', 'srt:fr', 'srt:de'])
  assert.deepEqual(spoken('a.b.vtt', 'subtitle'), ['vtt:es', 'vtt:fr', 'vtt:de'])
  assert.deepEqual(spoken('notes.txt', 'document'), ['txt:es', 'txt:fr', 'txt:de'])
  // English only comes from what's spoken.
  assert.deepEqual(spoken('clip.mp4', 'video'), ['srt:en', 'srt:es', 'srt:fr', 'srt:de'])
  for (const [name, kind] of [['a.docx', 'document'], ['a.ass', 'subtitle'], ['a.png', 'image'], ['a', null]] as const) assert.deepEqual(spoken(name, kind), [])
})
test('the format and the language come apart again', () => {
  assert.deepEqual(apart('srt:es'), { target: 'srt', to: 'es' })
  assert.deepEqual(apart('mp4'), { target: 'mp4' })
  assert.deepEqual(apart(''), { target: '' })
})
