// The sounds of Sakura: a koto, plucked near the bridge, and a little wood. node scripts/worlds/sakura-voice.mjs writes src-tauri/looks/sakura/voice.json.
// Every note is from one old scale, E F A B C, which is the one the song Sakura Sakura is in. That song is as old as the hills, and its first three notes say that
// a file is ready. How loud each sound ends up is measured and set by the app, so the gains here only weigh the notes of one sound against each other.
import { writeFileSync } from 'node:fs'
const E4 = 329.63, F4 = 349.23, A4 = 440, B4 = 493.88, C5 = 523.25, E5 = 659.26, A5 = 880
const n = (v) => +v.toFixed(v < 10 ? 3 : 1)
/** The same notes, later. */
const at = (ms, notes) => notes.map(([w, f, g, d, o]) => [w, f, g, d, { ...o, at: ms + (o?.at ?? 0) }])
/** A string. It starts a hair sharp, because plucking it pulls it tight, and its higher notes die away first. `d` is how long it rings, and a hand laid on it makes that short. */
const string = (f, g, d, { plectrum = 1, bright = 1 } = {}) => [
  ['triangle', n(f * 1.007), n(g), n(d), { a: 1.5, to: n(f), gl: 34 }],
  ['sine', n(f * 2.008), n(g * 0.5 * bright), n(d * 0.62), { a: 1.2, to: n(f * 2), gl: 30 }],
  ['sine', n(f * 3.01), n(g * 0.24 * bright), n(d * 0.4), { a: 1 }],
  ...(plectrum ? [['noise', 1250, n(g * 0.3 * plectrum), 8, { a: 0.6, q: 0.9, lp: 2600 }]] : []),
]
/** Two pieces of hard wood, touching. */
const wood = (f, g, d) => [['sine', f, n(g), d, { a: 0.8 }], ['sine', n(f * 2.57), n(g * 0.28), n(d * 0.45), { a: 0.6 }], ['noise', n(f * 1.9), n(g * 0.3), 10, { a: 0.5, q: 1.4, lp: 2400 }]]
/** A finger sliding along the string, with a plucked start. */
const slide = (f, to, g, d) => [['triangle', f, g, d, { a: 2, h: 34, to, gl: 74 }], ['sine', n(f * 2), n(g * 0.42), n(d * 0.7), { a: 2, h: 34, to: n(to * 2), gl: 74 }], ['noise', 1250, n(g * 0.26), 8, { a: 0.6, q: 0.9, lp: 2600 }]]

const voice = {
  // A fingertip on wood, and the string next to it humming for a moment.
  press: [...wood(392, 0.55, 34), ...string(A4, 0.5, 52, { plectrum: 0.4 })],
  release: [...wood(523, 0.3, 24), ...string(E5, 0.3, 36, { plectrum: 0.25, bright: 0.6 })],
  type: [...wood(466, 0.5, 24), ...string(B4, 0.34, 34, { plectrum: 0.5, bright: 0.7 })],
  select: string(C5, 0.7, 92),
  on: [...string(A4, 0.66, 100), ...at(66, string(E5, 0.8, 170))],
  off: [...string(E5, 0.66, 100), ...at(66, string(A4, 0.8, 170))],
  add: [...string(A4, 0.6, 150), ...at(58, string(C5, 0.66, 150)), ...at(116, string(E5, 0.8, 250))],
  delete: [...string(E5, 0.7, 110), ...at(62, string(C5, 0.7, 110)), ...at(124, string(A4, 0.8, 190))],
  undo: slide(A4, E5, 0.8, 190),
  done: [...string(A4, 0.72, 300), ...at(150, string(A4, 0.72, 300)), ...at(300, string(B4, 0.86, 560)), ...at(304, string(B4 * 2, 0.16, 420, { plectrum: 0 }))],
  error: [...string(F4, 0.9, 150, { bright: 0.8 }), ...wood(311, 0.4, 50), ...at(150, string(E4, 0.95, 230, { bright: 0.8 })), ...at(150, wood(294, 0.45, 60))],
  start: [...string(E4, 0.7, 260), ...at(120, string(B4, 0.84, 420))],
  stop: [...string(B4, 0.7, 260), ...at(120, string(E4, 0.84, 420))],
  // The clappers that open a play, and the string answering.
  clip: [...wood(880, 0.8, 60), ...at(58, string(E5, 0.72, 260)), ...at(118, string(A5, 0.74, 380, { bright: 0.55 }))],
}
writeFileSync('src-tauri/looks/sakura/voice.json', `{\n${Object.entries(voice).map(([k, v]) => `  ${JSON.stringify(k)}: ${JSON.stringify(v).replaceAll(',', ', ').replaceAll('":', '": ')}`).join(',\n')}\n}\n`)
console.log(Object.entries(voice).map(([k, v]) => `${k} ${v.length}`).join(', '))
