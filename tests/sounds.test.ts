// Every look's sounds, rendered and measured: the right loudness, no clicks at the ends, nothing shrill, nothing a laptop can't play.
// What numbers can't say is whether a sound is pleasant. Listen to them in Settings too.
import assert from 'node:assert/strict'
import { readdirSync, readFileSync } from 'node:fs'
import test from 'node:test'
import { voiceOf } from '../src/look/pack.ts'
import { CUES, LEVEL, RATE, render, type Voice } from '../src/look/voice.ts'
import { measure } from './tools/measure.mjs'
import { OfflineAudioContext } from './tools/webaudio.mjs'

const UP = ['on', 'start', 'undo', 'done'], DOWN = ['off', 'stop', 'delete']
const dir = new URL('../src/look/voices/', import.meta.url), packs = new URL('../src-tauri/looks/', import.meta.url)
const all: [string, () => Promise<Voice>][] = [
  ...readdirSync(dir).map((f): [string, () => Promise<Voice>] => [f.replace('.ts', ''), async () => (await import(new URL(f, dir).href)).default]),
  // The packs that come with Decant keep to the same.
  ...readdirSync(packs).map((id): [string, () => Promise<Voice>] => [id, async () => voiceOf(readFileSync(new URL(`${id}/voice.json`, packs), 'utf8')) as Voice]),
]
for (const [id, load] of all) {
  test(`${id} sounds right`, async () => {
    const voice = await load()
    assert.deepEqual(Object.keys(voice).sort(), [...CUES].sort(), 'has every cue and no others')
    const { buffer, cuts } = await render(voice, OfflineAudioContext as never), x = buffer.getChannelData(0), wrong: string[] = []
    for (const cue of CUES) for (const [k, s] of (cuts[cue] ?? []).entries()) {
      const m = measure(Float64Array.from(x.subarray(Math.round(s.at * RATE), Math.round((s.at + s.dur) * RATE)), (v) => v * s.gain))
      const need = (ok: boolean, what: string) => { if (!ok) wrong.push(`${cue} ${k + 1}: ${what}`) }
      need(Math.abs(m.loud - LEVEL[cue]) <= 0.7, `is at ${m.loud.toFixed(1)} dB(A), not ${LEVEL[cue]}`)
      need(m.peak <= -10.4, `peaks at ${m.peak.toFixed(1)} dB`)
      need(m.ends < -80, 'starts or ends with a click')
      need(m.centroid >= 250 && m.centroid <= 1650, `is centred on ${Math.round(m.centroid)} Hz`)
      need(m.harsh <= 0.16, `has ${Math.round(m.harsh * 100)}% of its energy where it hurts, at 2 to 5 kHz`)
      need(m.low <= 0.12, `has ${Math.round(m.low * 100)}% of its energy below 200 Hz, which laptops barely play`)
      need(m.ms < 1000, `lasts ${Math.round(m.ms)} ms`)
      if (cue === 'press' || cue === 'type') need(m.fall <= 70, `takes ${m.fall} ms to die away, too long for a click`)
      if (UP.includes(cue)) need(m.rise > 1, 'should rise')
      if (DOWN.includes(cue)) need(m.rise < -1, 'should fall')
    }
    assert.deepEqual(wrong, [])
  })
}

test('a silent cue renders with zero gain instead of NaN or Infinity', async () => {
  const silent = Object.fromEntries(CUES.map((c) => [c, c === 'press' ? [['sine', 440, 0, 50]] : []])) as Voice
  const { cuts } = await render(silent, OfflineAudioContext as never)
  assert.ok(cuts.press && cuts.press.length > 0)
  for (const s of cuts.press) {
    assert.ok(Number.isFinite(s.gain), `expected finite gain, got ${s.gain}`)
    assert.equal(s.gain, 0)
  }
})
