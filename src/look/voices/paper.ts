// Paper and pencil: nothing but noise. A stroke is 1,800 tiny impacts a second, and its band follows the speed of the pen.
import { all, at, type Note, type Voice } from '../voice.ts'

const stroke = (f: number, to: number, ms: number, g: number): Note => ['noise', f, g, ms, { a: ms * 0.3, h: ms * 0.3, to, gl: ms * 0.6, q: 3, lp: 2600, grain: 1800 }]
const sheet = (f: number, to: number, ms: number, g: number): Note => ['noise', f, g, ms, { a: ms * 0.4, to, gl: ms * 0.6, q: 1.2, lp: 2400 }]
const pat = (f: number, g: number, d: number): Note[] => [['noise', f, g, d, { q: 1.2, lp: 2400 }], ['noise', 320, g * 0.8, d * 1.6, { q: 1.2 }]]
export default {
  press: pat(950, 0.7, 26),
  release: pat(1250, 0.5, 18),
  type: [stroke(1050, 1500, 34, 0.7), ['noise', 420, 0.3, 16, { q: 1.2 }]],
  select: [sheet(900, 1300, 45, 0.7)],
  on: all([stroke(800, 1500, 70, 0.8)], at(75, pat(1400, 0.4, 22))),
  off: all([stroke(1500, 800, 70, 0.8)], at(75, pat(800, 0.4, 28))),
  add: all([sheet(800, 1400, 110, 0.6)], at(125, pat(700, 0.7, 45))),
  delete: all([stroke(1400, 900, 90, 0.7)], at(95, [stroke(1150, 750, 90, 0.7)]), at(190, [stroke(900, 560, 110, 0.7)])),
  undo: all([sheet(700, 1500, 150, 0.8)], at(165, pat(1300, 0.4, 24))),
  done: all([stroke(1500, 900, 80, 0.8)], at(130, [stroke(850, 1900, 170, 0.9)])),
  error: all(pat(620, 0.9, 70), at(130, pat(520, 0.9, 100))),
  start: all(pat(900, 0.6, 34), at(90, [stroke(900, 1800, 170, 0.8)])),
  stop: all([stroke(1800, 900, 170, 0.8)], at(210, pat(700, 0.7, 45))),
  clip: all([sheet(1100, 1900, 70, 0.8)], at(80, pat(1200, 0.9, 40)), at(125, pat(850, 0.8, 50))),
} satisfies Voice
