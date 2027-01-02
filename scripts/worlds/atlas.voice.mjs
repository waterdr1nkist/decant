// Star Atlas's sounds: a celesta, a few small bells, and the click of a brass key.
// node scripts/worlds/atlas.voice.mjs writes src-tauri/looks/atlas/voice.json. tests/sounds.test.ts says whether they're right.
import { writeFileSync } from 'node:fs'
import { all, at, hit } from '../../src/look/voice.ts'

/** A steel bar over a wooden box, struck with felt: nearly all of it is the note itself, and the chime on top is gone at once. */
const CELESTA = [[1, 1], [2.01, 0.07], [3.98, 0.085], [9.1, 0.006]]
/** A bell no bigger than a thimble. The third that's a little flat is what says "bell". */
const BELL = [[1, 1], [1.19, 0.2], [1.505, 0.12], [2.003, 0.3], [2.66, 0.05]]
const bar = (f, g = 1, d = 420) => hit(CELESTA, f, g, d, { a: 3 }), bell = (f, g = 1, d = 620) => hit(BELL, f, g, d, { a: 4 })
/** The detent of a brass key: a tap, and the little ring of what was tapped. */
const click = (f, g = 1, d = 34) => [['noise', f, 0.5 * g, d * 0.5, { a: 0.6, q: 1.6, lp: 2600 }], ['sine', f * 0.86, 0.55 * g, d, { a: 1 }], ['triangle', f * 0.47, 0.32 * g, d * 0.9, { a: 1 }]]
// The notes it's tuned to: a fifth and a sixth, which sound neither glad nor sad.
const G4 = 392, A4 = 440, C5 = 523.25, D5 = 587.33, E5 = 659.26, G5 = 783.99, A5 = 880, C6 = 1046.5, D6 = 1174.66, E6 = 1318.51

const voice = {
  press: all(click(980), at(9, click(760, 0.5, 26))),
  release: all(click(1220, 0.8, 26)),
  type: [['noise', 980, 0.5, 16, { a: 0.6, q: 1.8, lp: 1900 }], ['sine', 820, 0.42, 22, { a: 1 }]],
  select: all(click(940, 0.22, 24), at(6, bar(E5, 0.8, 260))),
  on: all(bar(G5, 0.7, 240), at(62, bar(C6, 0.9, 330))),
  off: all(bar(C6, 0.75, 220), at(62, bar(G5, 0.9, 300))),
  add: all(bar(D5, 0.8, 260), at(54, bar(A5, 0.9, 380))),
  delete: all(bar(A5, 0.8, 200), at(58, bar(D5, 0.9, 260)), at(116, bar(A4, 0.7, 300))),
  undo: all(bar(A4, 0.7, 200), at(56, bar(D5, 0.8, 240)), at(112, bar(G5, 0.9, 320))),
  done: all(bar(C5, 0.6, 360), at(66, bar(G5, 0.66, 400)), at(132, bar(C6, 0.7, 460)), at(214, bell(E6, 0.5, 620))),
  error: all(bar(A4, 0.9, 300), at(128, bar(G4 * 0.9438743, 1, 420))),
  start: all(bar(G4, 0.8, 300), at(96, bell(D5, 0.9, 520))),
  stop: all(bell(D5, 0.8, 300), at(104, bar(G4, 0.9, 460))),
  clip: all(bar(G5, 0.7, 260), at(58, bar(D6, 0.66, 320)), at(122, bell(C6, 0.8, 640))),
}
const n = (v) => +v.toFixed(3)
const neat = ([w, f, g, d, o = {}]) => [w, +f.toFixed(1), n(g), Math.round(d), Object.fromEntries(Object.entries(o).filter(([k, v]) => k !== 'at' || v).map(([k, v]) => [k, typeof v === 'number' ? n(v) : v]))]
// What can't be heard isn't written down.
writeFileSync('src-tauri/looks/atlas/voice.json', `{\n${Object.entries(voice).map(([cue, notes]) => `  ${JSON.stringify(cue)}: ${JSON.stringify(notes.filter(([, f, g]) => f < 8000 && g >= 0.004).map(neat))}`).join(',\n')}\n}\n`)
console.log(Object.entries(voice).map(([c, v]) => `${c} ${v.filter(([, f, g]) => f < 8000 && g >= 0.004).length}`).join(', '))
