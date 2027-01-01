// A tape deck's keys: a small click where the finger lands, then the body of the machine about 9 ms later. Motors are a gliding triangle wave.
import { WINE_GLASS, PLATE, all, at, hit, type Note, type Voice } from '../voice.ts'

const click = (f: number, g: number, d = 9): Note => ['noise', f, g, d, { a: 1, q: 1.2, lp: 3000 }]
const thock = (f: number, g: number, d: number): Note[] => all(hit(PLATE, f, g, d, { a: 2 }), ['noise', 650, g * 0.4, 16, { a: 1, q: 0.8, lp: 1800 }])
const motor = (f: number, to: number, ms: number, g: number): Note[] => [['triangle', f, g, ms, { a: ms * 0.4, h: ms * 0.3, to, gl: ms * 0.6, lp: 1200 }], ['noise', f * 3, g * 0.4, ms, { a: ms * 0.4, h: ms * 0.3, to: to * 3, gl: ms * 0.6, lp: 2400 }]]
export default {
  press: all(click(1700, 0.5), at(9, thock(280, 0.8, 58))),
  release: all(click(2100, 0.4, 7), at(5, thock(380, 0.4, 34))),
  type: all(click(1900, 0.5, 7), at(4, thock(330, 0.7, 38))),
  select: all(click(1500, 0.5, 11), thock(460, 0.35, 28)),
  on: all(click(1500, 0.4), at(6, thock(300, 0.5, 45)), at(48, [click(2000, 0.5)], thock(430, 0.6, 50))),
  off: all(click(2000, 0.4), at(6, thock(430, 0.5, 45)), at(48, [click(1500, 0.5)], thock(300, 0.6, 55))),
  add: all(['noise', 800, 0.15, 80, { a: 30, to: 1300, lp: 2400 }], at(85, [click(1700, 0.5)], thock(294, 0.9, 80))),
  delete: all(['noise', 1500, 0.35, 100, { a: 12, h: 30, to: 550, gl: 80, q: 1.6, lp: 2400 }], at(105, thock(277, 0.8, 65))),
  undo: all(thock(277, 0.7, 50), at(30, [['noise', 550, 0.35, 100, { a: 40, h: 40, to: 1500, gl: 50, q: 1.6, lp: 2400 }]])),
  done: all(click(1700, 0.5), at(8, thock(294, 0.8, 75)), at(95, hit(WINE_GLASS, 1047, 0.32, 600, { a: 3 }))),
  error: all(thock(311, 0.9, 80), click(700, 0.5, 20), at(120, thock(262, 0.9, 110), [click(600, 0.5, 24)])),
  start: all(click(1700, 0.5), at(9, thock(294, 0.9, 75)), at(40, motor(233, 440, 260, 0.45))),
  stop: all(motor(440, 233, 170, 0.45), at(150, [click(1500, 0.5)], thock(277, 0.9, 85))),
  clip: all(click(2000, 0.6), thock(554, 0.6, 60), at(62, [click(1400, 0.6, 16)], thock(415, 0.8, 100))),
} satisfies Voice
