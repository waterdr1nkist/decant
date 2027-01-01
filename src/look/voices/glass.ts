// Wine glasses and water. Struck glass rings at 1 : 2.32 : 4.25, and a drop is one note gliding up, because bubbles rise in pitch.
import { WINE_GLASS, all, at, hit, type Note, type Voice } from '../voice.ts'

const tap = (f: number, g: number, d: number): Note[] => all(hit(WINE_GLASS, f, g, d, { a: 2 }), ['sine', f * 3, g * 0.05, 170, { a: 4 }], ['noise', 1700, g * 0.22, 9, { a: 1, lp: 3000 }])
const ring = (f: number, g: number, d: number): Note[] => all(hit(WINE_GLASS, f, g, d, { a: 4 }), ['noise', 1700, g * 0.16, 10, { a: 1, lp: 3000 }])
const drop = (f: number, g: number, d: number): Note => ['sine', f, g, d, { a: 3, to: f * 1.7, gl: d / 2 }]
export default {
  press: tap(620, 0.8, 75),
  release: tap(830, 0.5, 50),
  type: [drop(560, 0.6, 46), ['noise', 1500, 0.1, 8, { a: 1, lp: 2800 }]],
  select: [drop(640, 0.7, 70)],
  on: all(drop(480, 0.8, 90), at(65, [drop(720, 0.8, 110)])),
  off: all(drop(720, 0.8, 90), at(65, [drop(480, 0.8, 110)])),
  add: all(drop(430, 0.7, 100), at(75, [drop(540, 0.7, 100)]), at(150, [drop(680, 0.8, 130)])),
  delete: [['sine', 680, 0.8, 130, { a: 5, h: 60, to: 260, gl: 110 }]],
  undo: [['sine', 260, 0.8, 130, { a: 70, h: 30, to: 680, gl: 40 }]],
  done: all(drop(560, 0.6, 90), at(70, ring(784, 0.7, 520)), at(190, ring(1047, 0.55, 700))),
  error: all(tap(440, 0.8, 130), tap(466, 0.5, 130), at(130, tap(370, 0.8, 180)), at(130, tap(392, 0.5, 180))),
  start: all(ring(523, 0.7, 260), at(130, ring(784, 0.7, 420))),
  stop: all(ring(784, 0.7, 260), at(130, ring(523, 0.7, 420))),
  clip: all(ring(1047, 0.6, 300), at(55, ring(1319, 0.6, 380))),
} satisfies Voice
