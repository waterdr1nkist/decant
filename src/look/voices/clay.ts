// Fired clay for taps, a marimba for tunes, and a felt mallet: a soft knock under every note.
import { BAR, POT, all, at, hit, type Note, type Voice } from '../voice.ts'

const felt = (g: number): Note => ['noise', 520, g * 0.35, 18, { q: 0.8, lp: 1400 }]
const pot = (f: number, g: number, d: number): Note[] => all(hit(POT, f, g, d), felt(g))
const mar = (f: number, g: number, d: number): Note[] => all(hit(BAR, f, g, d, { a: 3 }), felt(g))
export default {
  press: pot(311, 0.8, 78),
  release: pot(415, 0.5, 55),
  type: all(pot(349, 0.55, 42), ['noise', 480, 0.14, 12, { q: 0.8, lp: 1300 }]),
  select: pot(466, 0.6, 58),
  on: all(mar(392, 0.7, 110), at(70, mar(523, 0.8, 170))),
  off: all(mar(523, 0.7, 110), at(70, mar(392, 0.8, 170))),
  add: all(pot(311, 0.7, 90), at(70, pot(370, 0.7, 90)), at(140, pot(466, 0.8, 120))),
  delete: all(mar(466, 0.7, 110), at(80, mar(330, 0.8, 190))),
  undo: all(mar(330, 0.7, 110), at(80, mar(466, 0.8, 190))),
  done: all(mar(392, 0.7, 220), at(95, mar(523, 0.7, 260)), at(190, mar(659, 0.8, 400))),
  error: all(pot(294, 0.9, 100), at(140, pot(247, 0.9, 150))),
  start: all(mar(349, 0.8, 200), at(130, mar(523, 0.8, 360))),
  stop: all(mar(523, 0.8, 200), at(130, mar(349, 0.8, 360))),
  clip: all(mar(587, 0.8, 140), at(70, mar(784, 0.8, 300))),
} satisfies Voice
