// How Parchment sounds: a goose quill, a leaf of heavy paper, a cork, and a knuckle on the wooden boards of a book.
// node scripts/worlds/parchment.voice.mjs writes src-tauri/looks/parchment/voice.json. tests/sounds.test.ts measures what comes out.
import { writeFileSync } from 'node:fs'
import { PLATE, all, at, hit } from '../../src/look/voice.ts'

/** A knuckle on a board with leather over it: the wood's own notes, softened by the felt of the skin. */
const knock = (f, g, d) => all(hit(PLATE, f, g, d, { a: 3 }), ['noise', 540, g * 0.3, 16, { q: 0.8, lp: 1300 }])
/** A goose quill. Its nib catches on the fibres about 1,300 times a second, and the sound climbs as the hand speeds up. */
const quill = (f, to, ms, g) => ['noise', f, g, ms, { a: ms * 0.28, h: ms * 0.34, to, gl: ms * 0.62, q: 2.4, lp: 2700, grain: 1300 }]
/** A leaf that's lifted or laid down: air more than friction. */
const leaf = (f, to, ms, g) => ['noise', f, g, ms, { a: ms * 0.42, to, gl: ms * 0.6, q: 1, lp: 2200 }]
/** A cork drawn from a bottle, which rises as the neck opens, and one pushed home, which falls. */
const drawn = (g) => [['sine', 330, g, 64, { a: 4, to: 760, gl: 30 }], ['sine', 495, g * 0.3, 40, { a: 4, to: 1140, gl: 30 }], ['noise', 900, g * 0.4, 26, { q: 1, lp: 2000, at: 12 }]]
const home = (g) => [['sine', 700, g, 70, { a: 3, to: 320, gl: 34 }], ['sine', 1050, g * 0.3, 42, { a: 3, to: 480, gl: 34 }], ['noise', 620, g * 0.4, 24, { q: 1, lp: 1600 }]]

const voice = {
  press: knock(392, 0.8, 46),
  release: all(knock(523, 0.45, 32), leaf(900, 1200, 16, 0.2)),
  type: [quill(1000, 1420, 30, 0.8), ['sine', 784, 0.16, 20], ['noise', 460, 0.24, 14, { q: 1 }]],
  select: all(leaf(820, 1300, 40, 0.75), at(44, knock(494, 0.34, 30))),
  on: all(drawn(0.75), at(56, [quill(1050, 1600, 62, 0.62)])),
  off: all([quill(1350, 900, 46, 0.6)], at(58, home(0.8))),
  add: all(leaf(760, 1250, 110, 0.7), at(122, knock(440, 0.7, 62))),
  delete: all(quill(1450, 980, 84, 0.75), at(104, quill(1150, 720, 92, 0.75)), at(205, leaf(620, 420, 120, 0.6))),
  undo: all(leaf(640, 1400, 150, 0.8), at(165, knock(587, 0.5, 48))),
  // The seal comes down, and then it's signed.
  done: all(knock(392, 0.8, 92), at(96, knock(587, 0.6, 104)), at(196, [quill(880, 1640, 170, 0.62)])),
  error: all(knock(311, 0.9, 80), at(140, knock(262, 0.9, 120))),
  start: all(drawn(0.8), at(100, [quill(880, 1750, 170, 0.8)])),
  stop: all([quill(1700, 860, 170, 0.8)], at(205, home(0.8))),
  clip: all(leaf(900, 1700, 84, 0.9), at(88, knock(523, 0.8, 54)), at(150, knock(698, 0.7, 84))),
}
const tidy = (v) => (typeof v === 'number' ? +v.toFixed(3) : v)
const note = (n) => `[${n.filter((v) => v !== undefined).map((v) => (typeof v === 'object' ? `{${Object.entries(v).filter(([, x]) => x !== undefined).map(([k, x]) => `"${k}": ${tidy(x)}`).join(', ')}}` : typeof v === 'string' ? `"${v}"` : tidy(v))).join(', ')}]`
writeFileSync('src-tauri/looks/parchment/voice.json', `{\n${Object.entries(voice).map(([cue, notes]) => `  "${cue}": [${notes.map(note).join(', ')}]`).join(',\n')}\n}\n`)
