// Rounded tones close to the ones Windows 11 uses in its own apps.
import { all, at, type Note, type Voice } from '../voice.ts'

const soft = (f: number, g: number, d: number, a = 5): Note[] => [['sine', f, g, d, { a }], ['triangle', f * 2, g * 0.1, d / 2, { a, lp: 1800 }]]
export default {
  press: all(soft(370, 0.8, 60, 4), ['noise', 700, 0.08, 14, { a: 1, lp: 1500 }]),
  release: soft(494, 0.6, 48, 4),
  type: all(soft(415, 0.6, 34, 3), ['noise', 900, 0.14, 11, { a: 1, lp: 1600 }]),
  select: soft(440, 0.7, 56, 5),
  on: all(soft(440, 0.7, 80), at(60, soft(587, 0.8, 120))),
  off: all(soft(587, 0.7, 80), at(60, soft(440, 0.8, 120))),
  add: all(soft(392, 0.7, 90), at(70, soft(494, 0.8, 140))),
  delete: [['sine', 523, 0.8, 120, { a: 6, h: 70, to: 330, gl: 80 }]],
  undo: [['sine', 330, 0.8, 120, { a: 60, h: 40, to: 523, gl: 30 }]],
  done: all(soft(523, 0.7, 260, 8), at(120, soft(784, 0.7, 620, 10))),
  error: all(soft(330, 0.8, 140, 6), at(140, soft(277, 0.9, 230, 6))),
  start: all(soft(440, 0.7, 160, 6), at(130, soft(659, 0.8, 320, 8))),
  stop: all(soft(659, 0.7, 160, 6), at(130, soft(440, 0.8, 320, 8))),
  clip: all(soft(587, 0.7, 120, 4), at(70, soft(880, 0.8, 280, 6))),
} satisfies Voice
