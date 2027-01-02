// What Ocean sounds like: air in water, and nothing else. node scripts/worlds/ocean-voice.mjs writes src-tauri/looks/ocean/voice.json.
// A bubble rings at a pitch set by its size, dies away sooner the smaller it is, and climbs as it nears the surface. Those three things are
// what makes a sine wave sound wet. The numbers are from van den Doel, "Physically based models for liquid sounds" (2005).
import { writeFileSync } from 'node:fs'

const r = (v) => Math.round(v * 1000) / 1000
/** How long a bubble of this pitch rings, in ms. In open water it's over sooner still: this is one under glass. */
const ring = (f) => 6910 / (0.13 * f + 0.0072 * f ** 1.5) * 1.15
/** One bubble, climbing. `up` is how far, `long` how much longer than it would by itself. */
const bubble = (f, g, at = 0, { up = 1.5, long = 1, a = 3 } = {}) => [['sine', r(f), r(g), r(ring(f) * long), { at: r(at), a, to: r(f * up), gl: r(ring(f) * long * 0.8) }]]
/** A drop going under: it's the hole it leaves that sounds, and that closes from wide to narrow and then sinks. */
const sink = (f, g, at = 0, { down = 0.66, long = 1.5, a = 3 } = {}) => [['sine', r(f), r(g), r(ring(f) * long), { at: r(at), a, to: r(f * down), gl: r(ring(f) * long * 0.7) }]]
/** Water being let through a neck: slow to begin, full, with the air tumbling about in it. */
const glug = (f, g, at = 0, { to = 1.4, long = 1.5 } = {}) => {
  const d = ring(f) * long
  return [
    ['sine', r(f), r(g), r(d), { at: r(at), a: 11, h: 16, to: r(f * to), gl: r(d * 0.75) }],
    ['sine', r(f * 2.02), r(g * 0.34), r(d * 0.6), { at: r(at + 7), a: 9, h: 8, to: r(f * 2.02 * to), gl: r(d * 0.6) }],
    ['noise', r(f * 2.4), r(g * 0.2), r(d * 0.42), { at: r(at), a: 9, h: 10, to: r(f * 2.4 * to), gl: r(d * 0.6), q: 2.2, lp: 1500 }],
  ]
}
/** The surface giving way, for a moment. */
const skin = (f, g, at = 0, d = 9) => [['noise', f, r(g), d, { at: r(at), a: 1.5, q: 0.8, lp: 2100 }]]
/** Water moving: soft, and long enough to hear which way it goes. */
const wash = (f, to, g, at, d) => [['noise', f, r(g), d, { at: r(at), a: r(d * 0.3), h: r(d * 0.15), to, gl: r(d * 0.9), q: 1.3, lp: 1700 }]]

const voice = {
  press: [bubble(415, 0.8, 0, { up: 1.55 }), skin(1100, 0.16)],
  release: [bubble(640, 0.6, 0, { up: 1.45, long: 1.1 }), skin(1300, 0.08)],
  type: [bubble(540, 0.7, 0, { up: 1.5, long: 0.95 }), skin(1500, 0.14, 0, 7)],
  select: [bubble(440, 0.7, 0, { up: 1.5 }), bubble(740, 0.45, 42, { up: 1.35, long: 1.3 })],
  // Small bubbles let go one after the other, each smaller than the last.
  on: [bubble(392, 0.7, 0, { up: 1.45 }), bubble(622, 0.8, 68, { up: 1.4, long: 1.5 }), bubble(988, 0.28, 112, { up: 1.25, long: 2 })],
  off: [sink(698, 0.6, 0), sink(440, 0.9, 72, { down: 0.64, long: 1.35 })],
  // Something let down into the water, and the air it took with it coming back up.
  add: [skin(700, 0.22, 0, 14), wash(420, 1100, 0.26, 4, 110), sink(330, 0.6, 6, { down: 0.86, long: 0.9 }), bubble(466, 0.6, 92), bubble(698, 0.55, 138, { long: 1.3 }), bubble(1047, 0.3, 172, { up: 1.25, long: 1.9 })],
  delete: [sink(740, 0.5, 0, { long: 1.3 }), sink(523, 0.7, 62, { long: 1.3 }), sink(349, 0.9, 132, { down: 0.68, long: 1.35 }), wash(900, 330, 0.18, 10, 170)],
  undo: [bubble(311, 0.7, 0, { up: 1.4, long: 0.8 }), bubble(466, 0.75, 66, { up: 1.45 }), bubble(698, 0.75, 128, { up: 1.4, long: 1.7 })],
  // A string of them running up to the light, and the last one opening at the top.
  done: [
    bubble(392, 0.55, 0), bubble(523, 0.6, 58, { up: 1.4 }), bubble(659, 0.6, 108, { up: 1.35, long: 1.3 }), bubble(587, 0.25, 140), bubble(784, 0.66, 156, { up: 1.3, long: 1.8 }),
    bubble(1047, 0.7, 214, { up: 1.12, long: 5.5 }), bubble(523.5, 0.3, 218, { up: 1.12, long: 2.6 }), bubble(1319, 0.16, 262, { up: 1.1, long: 6 }), wash(1100, 1500, 0.12, 190, 150),
  ],
  error: [glug(294, 0.9, 0, { to: 1.12 }), glug(233, 1, 168, { to: 1.06, long: 1.7 })],
  // A bottle tipped over, and set down again.
  start: [glug(247, 0.9, 0, { to: 1.42 }), glug(370, 0.85, 132, { to: 1.42 }), bubble(740, 0.34, 236, { long: 1.8 }), bubble(988, 0.22, 278, { up: 1.3, long: 2.4 })],
  stop: [glug(466, 0.7, 0, { to: 1.12 }), glug(330, 0.85, 104, { to: 0.98 }), glug(247, 1, 226, { to: 0.9, long: 1.5 })],
  // Kept: caught quickly, and it rings a little.
  clip: [skin(1200, 0.34, 0, 12), bubble(554, 0.7, 0, { up: 1.5 }), bubble(831, 0.8, 62, { up: 1.3, long: 3 }), bubble(1109, 0.22, 96, { up: 1.15, long: 4.5 })],
}
const notes = Object.fromEntries(Object.entries(voice).map(([cue, parts]) => [cue, parts.flat()]))
writeFileSync('src-tauri/looks/ocean/voice.json', `{\n${Object.entries(notes).map(([cue, list]) => `  ${JSON.stringify(cue)}: ${JSON.stringify(list)}`).join(',\n')}\n}\n`)
console.log('voice', Object.entries(notes).map(([cue, l]) => `${cue} ${l.length}`).join(', '))
