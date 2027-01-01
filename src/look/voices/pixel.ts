// Pulses and a triangle on a 60 Hz clock, fading in 16 steps, after the sound chips of old consoles. Cut off at 2.4 kHz so nothing is shrill.
import { type Note, type Shape, type Voice } from '../voice.ts'

const F = 1000 / 60
const chip8 = (w: Note[0], f: number, g: number, d: number, o?: Shape): Note => [w, f, g, d, { a: 1, lp: 2400, steps: true, ...o }]
export default {
  press: [chip8('triangle', 440, 0.9, 2 * F, { to: 294, gl: F }), chip8('p25', 440, 0.15, F)],
  release: [chip8('triangle', 587, 0.6, 1.5 * F), chip8('p25', 587, 0.1, F)],
  type: [chip8('triangle', 523, 0.8, 1.5 * F), chip8('p25', 523, 0.12, F)],
  select: [chip8('p50', 587, 0.5, 2 * F)],
  on: [chip8('p25', 440, 0.6, 3 * F), chip8('p25', 659, 0.6, 5 * F, { at: 4 * F })],
  off: [chip8('p25', 659, 0.6, 3 * F), chip8('p25', 440, 0.6, 5 * F, { at: 4 * F })],
  add: [330, 440, 554].map((f, i) => chip8('p50', f, 0.6, i < 2 ? 3 * F : 5 * F, { at: i * 4 * F })),
  delete: [chip8('p25', 659, 0.6, 7 * F, { h: 3 * F, to: 220, gl: 8 * F })],
  undo: [chip8('p25', 220, 0.6, 5 * F, { h: 5 * F, to: 659, gl: 6 * F })],
  done: [440, 554, 659, 880].map((f, i) => chip8('p25', f, 0.6, i < 3 ? 4 * F : 16 * F, { at: i * 5 * F, h: i < 3 ? F : 3 * F })),
  error: [chip8('p50', 262, 0.7, 5 * F, { h: 3 * F, lp: 1600 }), chip8('p50', 220, 0.7, 7 * F, { at: 9 * F, h: 4 * F, lp: 1600 })],
  start: [chip8('p25', 330, 0.6, 5 * F, { h: 3 * F }), chip8('p25', 659, 0.6, 10 * F, { at: 8 * F, h: 5 * F })],
  stop: [chip8('p25', 659, 0.6, 5 * F, { h: 3 * F }), chip8('p25', 330, 0.6, 10 * F, { at: 8 * F, h: 5 * F })],
  clip: [chip8('p25', 659, 0.6, 3 * F, { h: F }), chip8('p25', 988, 0.6, 10 * F, { at: 4 * F, h: 3 * F })],
} satisfies Voice
