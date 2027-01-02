// How Northern Lights sounds: taps on clear ice, icicles that ring, and snow under a boot. Writes src-tauri/looks/polar/voice.json.
// Run it with: node scripts/worlds/polar.voice.mjs
import { writeFileSync } from 'node:fs'
import { all, at, hit } from '../../src/look/voice.ts'

/** A lump of ice has no tidy partials: these are a short thick bar's, and the upper ones are gone almost at once. */
const ICE = [[1, 1], [1.72, 0.34], [2.61, 0.12]]
/** An icicle is long and thin, so it rings on, nearly like glass. */
const ICICLE = [[1, 1], [2.01, 0.1], [2.76, 0.16], [5.1, 0.025]]
/** A knock on ice: the note of the lump, and the hard click of what touched it. */
const tap = (f, g, d) => all(hit(ICE, f, g, d, { a: 1.5 }), ['noise', 1500, g * 0.3, 11, { a: 1, q: 0.9, lp: 2800 }])
const pling = (f, g, d) => all(hit(ICICLE, f, g, d, { a: 3 }), ['noise', 1800, g * 0.14, 9, { a: 1, lp: 3000 }])
/** Snow packs down in hundreds of small breaks, duller the deeper the boot goes. */
const crunch = (g, d, from = 1150, to = 640) => all(['noise', from, g, d, { a: d * 0.3, q: 0.8, lp: 2300, grain: 900, to, gl: d * 0.8 }], ['noise', 420, g * 0.45, d * 0.8, { a: d * 0.25, q: 0.7, lp: 1200, grain: 2600 }])

const voice = {
  press: all(tap(690, 0.8, 52)),
  release: all(tap(930, 0.5, 40)),
  type: all(tap(820, 0.6, 34)),
  select: all(tap(622, 0.55, 60), at(34, tap(932, 0.55, 80))),
  on: all(tap(523, 0.7, 80), at(62, pling(784, 0.7, 150))),
  off: all(tap(784, 0.7, 80), at(62, tap(523, 0.75, 130))),
  add: all(crunch(0.5, 70), at(60, tap(587, 0.6, 90)), at(125, tap(784, 0.65, 120))),
  delete: all(['noise', 1200, 0.42, 120, { a: 20, h: 40, q: 0.9, lp: 2400, grain: 1500, to: 430, gl: 160 }], ['sine', 660, 0.8, 130, { a: 5, h: 50, to: 262, gl: 110 }]),
  undo: all(['noise', 480, 0.6, 110, { a: 60, h: 30, q: 0.9, lp: 2400, grain: 1500, to: 1300, gl: 60 }], ['sine', 300, 0.55, 130, { a: 60, h: 30, to: 690, gl: 50 }]),
  done: all(pling(659, 0.6, 420), at(100, pling(988, 0.55, 520)), at(210, pling(1319, 0.42, 640))),
  error: all(tap(392, 0.8, 130), at(10, tap(415, 0.45, 120)), at(140, tap(330, 0.85, 190)), at(150, tap(349, 0.5, 170))),
  start: all(pling(494, 0.7, 260), at(120, pling(740, 0.7, 420))),
  stop: all(pling(740, 0.7, 240), at(120, pling(494, 0.75, 400))),
  clip: all(crunch(0.5, 60), at(40, pling(988, 0.6, 300)), at(105, pling(1319, 0.5, 400))),
}
const tidy = (note) => JSON.stringify(note, (_, v) => (typeof v === 'number' ? +v.toFixed(v < 10 ? 3 : 1) : v))
writeFileSync('src-tauri/looks/polar/voice.json', `{\n${Object.entries(voice).map(([cue, notes]) => `  "${cue}": [${notes.map(tidy).join(', ')}]`).join(',\n')}\n}\n`)
