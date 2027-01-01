// A tube warming up: a soft hum with its octave, and a spark when something lights.
import { all, at, type Note, type Voice } from '../voice.ts'

const spark = (g: number): Note => ['noise', 1600, g * 0.3, 8, { a: 1, lp: 2800 }]
const tube = (f: number, g: number, d: number, a = 4): Note[] => [['triangle', f, g, d, { a, lp: 1500 }], ['sine', f * 2.003, g * 0.28, d * 0.8, { a }]]
const sweep = (f: number, to: number, g: number, d: number): Note[] => [['triangle', f, g, d, { a: 12, h: d * 0.3, to, gl: d * 0.5, lp: 1500 }], ['sine', f * 2, g * 0.2, d, { a: 14, h: d * 0.3, to: to * 2, gl: d * 0.5 }]]
export default {
  press: all(tube(330, 0.8, 58), spark(0.7)),
  release: all(tube(440, 0.5, 46), spark(0.3)),
  type: all(tube(392, 0.6, 36, 3), spark(0.6)),
  select: tube(494, 0.7, 75),
  on: sweep(330, 660, 0.8, 130),
  off: sweep(660, 330, 0.8, 130),
  add: all(tube(392, 0.7, 95), at(70, tube(494, 0.7, 95)), at(140, tube(587, 0.8, 130))),
  delete: sweep(620, 260, 0.8, 140),
  undo: sweep(260, 620, 0.8, 140),
  done: all(tube(440, 0.6, 130), at(90, tube(659, 0.7, 260, 8)), at(200, tube(880, 0.55, 520, 12))),
  error: all(tube(330, 0.8, 150), tube(349, 0.5, 150), at(150, tube(277, 0.8, 200)), at(150, tube(294, 0.5, 200))),
  start: all(tube(440, 0.7, 220, 8), at(130, tube(659, 0.7, 400, 12))),
  stop: all(tube(659, 0.7, 220, 8), at(130, tube(440, 0.7, 400, 12))),
  clip: all(spark(1.2), tube(659, 0.7, 140), at(60, tube(988, 0.7, 420, 8))),
} satisfies Voice
