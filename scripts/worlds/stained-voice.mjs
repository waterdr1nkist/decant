// Writes the sounds of Stained Glass to src-tauri/looks/stained/voice.json: small glass chimes, and a bell a long way off for what takes longer.
// Run it with: node scripts/worlds/stained-voice.mjs
import { writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
const r = (v) => +v.toFixed(3)
/** A piece of glass that's tapped. What's above its note dies away sooner. */
const glass = (hz, gain, fall, at = 0) => [[1, 1, 1], [2.32, 0.17, 0.5], [4.25, 0.025, 0.25]].filter(([m]) => hz * m < 4200).map(([m, g, f]) => ['sine', r(hz * m), r(gain * g), r(Math.max(6, fall * f)), ...(at ? [{ at }] : [])])
/** The finger that taps it. */
const tap = (hz, gain, at = 0) => ['noise', hz, gain, 9, { q: 0.8, lp: 1900, ...(at && { at }) }]
/** A bell, heard from outside: soft at the start, and only what's low of it. */
const bell = (hz, gain, fall, at = 0) => [[0.5, 0.28, 1], [1, 1, 0.8], [1.2, 0.4, 0.6], [1.5, 0.22, 0.5], [2, 0.3, 0.4]].map(([m, g, f]) => ['sine', r(hz * m), r(gain * g), r(fall * f), { a: 7, ...(at && { at }) }])
const voice = {
  press: [...glass(523.25, 0.8, 34), tap(700, 0.25)], release: [...glass(659.25, 0.6, 28)], type: [...glass(587.33, 0.7, 24), tap(800, 0.15)], select: [...glass(698.46, 0.7, 52)],
  on: [...glass(523.25, 0.55, 90), ...glass(783.99, 0.8, 190, 75)], off: [...glass(783.99, 0.6, 90), ...glass(523.25, 0.8, 170, 75)],
  add: [...glass(659.25, 0.7, 110), ...glass(987.77, 0.5, 170, 55)], delete: [...glass(587.33, 0.7, 90), ...glass(392, 0.8, 150, 70)], undo: [...glass(440, 0.6, 90), ...glass(659.25, 0.8, 150, 70)],
  done: [...glass(523.25, 0.5, 200), ...glass(659.25, 0.5, 200, 85), ...glass(783.99, 0.55, 220, 170), ...glass(1046.5, 0.6, 260, 255), ...bell(523.25, 0.35, 300, 255).slice(1, 4)],
  error: [...bell(349.23, 0.8, 190), ...bell(329.63, 0.7, 230, 120)], start: [...bell(392, 0.6, 150), ...bell(587.33, 0.9, 300, 110)], stop: [...bell(587.33, 0.7, 150), ...bell(392, 0.9, 300, 110)],
  clip: [...glass(783.99, 0.6, 100), ...glass(1174.66, 0.55, 240, 60), ...bell(587.33, 0.35, 260, 60).slice(1, 4)],
}
writeFileSync(fileURLToPath(new URL('../../src-tauri/looks/stained/voice.json', import.meta.url)), `{\n${Object.entries(voice).map(([cue, notes]) => `  ${JSON.stringify(cue)}: ${JSON.stringify(notes).replaceAll('],[', '], [').replaceAll(',', ', ').replaceAll(',  ', ', ')}`).join(',\n')}\n}\n`)
