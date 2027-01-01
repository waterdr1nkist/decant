import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { slice } from '../src/edit/cuts.ts'
import { best, CLEAN, cleaned, cleanOf, deadAir, learnt, NARRATORS, voiceOr, type Span } from '../src/edit/voice.ts'

const near = (got: number[][], want: number[][]) => assert.deepEqual(got.map((r) => r.map((v) => Math.round(v * 1000) / 1000)), want)
const said = (...all: [number, number][]): Span[] => all.map(([from, to]) => ({ from, to }))

test('dead air is cut before, between and after what’s said, with room to breathe', () => {
  near(deadAir([{ start: 0, end: 20, speech: said([3, 5], [5.5, 8], [12, 14]) }]), [[0, 2.8], [8.2, 11.8], [14.2, 20]])
  // A pause as long as the limit stays, and one that's only just longer doesn't.
  near(deadAir([{ start: 0, end: 4, speech: said([0, 1], [1.8, 2.7], [3.51, 4]) }]), [[2.9, 3.31]])
  near(deadAir([{ start: 0, end: 4, speech: said([0, 1], [3, 4]) }], 5), [])
})
test('it’s found in the time of the edit, not of the file', () => {
  const speech = said([12, 14], [18, 19])
  near(deadAir([{ start: 0, end: 7, speech: null }, { start: 11.5, end: 19, speech }]), [[9.7, 13.3]])
  // Speech that began before the clip did counts, and what's outside it doesn't.
  near(deadAir([{ start: 13, end: 16, speech }]), [[1.2, 3]])
})
test('a clip nobody speaks in is there for something else', () => {
  const speech = said([1, 2])
  near(deadAir([{ start: 5, end: 9, speech }, { start: 0, end: 9, speech: [] }, { start: 0, end: 3, speech: undefined }]), [])
})
test('a file that was only split still runs on', () => {
  const speech = said([0, 2], [8, 10])
  near(deadAir([{ start: 0, end: 4, speech }, { start: 4, end: 10, speech }]), [[2.2, 7.8]])
  let n = 10
  const clips = slice([{ id: 1, start: 0, end: 4 }, { id: 2, start: 4, end: 10 }], deadAir([{ start: 0, end: 4, speech }, { start: 4, end: 10, speech }]), () => n++)
  near(clips.map((c) => [c.id, c.start, c.end]), [[1, 0, 2.2], [2, 7.8, 10]])
})
test('speech that overlaps, or comes out of order, is no trouble', () => {
  near(deadAir([{ start: 0, end: 10, speech: said([6, 10], [0, 4], [1, 2]) }]), [[4.2, 5.8]])
})

test('how a voice is cleaned is written and read the same way', () => {
  assert.deepEqual(cleanOf('ai 70'), { how: 'ai', strength: 70 })
  assert.deepEqual(cleanOf('basic 999'), { how: 'basic', strength: 100 })
  for (const bad of [undefined, '', 'ai', 'ai -1', 'x 50', 'ai 70 ', '../ai 70']) assert.equal(cleanOf(bad), null)
  assert.ok(CLEAN.test('ai 5') && !CLEAN.test('ai 5000'))
})
test('a track is heard as close to what was asked for as there is', () => {
  const made = { '1 music ai': 'm', '1 all clean ai 70': 'c', '1 music ai clean ai 70': 'mc' }
  assert.equal(cleaned('all', undefined), 'all')
  assert.equal(best(made, 1, 'music ai', 'ai 70'), 'music ai clean ai 70')
  assert.equal(best(made, 1, 'music ai', 'ai 50'), 'music ai')
  assert.equal(best(made, 1, 'all', 'ai 70'), 'all clean ai 70')
  // Another track, or a clip that came later: as it came.
  assert.equal(best(made, 2, 'music ai', 'ai 70'), 'all')
  assert.equal(best({}, 0, 'all', undefined), 'all')
})

test('the voices to choose from are the ones the engine has', () => {
  const engine = /const VOICES: &\[&str\] = &\[([^\]]+)\]/.exec(readFileSync('src-tauri/src/narrate.rs', 'utf8'))![1].match(/\w+/g)
  assert.deepEqual(Object.values(NARRATORS).flat().map(([id]) => id), engine)
  // The first letter is the accent.
  assert.ok(NARRATORS.American.every(([id]) => id[0] === 'a') && NARRATORS.British.every(([id]) => id[0] === 'b'))
})
test('a voice that’s gone makes way for one that’s there', () => {
  const own = [{ id: 'HKEY_LOCAL_MACHINE\\Hazel' }]
  assert.equal(voiceOr('bf_emma', own), 'bf_emma')
  assert.equal(voiceOr(own[0].id, own), own[0].id)
  assert.equal(voiceOr(own[0].id, []), 'af_heart')
  assert.ok(learnt('am_puck') && !learnt(own[0].id) && !learnt(''))
})
