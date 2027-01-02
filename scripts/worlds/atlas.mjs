// Draws everything in Star Atlas: the northern sky, the astrolabe, the dial round an empty page, and the sun and the moon.
// node scripts/worlds/atlas.mjs writes src/look/worlds/atlas.json.
// The stars are where they really are (J2000), and the astrolabe is worked out the way its makers did it, so it would tell the time at 52 degrees north.
import { writeFileSync } from 'node:fs'
import { chance, ribbon, smooth, star, straight, thin, trace } from './pen.mjs'

const { PI, sin, cos, tan, atan2, asin, hypot, sqrt, abs, round } = Math, RAD = PI / 180
const n1 = (v) => { const s = String(round(v * 10) / 10); return s === '-0' ? '0' : s }, xy = (p) => `${n1(p[0])} ${n1(p[1])}`
const polar = (r, a) => [r * cos(a), r * sin(a)]
const ring = (r, x = 0, y = 0) => `M${n1(x - r)} ${n1(y)}a${n1(r)} ${n1(r)} 0 1 0 ${n1(2 * r)} 0a${n1(r)} ${n1(r)} 0 1 0 ${n1(-2 * r)} 0z`
const arc = (r, a, b, x = 0, y = 0) => `M${n1(x + r * cos(a))} ${n1(y + r * sin(a))}A${n1(r)} ${n1(r)} 0 ${abs(b - a) > PI ? 1 : 0} ${b > a ? 1 : 0} ${n1(x + r * cos(b))} ${n1(y + r * sin(b))}`
const tick = (r1, r2, a) => `M${xy(polar(r1, a))}L${xy(polar(r2, a))}`
/** A star with any number of points, as a star is cut with a burin: straight sides, and every other ray shorter if asked. */
function rays(x, y, r, points, { inner = 0.38, short = 1, turn = -PI / 2, digits = 1 } = {}) {
  const pts = []
  for (let k = 0; k < points * 2; k++) pts.push([x + (k % 2 ? r * inner : k % 4 ? r * short : r) * cos(turn + (k * PI) / points), y + (k % 2 ? r * inner : k % 4 ? r * short : r) * sin(turn + (k * PI) / points)])
  return straight(pts, true, digits)
}

// ---------------------------------------------------------------- numerals
/** I, V and X cut with a flat graver: thick going down to the right, a hair going up, with a serif at each end. Drawn round the middle of the number. */
function roman(num, high = 10) {
  const text = [[10, 'X'], [9, 'IX'], [5, 'V'], [4, 'IV'], [1, 'I']].reduce((s, [v, t]) => { while (num >= v) { s += t; num -= v } return s }, ''), W = { I: 0.36, V: 0.78, X: 0.8 }, thick = 0.17, hair = 0.055, serif = 0.11
  const long = [...text].reduce((s, c) => s + W[c], 0), out = []
  const bar = (x1, y1, x2, y2, w) => { const l = hypot(x2 - x1, y2 - y1), u = (-(y2 - y1) / l) * w / 2, v = ((x2 - x1) / l) * w / 2; out.push([[x1 + u, y1 + v], [x2 + u, y2 + v], [x2 - u, y2 - v], [x1 - u, y1 - v]]) }
  const foot = (x, y, w) => out.push([[x - w, y - hair * 0.7], [x + w, y - hair * 0.7], [x + w, y + hair * 0.7], [x - w, y + hair * 0.7]])
  let x = -long / 2
  for (const c of text) {
    const m = x + W[c] / 2, a = 0.27
    if (c === 'I') { bar(m, -0.5, m, 0.5, thick); foot(m, -0.5, serif * 1.45); foot(m, 0.5, serif * 1.45) }
    if (c === 'V') { bar(m - a, -0.5, m + 0.01, 0.5, thick); bar(m + a, -0.5, m + 0.02, 0.5, hair * 1.5); foot(m - a, -0.5, serif * 1.3); foot(m + a, -0.5, serif * 1.1) }
    if (c === 'X') { bar(m - a, -0.5, m + a, 0.5, thick); bar(m + a, -0.5, m - a, 0.5, hair * 1.5); for (const [u, v] of [[-a, -0.5], [a, -0.5], [-a, 0.5], [a, 0.5]]) foot(m + u, v, serif * 1.15) }
    x += W[c]
  }
  return out.map((p) => p.map(([u, v]) => [u * high, v * high]))
}
/** A number standing on a ring, with its head outwards. */
const onRing = (num, r, a, high, digits = 1) => roman(num, high).map((p) => straight(p.map(([x, y]) => { const t = a + PI / 2; return [r * cos(a) + x * cos(t) - y * sin(t), r * sin(a) + x * sin(t) + y * cos(t)] }), true, digits)).join('')

// ---------------------------------------------------------------- the sky
// Right ascension in hours and minutes, declination in degrees, magnitude, and the letter Bayer gave it in 1603.
const SKY = {
  ursaMajor: { stars: { a: [11, 3.7, 61.75, 1.79, 'α'], b: [11, 1.8, 56.38, 2.37, 'β'], g: [11, 53.8, 53.69, 2.44, 'γ'], d: [12, 15.4, 57.03, 3.31, 'δ'], e: [12, 54, 55.96, 1.77, 'ε'], z: [13, 23.9, 54.93, 2.27, 'ζ'], h: [13, 47.5, 49.31, 1.86, 'η'], o: [8, 30.3, 60.72, 3.36, 'ο'], i23: [9, 31.5, 63.06, 3.67], u: [9, 51, 59.04, 3.8], t: [9, 32.9, 51.68, 3.17, 'θ'], i: [8, 59.2, 48.04, 3.14, 'ι'], k: [9, 3.6, 47.16, 3.6], p: [11, 9.7, 44.5, 3.01, 'ψ'], l: [10, 17.1, 42.91, 3.45, 'λ'], m: [10, 22.3, 41.5, 3.05, 'μ'], x: [11, 46.1, 47.78, 3.71], n: [11, 18.5, 33.09, 3.48, 'ν'], xi: [11, 18.2, 31.53, 3.79, 'ξ'] }, lines: 'a-b-g-d-a d-e-z-h a-i23-o-u-b u-t-i t-k g-x-n-xi x-p-m-l' },
  ursaMinor: { stars: { a: [2, 31.8, 89.26, 1.98, 'α'], d: [17, 32.2, 86.59, 4.36], e: [16, 46, 82.04, 4.23], z: [15, 44.1, 77.79, 4.32], h: [16, 17.5, 75.76, 4.95], g: [15, 20.7, 71.83, 3.05, 'γ'], b: [14, 50.7, 74.16, 2.08, 'β'] }, lines: 'a-d-e-z-h-g-b-z' },
  draco: { stars: { g: [17, 56.6, 51.49, 2.23, 'γ'], b: [17, 30.4, 52.3, 2.79, 'β'], n: [17, 32.2, 55.18, 4.88], x: [17, 53.5, 56.87, 3.75, 'ξ'], d: [19, 12.6, 67.66, 3.07, 'δ'], e: [19, 48.2, 70.27, 3.83], c: [18, 21.1, 72.73, 3.57], z: [17, 8.8, 65.71, 3.17, 'ζ'], h: [16, 24, 61.51, 2.74, 'η'], t: [16, 1.9, 58.57, 4.01], i: [15, 24.9, 58.97, 3.29, 'ι'], a: [14, 4.4, 64.38, 3.65, 'α'], k: [12, 33.5, 69.79, 3.87], l: [11, 31.4, 69.33, 3.84, 'λ'] }, lines: 'g-b-n-x-g x-d-e-c-z-h-t-i-a-k-l' },
  cassiopeia: { stars: { b: [0, 9.2, 59.15, 2.27, 'β'], a: [0, 40.5, 56.54, 2.23, 'α'], g: [0, 56.7, 60.72, 2.47, 'γ'], d: [1, 25.8, 60.24, 2.68, 'δ'], e: [1, 54.4, 63.67, 3.38, 'ε'] }, lines: 'b-a-g-d-e' },
  cepheus: { stars: { a: [21, 18.6, 62.59, 2.51, 'α'], b: [21, 28.7, 70.56, 3.23, 'β'], g: [23, 39.3, 77.63, 3.21, 'γ'], i: [22, 49.7, 66.2, 3.52, 'ι'], z: [22, 10.9, 58.2, 3.35, 'ζ'] }, lines: 'a-b-g-i-z-a b-i' },
  cygnus: { stars: { a: [20, 41.4, 45.28, 1.25, 'α'], g: [20, 22.2, 40.26, 2.23, 'γ'], e: [20, 46.2, 33.97, 2.48, 'ε'], d: [19, 45, 45.13, 2.87, 'δ'], b: [19, 30.7, 27.96, 3.05, 'β'], h: [19, 56.3, 35.08, 3.89, 'η'], z: [21, 12.9, 30.23, 3.21, 'ζ'], i: [19, 29.7, 51.73, 3.76, 'ι'], k: [19, 17.1, 53.37, 3.8, 'κ'] }, lines: 'a-g-h-b g-e-z g-d-i-k' },
  lyra: { stars: { a: [18, 36.9, 38.78, 0.03, 'α'], e: [18, 44.3, 39.67, 4.6], z: [18, 44.8, 37.6, 4.36], d: [18, 54.5, 36.9, 4.3], g: [18, 58.9, 32.69, 3.24, 'γ'], b: [18, 50.1, 33.36, 3.52, 'β'] }, lines: 'a-e-z-a z-d-g-b-z' },
  aquila: { stars: { a: [19, 50.8, 8.87, 0.76, 'α'], g: [19, 46.3, 10.61, 2.72, 'γ'], b: [19, 55.3, 6.41, 3.71, 'β'], z: [19, 5.4, 13.86, 2.99, 'ζ'], d: [19, 25.5, 3.11, 3.36, 'δ'], l: [19, 6.2, -4.88, 3.43, 'λ'], t: [20, 11.3, -0.82, 3.24, 'θ'] }, lines: 'g-a-b g-z-d-l a-d b-t' },
  delphinus: { stars: { e: [20, 33.2, 11.3, 4.03, 'ε'], b: [20, 37.5, 14.6, 3.63, 'β'], a: [20, 39.6, 15.91, 3.77, 'α'], g: [20, 46.7, 16.12, 3.87, 'γ'], d: [20, 43.5, 15.07, 4.43] }, lines: 'e-b-a-g-d-b' },
  sagitta: { stars: { g: [19, 58.8, 19.49, 3.51, 'γ'], d: [19, 47.4, 18.53, 3.82], a: [19, 40.1, 18.01, 4.39], b: [19, 41, 17.48, 4.39] }, lines: 'g-d-a d-b' },
  hercules: { stars: { b: [16, 30.2, 21.49, 2.77, 'β'], z: [16, 41.3, 31.6, 2.81, 'ζ'], h: [16, 42.9, 38.92, 3.53, 'η'], p: [17, 15, 36.81, 3.16, 'π'], e: [17, 0.3, 30.93, 3.92, 'ε'], d: [17, 15, 24.84, 3.14, 'δ'], a: [17, 14.6, 14.39, 3.06, 'α'], g: [16, 21.9, 19.15, 3.75], m: [17, 46.5, 27.72, 3.42, 'μ'], x: [17, 57.8, 29.25, 3.7], t: [17, 56.3, 37.25, 3.86, 'θ'], i: [17, 39.5, 46.01, 3.8, 'ι'], s: [16, 34.1, 42.44, 4.2], ta: [16, 19.7, 46.31, 3.89, 'τ'] }, lines: 'b-z-h-p-e-z e-d-a d-m-x p-t-i h-s-ta b-g' },
  corona: { stars: { t: [15, 32.9, 31.36, 4.14], b: [15, 27.8, 29.11, 3.68, 'β'], a: [15, 34.7, 26.71, 2.23, 'α'], g: [15, 42.7, 26.3, 3.84, 'γ'], d: [15, 49.6, 26.07, 4.63], e: [15, 57.6, 26.88, 4.15, 'ε'], i: [16, 1.4, 29.85, 4.99] }, lines: 't-b-a-g-d-e-i' },
  bootes: { stars: { a: [14, 15.7, 19.18, -0.05, 'α'], e: [14, 45, 27.07, 2.37, 'ε'], d: [15, 15.5, 33.31, 3.47, 'δ'], b: [15, 1.9, 40.39, 3.5, 'β'], g: [14, 32.1, 38.31, 3.03, 'γ'], r: [14, 31.8, 30.37, 3.58, 'ρ'], h: [13, 54.7, 18.4, 2.68, 'η'], z: [14, 41.1, 13.73, 3.78, 'ζ'] }, lines: 'a-e-d-b-g-r-a a-h a-z' },
  canes: { stars: { a: [12, 56, 38.32, 2.9, 'α'], b: [12, 33.7, 41.36, 4.26, 'β'] }, lines: 'a-b' },
  coma: { stars: { a: [13, 10, 17.53, 4.32], b: [13, 11.9, 27.88, 4.26, 'β'], g: [12, 26.9, 28.27, 4.36] }, lines: 'a-b-g' },
  leo: { stars: { a: [10, 8.4, 11.97, 1.35, 'α'], h: [10, 7.3, 16.76, 3.52, 'η'], g: [10, 20, 19.84, 2.1, 'γ'], z: [10, 16.7, 23.42, 3.44, 'ζ'], m: [9, 52.8, 26.01, 3.88, 'μ'], e: [9, 45.9, 23.77, 2.98, 'ε'], d: [11, 14.1, 20.52, 2.56, 'δ'], t: [11, 14.2, 15.43, 3.34, 'θ'], b: [11, 49.1, 14.57, 2.13, 'β'] }, lines: 'a-h-g-z-m-e g-d-b-t-a d-t' },
  cancer: { stars: { b: [8, 16.5, 9.19, 3.52, 'β'], d: [8, 44.7, 18.15, 3.94, 'δ'], g: [8, 43.3, 21.47, 4.66, 'γ'], i: [8, 46.7, 28.76, 4.02, 'ι'], a: [8, 58.5, 11.86, 4.25, 'α'] }, lines: 'b-d-g-i d-a' },
  gemini: { stars: { a: [7, 34.6, 31.89, 1.58, 'α'], b: [7, 45.3, 28.03, 1.14, 'β'], g: [6, 37.7, 16.4, 1.93, 'γ'], m: [6, 23, 22.51, 2.88, 'μ'], h: [6, 14.9, 22.51, 3.28, 'η'], e: [6, 43.9, 25.13, 2.98, 'ε'], t: [7, 11.1, 30.25, 4.41], d: [7, 20.1, 21.98, 3.53, 'δ'], z: [7, 4.1, 20.57, 3.79, 'ζ'], k: [7, 44.4, 24.4, 3.57, 'κ'], l: [7, 18.1, 16.54, 3.58, 'λ'], x: [6, 45.3, 12.9, 3.35, 'ξ'], n: [6, 29, 20.21, 4.15], th: [6, 52.8, 33.96, 3.6, 'θ'] }, lines: 'a-t-e-m-h e-n t-th b-d-z-g d-l-x b-k a-b' },
  canisMinor: { stars: { a: [7, 39.3, 5.22, 0.38, 'α'], b: [7, 27.2, 8.29, 2.89, 'β'] }, lines: 'a-b' },
  canisMajor: { stars: { a: [6, 45.1, -16.72, -1.46, 'α'], b: [6, 22.7, -17.96, 1.98, 'β'], o: [7, 3, -23.83, 3.02], d: [7, 8.4, -26.39, 1.84, 'δ'], e: [6, 58.6, -28.97, 1.5, 'ε'] }, lines: 'b-a-o-d-e' },
  orion: { stars: { a: [5, 55.2, 7.41, 0.5, 'α'], b: [5, 14.5, -8.2, 0.13, 'β'], g: [5, 25.1, 6.35, 1.64, 'γ'], d: [5, 32, -0.3, 2.23, 'δ'], e: [5, 36.2, -1.2, 1.7, 'ε'], z: [5, 40.8, -1.94, 1.77, 'ζ'], k: [5, 47.8, -9.67, 2.09, 'κ'], l: [5, 35.1, 9.93, 3.33, 'λ'], i: [5, 35.4, -5.91, 2.77], p1: [4, 54.9, 10.15, 4.65], p2: [4, 50.6, 8.9, 4.36], p3: [4, 49.8, 6.96, 3.19, 'π'], p4: [4, 51.2, 5.61, 3.69], p5: [4, 54.3, 2.44, 3.72], p6: [4, 58.5, 1.71, 4.47], m: [6, 2.4, 9.65, 4.12, 'μ'], x: [6, 11.9, 14.21, 4.48, 'ξ'], n: [6, 7.6, 14.77, 4.42], c1: [5, 54.4, 20.28, 4.41, 'χ'], c2: [6, 3.9, 20.14, 4.63] }, lines: 'a-l-g-d-e-z-a d-b-k-z g-p3 p1-p2-p3-p4-p5-p6 a-m-x-c2 m-n-c1' },
  taurus: { stars: { a: [4, 35.9, 16.51, 0.85, 'α'], t: [4, 28.7, 15.87, 3.4], g: [4, 19.8, 15.63, 3.65, 'γ'], d: [4, 22.9, 17.54, 3.76], e: [4, 28.6, 19.18, 3.53, 'ε'], z: [5, 37.6, 21.14, 3, 'ζ'], b: [5, 26.3, 28.61, 1.65, 'β'], l: [4, 0.7, 12.49, 3.47, 'λ'], o: [3, 24.8, 9.03, 3.6, 'ο'] }, lines: 'z-a-t-g-d-e-b g-l-o' },
  // The Pleiades, of which the one on the left is Atlas.
  pleiades: { stars: { h: [3, 47.5, 24.11, 2.87], at: [3, 49.2, 24.05, 3.63], el: [3, 44.9, 24.11, 3.7], ma: [3, 45.8, 24.37, 3.87], me: [3, 46.3, 23.95, 4.18], ta: [3, 45.2, 24.47, 4.3] }, lines: '' },
  auriga: { stars: { a: [5, 16.7, 46, 0.08, 'α'], b: [5, 59.5, 44.95, 1.9, 'β'], t: [5, 59.7, 37.21, 2.62, 'θ'], el: [5, 26.3, 28.61, 1.65], i: [4, 57, 33.17, 2.69, 'ι'], h: [5, 6.5, 41.23, 3.17, 'η'], e: [5, 2, 43.82, 2.99, 'ε'], d: [5, 59.5, 54.28, 3.72, 'δ'] }, lines: 'a-b-t-el-i-h-e-a a-d-b' },
  perseus: { stars: { a: [3, 24.3, 49.86, 1.79, 'α'], b: [3, 8.2, 40.96, 2.12, 'β'], g: [3, 4.8, 53.51, 2.93, 'γ'], h: [2, 50.7, 55.9, 3.76, 'η'], d: [3, 42.9, 47.79, 3.01, 'δ'], e: [3, 57.9, 40.01, 2.89, 'ε'], x: [3, 59, 35.79, 4.04, 'ξ'], z: [3, 54.1, 31.88, 2.85, 'ζ'], r: [3, 5.2, 38.84, 3.39, 'ρ'], k: [3, 9.5, 44.86, 3.8] }, lines: 'h-g-a-d-e-x-z a-k-b-r' },
  andromeda: { stars: { a: [0, 8.4, 29.09, 2.06, 'α'], d: [0, 39.3, 30.86, 3.27, 'δ'], b: [1, 9.7, 35.62, 2.05, 'β'], g: [2, 3.9, 42.33, 2.26, 'γ'], m: [0, 56.8, 38.5, 3.87, 'μ'], n: [0, 49.8, 41.08, 4.53, 'ν'] }, lines: 'a-d-b-g b-m-n' },
  pegasus: { stars: { a: [23, 4.8, 15.21, 2.48, 'α'], b: [23, 3.8, 28.08, 2.42, 'β'], g: [0, 13.2, 15.18, 2.83, 'γ'], an: [0, 8.4, 29.09, 2.06], e: [21, 44.2, 9.88, 2.39, 'ε'], t: [22, 10.2, 6.2, 3.53, 'θ'], z: [22, 41.5, 10.83, 3.4, 'ζ'], h: [22, 43, 30.22, 2.94, 'η'], i: [22, 7, 25.35, 3.76, 'ι'], k: [21, 44.6, 25.65, 4.13, 'κ'], m: [22, 50, 24.6, 3.48, 'μ'] }, lines: 'a-b-an-g-a a-z-t-e b-h b-m-i-k' },
  triangulum: { stars: { a: [1, 53.1, 29.58, 3.41, 'α'], b: [2, 9.5, 34.99, 3, 'β'], g: [2, 17.3, 33.85, 4.01] }, lines: 'a-b-g-a' },
  aries: { stars: { a: [2, 7.2, 23.46, 2, 'α'], b: [1, 54.6, 20.81, 2.64, 'β'], g: [1, 53.5, 19.29, 3.88, 'γ'], n: [2, 50, 27.26, 3.63] }, lines: 'g-b-a-n' },
  pisces: { stars: { ph: [1, 13.7, 24.58, 4.67], et: [1, 31.5, 15.35, 3.62, 'η'], o: [1, 45.4, 9.16, 4.26], a: [2, 2, 2.76, 3.82, 'α'], n: [1, 41.4, 5.49, 4.45], e: [1, 2.9, 7.89, 4.27, 'ε'], d: [0, 48.7, 7.59, 4.44], w: [23, 59.3, 6.86, 4.03, 'ω'], i: [23, 39.9, 5.63, 4.13, 'ι'], t: [23, 28, 6.38, 4.27], g: [23, 17.2, 3.28, 3.7, 'γ'], k: [23, 26.9, 1.26, 4.95], l: [23, 42, 1.78, 4.49] }, lines: 'ph-et-o-a-n-e-d-w-i-t-g-k-l-i' },
  cetus: { stars: { a: [3, 2.3, 4.09, 2.53, 'α'], g: [2, 43.3, 3.24, 3.47, 'γ'], d: [2, 39.5, 0.33, 4.07], o: [2, 19.3, -2.98, 3.04, 'ο'], z: [1, 51.5, -10.33, 3.73, 'ζ'], t: [1, 24, -8.18, 3.6, 'θ'], h: [1, 8.6, -10.18, 3.45, 'η'], i: [0, 19.4, -8.82, 3.56, 'ι'], b: [0, 43.6, -17.99, 2.04, 'β'], ta: [1, 44.1, -15.94, 3.49, 'τ'], x: [2, 28.2, 8.46, 4.28], m: [2, 44.9, 10.11, 4.27] }, lines: 'a-g-d-o-z-t-h-i-b-ta-z g-x-m-a' },
  virgo: { stars: { a: [13, 25.2, -11.16, 0.97, 'α'], g: [12, 41.7, -1.45, 2.74, 'γ'], d: [12, 55.6, 3.4, 3.38, 'δ'], e: [13, 2.2, 10.96, 2.83, 'ε'], b: [11, 50.7, 1.76, 3.61, 'β'], h: [12, 19.9, -0.67, 3.89, 'η'], z: [13, 34.7, -0.6, 3.37, 'ζ'], t: [13, 9.9, -5.54, 4.38], ta: [14, 1.6, 1.54, 4.26], n: [14, 46.2, 1.89, 3.73] }, lines: 'b-h-g-d-e g-t-a-z-d z-ta-n' },
  libra: { stars: { a: [14, 50.9, -16.04, 2.75, 'α'], b: [15, 17, -9.38, 2.61, 'β'], g: [15, 35.5, -14.79, 3.91, 'γ'] }, lines: 'a-b-g-a' },
  ophiuchus: { stars: { a: [17, 34.9, 12.56, 2.08, 'α'], b: [17, 43.5, 4.57, 2.77, 'β'], k: [16, 57.7, 9.38, 3.2, 'κ'], d: [16, 14.3, -3.69, 2.74, 'δ'], e: [16, 18.3, -4.69, 3.24, 'ε'], z: [16, 37.2, -10.57, 2.56, 'ζ'], h: [17, 10.4, -15.72, 2.43, 'η'], l: [16, 30.9, 1.98, 3.82] }, lines: 'a-k-l-d-e-z-h-b-a b-k' },
  serpens: { stars: { b: [15, 46.2, 15.42, 3.67, 'β'], g: [15, 56.5, 15.66, 3.85, 'γ'], k: [15, 48.7, 18.14, 4.09], d: [15, 34.8, 10.54, 3.8, 'δ'], a: [15, 44.3, 6.43, 2.65, 'α'], e: [15, 50.8, 4.48, 3.71, 'ε'], m: [15, 49.6, -3.43, 3.54, 'μ'] }, lines: 'b-k-g-b-d-a-e-m' },
  hydra: { stars: { a: [9, 27.6, -8.66, 1.98, 'α'], t: [9, 14.4, 2.31, 3.88, 'θ'], z: [8, 55.4, 5.95, 3.11, 'ζ'], e: [8, 46.8, 6.42, 3.38, 'ε'], d: [8, 37.7, 5.7, 4.16], s: [8, 38.8, 3.34, 4.44], h: [8, 43.2, 3.4, 4.3] }, lines: 'a-t-z-e-d-s-h-z' },
  aquarius: { stars: { a: [22, 5.8, -0.32, 2.94, 'α'], b: [21, 31.6, -5.57, 2.89, 'β'], g: [22, 21.7, -1.39, 3.84, 'γ'], z: [22, 28.8, -0.02, 3.65, 'ζ'], h: [22, 35.4, -0.12, 4.02], l: [22, 52.6, -7.58, 3.73, 'λ'], d: [22, 54.6, -15.82, 3.27, 'δ'], e: [20, 47.7, -9.5, 3.77, 'ε'] }, lines: 'e-b-a-g-z-h-l-d' },
  lynx: { stars: { a: [9, 21.1, 34.39, 3.13, 'α'], b: [9, 18.8, 36.8, 3.82], c: [8, 22.8, 43.19, 4.25], d: [7, 26.7, 49.21, 4.64] }, lines: 'a-b-c-d' },
}
const E = 430 // how far the equator is from the pole, on the chart
/** Seen from inside, as the sky is: the hours go round with the clock. `turn` is where noon ends up. */
const TURN = -124 * RAD, far = (dec) => E * tan(((90 - dec) / 2) * RAD), at = (ra, dec) => polar(far(dec), ra * 15 * RAD + TURN)

const all = [], joins = []
for (const c of Object.values(SKY)) {
  const here = Object.fromEntries(Object.entries(c.stars).map(([k, [h, m, dec, mag, letter]]) => [k, { p: at(h + m / 60, dec), mag, letter }]))
  for (const s of Object.values(here)) if (!all.some((o) => hypot(o.p[0] - s.p[0], o.p[1] - s.p[1]) < 0.5)) all.push(s)
  for (const run of c.lines.split(' ').filter(Boolean)) { const k = run.split('-'); for (let i = 1; i < k.length; i++) joins.push([here[k[i - 1]], here[k[i]]]) }
}
const SIZE = [[0.7, 9.2], [1.7, 7.4], [2.6, 5.8], [3.5, 4.3], [4.2, 2.9], [9, 1.9]], size = (mag) => SIZE.find(([m]) => mag <= m)[1]
/** Lines stop short of the stars they join, as they do on a printed chart. */
const lines = joins.map(([a, b]) => { const dx = b.p[0] - a.p[0], dy = b.p[1] - a.p[1], l = hypot(dx, dy), u = size(a.mag) + 2.2, v = size(b.mag) + 2.2; return l < u + v + 2 ? '' : `M${n1(a.p[0] + (dx / l) * u)} ${n1(a.p[1] + (dy / l) * u)}L${n1(b.p[0] - (dx / l) * v)} ${n1(b.p[1] - (dy / l) * v)}` }).join('')
/** Each magnitude has a shape of its own: eight rays, then six, then five, then four, and a dot for the faintest. */
const shape = ({ p: [x, y], mag }) => { const r = size(mag); return mag <= 0.7 ? rays(x, y, r, 8, { inner: 0.42, short: 0.62 }) : mag <= 1.7 ? rays(x, y, r, 8, { inner: 0.44, short: 0.66 }) : mag <= 2.6 ? rays(x, y, r, 6, { inner: 0.42 }) : mag <= 3.5 ? rays(x, y, r, 5, { inner: 0.42 }) : mag <= 4.2 ? rays(x, y, r, 4, { inner: 0.4 }) : ring(r * 0.55, x, y) }
const stars = { bright: all.filter((s) => s.mag <= 1.7).map(shape).join(''), small: all.filter((s) => s.mag > 1.7).map(shape).join(''), halo: all.filter((s) => s.mag <= 0.9).map((s) => ring(size(s.mag) + 2.6, ...s.p)).join('') }
/** A letter goes where it's furthest from every line and star round it. */
const letters = all.filter((s) => s.letter).map((s) => {
  const r = size(s.mag) + 6.2, gap = (q) => Math.min(...all.filter((o) => o !== s).map((o) => hypot(o.p[0] - q[0], o.p[1] - q[1]) - size(o.mag)), ...joins.map(([a, b]) => { const dx = b.p[0] - a.p[0], dy = b.p[1] - a.p[1], t = Math.max(0, Math.min(1, ((q[0] - a.p[0]) * dx + (q[1] - a.p[1]) * dy) / (dx * dx + dy * dy || 1))); return hypot(a.p[0] + dx * t - q[0], a.p[1] + dy * t - q[1]) }))
  const best = Array.from({ length: 16 }, (_, k) => { const a = (k * PI) / 8, q = [s.p[0] + r * cos(a), s.p[1] + r * sin(a)]; return [gap(q), q] }).sort((a, b) => b[0] - a[0])[0]
  return best[0] > 4 ? [+n1(best[1][0]), +n1(best[1][1]), s.letter] : null
}).filter(Boolean)
/** The ones that twinkle: bright, and far enough apart that no two are looked at together. */
const twinkle = all.filter((s) => s.mag <= 1.3).map((s) => [+n1(s.p[0]), +n1(s.p[1]), size(s.mag)])

/** The Milky Way, pricked into the plate dot by dot. It runs where it really does, along the galactic plane. */
const galaxy = (() => {
  const r = chance('milky way'), pole = [192.859 * RAD, 27.128 * RAD], node = 122.932 * RAD, dots = []
  const gauss = () => sqrt(-2 * Math.log(1 - r())) * cos(2 * PI * r())
  for (let k = 0; k < 9000 && dots.length < 1500; k++) {
    const l = r() * 2 * PI, rift = l < 1.4 || l > 5.9 ? 0.5 + 0.5 * abs(sin(l * 9)) : 1, b = gauss() * (5.2 + 2.6 * sin(l * 3 + 1)) * RAD
    if (r() > rift) continue
    const dec = asin(sin(b) * sin(pole[1]) + cos(b) * cos(pole[1]) * cos(node - l)), ra = pole[0] + atan2(cos(b) * sin(node - l), sin(b) * cos(pole[1]) - cos(b) * sin(pole[1]) * cos(node - l))
    if (dec < -32 * RAD) continue
    const p = at(ra / RAD / 15, dec / RAD)
    if (dots.every((q) => abs(q[0] - p[0]) + abs(q[1] - p[1]) > 4.4)) dots.push(p)
  }
  return dots.map((p) => `M${xy(p)}h0`).join('')
})()

const OUT = -38, hours = Array.from({ length: 24 }, (_, h) => h)
const grid = {
  // Every hour reaches in as far as 80 degrees, and only every sixth goes on to the pole.
  hours: hours.map((h) => { const a = h * 15 * RAD + TURN; return `M${xy(polar(h % 6 ? far(80) : 0, a))}L${xy(polar(far(OUT), a))}` }).join(''),
  circles: [80, 70, 60, 50, 40, 30, 20, 10, -10, -20, -30].map((d) => ring(far(d))).join(''),
  equator: ring(far(0)) + ring(far(-1.1)) + Array.from({ length: 180 }, (_, k) => tick(far(-1.1), far(k % 5 ? -2.2 : -3.2), k * 2 * RAD + TURN)).join(''),
  tropic: ring(far(23.44)),
  // The sun's road. Stereographic circles stay circles, so it's one too, off to one side.
  ecliptic: (() => { const m = (E * (tan(56.72 * RAD) - tan(33.28 * RAD))) / 2, R = (E * (tan(56.72 * RAD) + tan(33.28 * RAD))) / 2, [x, y] = polar(m, 18 * 15 * RAD + TURN); return ring(R, x, y) + ring(R + 5, x, y) + Array.from({ length: 72 }, (_, k) => { const l = k * 5 * RAD, dec = asin(sin(l) * sin(23.44 * RAD)), ra = atan2(sin(l) * cos(23.44 * RAD), cos(l)), p = polar(E * tan((PI / 2 - dec) / 2), ra + TURN), d = hypot(p[0] - x, p[1] - y); return `M${xy(p)}L${n1(x + ((p[0] - x) / d) * (R + (k % 6 ? 5 : 10)))} ${n1(y + ((p[1] - y) / d) * (R + (k % 6 ? 5 : 10)))}` }).join('') })(),
  numbers: hours.map((h) => onRing(h || 24, far(-5.6), h * 15 * RAD + TURN, 9)).join(''),
}

// ---------------------------------------------------------------- the astrolabe
const Q = 197, CAP = Q * tan(56.72 * RAD), CAN = Q * tan(33.28 * RAD), LAT = 52 * RAD
/** The plate under the net: circles of equal height above the horizon and the directions between them, for 52 degrees north, all inside Capricorn. */
const plate = (() => {
  const circle = (x, y, r, keep = () => true) => { const pts = Array.from({ length: 721 }, (_, k) => [x + r * cos((k * PI) / 360), y + r * sin((k * PI) / 360)]), start = pts.findIndex((p, i) => !(hypot(...p) <= CAP && keep(p)) && i); const turned = start > 0 ? [...pts.slice(start), ...pts.slice(1, start + 1)] : pts; const out = []; let now = null; for (const p of turned) { if (hypot(...p) <= CAP && keep(p)) { if (!now) out.push((now = [])); now.push(p) } else now = null } return out.filter((s) => s.length > 2).map((s) => smooth(thin(s, 0.06), false, 1)).join('') }
  const horizon = [0, -Q * cos(LAT) / sin(LAT), Q / sin(LAT)], above = ([x, y]) => hypot(x, y - horizon[1]) <= horizon[2] + 0.01
  const heights = Array.from({ length: 14 }, (_, k) => (k + 1) * 6).map((a) => circle(0, (-Q * cos(LAT)) / (sin(LAT) + sin(a * RAD)), (Q * cos(a * RAD)) / (sin(LAT) + sin(a * RAD))))
  const zenith = -Q * tan((PI / 2 - LAT) / 2), nadir = Q * tan((PI / 2 + LAT) / 2), mid = (zenith + nadir) / 2, half = (nadir - zenith) / 2
  const ways = [-75, -60, -45, -30, -15, 0, 15, 30, 45, 60, 75].map((a) => circle(half * tan(a * RAD), mid, half / cos(a * RAD), above))
  // The hours of the night, which were longer in winter: each divides the time from sunset to sunrise in twelve, whatever the season.
  const night = Array.from({ length: 11 }, (_, k) => smooth(Array.from({ length: 13 }, (_, i) => { const dec = (-23.44 + (i * 46.88) / 12) * RAD, h = Math.acos(-tan(LAT) * tan(dec)), a = h + ((2 * PI - 2 * h) * (k + 1)) / 12; return polar(Q * tan((PI / 2 - dec) / 2), -PI / 2 + a) }), false, 1))
  return { heights: heights.filter((_, k) => k % 5 !== 4).join(''), tens: heights.filter((_, k) => k % 5 === 4).join('') + circle(...horizon), ways: ways.join(''), night: night.join(''), circles: ring(Q) + ring(CAN), cross: `M0 ${n1(-CAP)}V${n1(CAP)}M${n1(-CAP)} 0H${n1(CAP)}` }
})()
/** Its rim, with the hours twice round and a mark for every degree. */
const L1 = CAP + 4, L2 = L1 + 27, L3 = L2 + 12, L4 = L3 + 5
const limb = {
  body: ring(L4), rings: ring(L1) + ring(L2) + ring(L3), edge: ring(L4) + ring(CAP),
  ticks: Array.from({ length: 360 }, (_, k) => (k % 5 ? tick(L2, L2 + 5, k * RAD) : '')).join(''), fives: Array.from({ length: 72 }, (_, k) => tick(L2, k % 2 ? L2 + 8 : L3, k * 5 * RAD)).join('') + hours.map((h) => tick(L1, L1 + 3.5, h * 15 * RAD + 7.5 * RAD)).join(''),
  numbers: hours.map((h) => onRing((h % 12) + 1, (L1 + L2) / 2, (h + 1) * 15 * RAD - PI / 2, 12.5)).join(''),
}
/** The net of stars that turns over the plate. Seen from outside, as a globe is, so the hours run the other way. */
const net = (() => {
  const on = (ra, dec) => polar(Q * tan(((90 - dec) / 2) * RAD), -ra * 15 * RAD - PI / 2)
  const off = polar((CAP - CAN) / 2, -18 * 15 * RAD - PI / 2), road = (CAP + CAN) / 2
  const POINT = { aldebaran: [4.6, 16.5], rigel: [5.24, -8.2], capella: [5.28, 46], betelgeuse: [5.92, 7.4], sirius: [6.75, -16.7], procyon: [7.65, 5.2], castor: [7.58, 31.9], regulus: [10.14, 12], spica: [13.42, -11.2], arcturus: [14.26, 19.2], alphecca: [15.58, 26.7], alkaid: [13.79, 49.3], rasalhague: [17.58, 12.6], vega: [18.62, 38.8], altair: [19.85, 8.9], deneb: [20.69, 45.3], scheat: [23.06, 28.1], mirach: [1.16, 35.6], algol: [3.14, 41], menkar: [3.04, 4.1], alphard: [9.46, -8.7], denebola: [11.82, 14.6] }
  // Everything a pointer can grow from.
  const inner = road - 7, hold = [...Array.from({ length: 240 }, (_, k) => [off[0] + inner * cos(k * 1.5 * RAD), off[1] + inner * sin(k * 1.5 * RAD)]), ...Array.from({ length: 240 }, (_, k) => [off[0] + (road + 7) * cos(k * 1.5 * RAD), off[1] + (road + 7) * sin(k * 1.5 * RAD)]), ...Array.from({ length: 240 }, (_, k) => polar(CAP - 8, k * 1.5 * RAD)), ...Array.from({ length: 140 }, (_, k) => [0, -CAP + 12 + k * ((2 * CAP - 24) / 140)]), ...Array.from({ length: 140 }, (_, k) => [-CAP + 12 + k * ((2 * CAP - 24) / 140), 0])]
  let flames = '', leaves = ''
  Object.values(POINT).forEach(([ra, dec], i) => {
    const tip = on(ra, dec), base = hold.map((p) => [abs(hypot(p[0] - tip[0], p[1] - tip[1]) - 34), p]).sort((a, b) => a[0] - b[0])[0][1], dx = tip[0] - base[0], dy = tip[1] - base[1], l = hypot(dx, dy), side = i % 2 ? 1 : -1, bow = side * l * 0.3
    // A flame: it leaves its bar at a slant, bends, and ends in a needle right on the star.
    const pts = trace(`M${base[0]} ${base[1]}C${base[0] + dx * 0.3 - (dy / l) * bow} ${base[1] + dy * 0.3 + (dx / l) * bow} ${base[0] + dx * 0.62 - (dy / l) * bow * 1.15} ${base[1] + dy * 0.62 + (dx / l) * bow * 1.15} ${tip[0]} ${tip[1]}`, 1)[0].pts
    flames += smooth(thin(ribbon(pts, (t) => 9.5 * (1 - t) ** 0.8 + 0.5), 0.1), true, 1)
    const m = pts[Math.floor(pts.length * 0.34)], a = atan2(dy, dx) + side * 0.95, b = [m[0] + 9.5 * cos(a), m[1] + 9.5 * sin(a)], c = [m[0] + 8 * cos(a + side * 1.1), m[1] + 8 * sin(a + side * 1.1)]
    leaves += smooth(thin(ribbon(trace(`M${m[0]} ${m[1]}Q${b[0]} ${b[1]} ${c[0] + 3 * cos(a)} ${c[1] + 3 * sin(a)}`, 0.8)[0].pts, (t) => 4.6 * (1 - t) ** 0.7 + 0.5), 0.1), true, 1)
  })
  const signs = Array.from({ length: 72 }, (_, k) => { const l = k * 5 * RAD, dec = asin(sin(l) * sin(23.44 * RAD)), ra = atan2(sin(l) * cos(23.44 * RAD), cos(l)), p = polar(Q * tan((PI / 2 - dec) / 2), -ra - PI / 2), d = hypot(p[0] - off[0], p[1] - off[1]), to = (r) => [off[0] + ((p[0] - off[0]) / d) * r, off[1] + ((p[1] - off[1]) / d) * r]; return `M${xy(to(road + 6))}L${xy(to(road + (k % 6 ? 1.5 : -6)))}` }).join('')
  // Part of the equator, which holds the net together where the sun's road is far away.
  const a0 = atan2(off[1], off[0]) + PI, brace = arc(Q, a0 - 1.02, a0 + 1.02)
  return {
    wide: ring(road, ...off.map((v) => v)), thin: ring(CAP - 4) + brace + `M0 ${n1(-CAP + 4)}V${n1(CAP - 4)}M${n1(-CAP + 4)} 0H${n1(CAP - 4)}` + ring(19), flames: flames + leaves, signs, lines: ring(road + 1.5, ...off), stars: Object.values(POINT).map(([ra, dec]) => ring(1.5, ...on(ra, dec))).join(''),
  }
})()
/** The rule that's laid across it all, held by a pin. */
const rule = (() => {
  const R = L2 + 3, w = 7, half = (s) => `M${n1(s * 20)} ${-w}L${n1(s * (R - 46))} ${-w}C${n1(s * (R - 30))} ${-w} ${n1(s * (R - 28))} -1 ${n1(s * R)} 0L${n1(s * 20)} 0z`
  return { bar: `M${n1(-R)} 0C${n1(-R + 28)} -1 ${n1(-R + 30)} ${-w} ${n1(-R + 46)} ${-w}H${n1(R - 46)}C${n1(R - 30)} ${-w} ${n1(R - 28)} -1 ${n1(R)} 0C${n1(R - 28)} 1 ${n1(R - 30)} ${w} ${n1(R - 46)} ${w}H${n1(-R + 46)}C${n1(-R + 30)} ${w} ${n1(-R + 28)} 1 ${n1(-R)} 0z`, shade: half(1) + half(-1), marks: Array.from({ length: 21 }, (_, k) => 40 + k * 11).map((x) => `M${x} ${w}v-4M${-x} ${w}v-4`).join(''), boss: ring(20), rose: rays(0, 0, 17, 8, { inner: 0.5, short: 0.72 }), pin: ring(4.6) }
})()

// ---------------------------------------------------------------- pictures for the style sheet. {names} are colours, see ink.ts
const art = {}, p = (fill, d, more = '') => `<path fill='{${fill}}'${more} d='${d}'/>`, s = (stroke, d, w, more = '') => `<path fill='none' stroke='{${stroke}}' stroke-width='${w}'${more} d='${d}'/>`
const put = (name, W, H, body, slice = null) => (art[name] = { w: W, h: H, slice, body })
const mid = (v, body) => `<g transform='translate(${v} ${v})'>${body}</g>`

// ---- the dial round an empty page. The plate and its rim stay, and a ring turns inside them. Each of the two has one half of twelve stars, which are
// only whole when the ring is where it should be.
{
  const A = 316, B = 290, C = 262, D = 234
  const half = (r, a, way, big) => { const k = big ? 11 : 7.5, w = big ? 4.4 : 3, t = a + PI / 2, q = (u, v) => [(r + v) * cos(a) + u * cos(t), (r + v) * sin(a) + u * sin(t)]; return straight([q(-k, 0), q(-w * 0.62, way * w * 0.62), q(0, way * k), q(w * 0.62, way * w * 0.62), q(k, 0)], true, 1) }
  const twelve = Array.from({ length: 12 }, (_, k) => k * 30 * RAD - PI / 2)
  put('dial', 660, 660, mid(330, p('plate', ring(A)) + s('ink', ring(A), 1.8) + s('gold', ring(A - 5), 0.9) + s('ink', ring(B), 1) + s('gold', ring(C), 1.6)
    + s('ink', Array.from({ length: 360 }, (_, k) => (k % 5 ? tick(B, B + 6, k * RAD) : '')).join(''), 0.7) + s('ink', Array.from({ length: 72 }, (_, k) => tick(B, B + (k % 2 ? 10 : 15), k * 5 * RAD)).join(''), 1)
    + p('ink', hours.map((h) => (h % 2 ? '' : onRing((h % 12) + 2 > 12 ? (h % 12) - 10 : (h % 12) + 2, (B + C) / 2 + 1, (h + 2) * 15 * RAD - PI / 2, 13))).join('')) + s('gold', hours.map((h) => (h % 2 ? tick(C + 6, B - 7, (h + 2) * 15 * RAD - PI / 2) : '')).join(''), 0.9)
    + p('gold', twelve.map((a) => half(C, a + 15 * RAD, 1, 1)).join(''))))
  put('turner', 660, 660, mid(330, `<path fill='{sheet}' fill-rule='evenodd' d='${ring(C)}${ring(D)}'/>` + s('ink', ring(C - 1.2), 1.2) + s('gold', ring(D + 4), 0.8) + s('ink', ring(D), 1.4)
    + s('ink', Array.from({ length: 120 }, (_, k) => (k % 10 ? tick(C - 1, C - (k % 5 ? 6 : 10), k * 3 * RAD - PI / 2 + 15 * RAD) : '')).join(''), 0.8) + p('gold', twelve.map((a) => half(C, a + 15 * RAD, -1, 1)).join(''))
    + p('ink', twelve.map((a) => rays(...polar((C + D) / 2 - 1, a), 4.2, 4, { inner: 0.36 })).join(''))))
  put('whole', 660, 660, mid(330, p('pour', twelve.map((a) => half(C, a + 15 * RAD, 1, 1) + half(C, a + 15 * RAD, -1, 1)).join('')) + s('pour', ring(C), 2.4)))
}

// ---- the sun, and the moon with a face in it
{
  const R = 17.6, straightRay = (a) => { const q = (r, t) => xy(polar(r, a + t)); return [`M${q(R + 2.2, -0.16)}L${q(33, 0)}L${q(R + 2.2, 0.16)}z`, `M${q(R + 2.2, 0)}L${q(33, 0)}L${q(R + 2.2, 0.16)}z`] }
  const flame = (a) => { const pts = Array.from({ length: 15 }, (_, k) => { const t = k / 14, r = R + 2.2 + 11.6 * t; return polar(r, a + 0.1 * sin(t * PI * 1.9) * (1 - t * 0.25)) }); return smooth(thin(ribbon(pts, (t) => 4.3 * (1 - t) ** 0.85 + 0.15), 0.03), true, 2) }
  const eight = Array.from({ length: 8 }, (_, k) => (k * PI) / 4 - PI / 2), rayed = eight.map(straightRay)
  put('sun', 72, 72, mid(36, p('leaf', rayed.map((r) => r[0]).join('') + eight.map((a) => flame(a + PI / 8)).join('')) + p('shade', rayed.map((r) => r[1]).join('')) + p('leaf', ring(R)) + s('deep', ring(R - 2.1), 0.7) + s('deep', Array.from({ length: 32 }, (_, k) => tick(R - 2.1, R - 0.3, (k * PI) / 16)).join(''), 0.55)))
  put('sunlit', 72, 72, mid(36, p('pour', eight.map((a) => straight([polar(R + 2, a - 0.19), polar(35, a), polar(R + 2, a + 0.19)], true, 2)).join('') + eight.map((a) => flame(a + PI / 8)).join('') + ring(R))))
}
{
  const R = 27
  // Down the inside of the crescent: brow, nose, lips and chin, looking at what's beside it.
  const face = 'C-6.500 -21.500 -9.600 -17.800 -10.300 -13.400C-10.700 -11.300 -10.100 -10.200 -10.500 -8.900C-10.800 -7.800 -11.100 -7.100 -10.500 -5.900C-9.500 -4 -7.700 -1.900 -6.800 -.2C-6.400 .7 -7 1.300 -8.100 1.500C-8.900 1.700 -9.200 2 -9 2.800C-8.700 3.500 -7.900 3.900 -7.700 4.600C-7.500 5.200 -8.100 5.600 -8.600 5.900C-7.700 6.300 -7.400 6.900 -7.800 7.600C-8.200 8.400 -9.200 8.900 -9 10.200C-8.700 11.800 -7.600 12.900 -8.200 14.500C-8.800 16 -9.700 16.800 -8.500 19.200C-7.400 21.400 -4.600 23.700 -1.400 25'
  const sickle = `M0 -${R}${face}C-1 26 -.6 26.600 0 ${R}A${R} ${R} 0 0 1 0 -${R}z`.replace(`M0 -${R}C`, `M0 -${R}C-2.400 -25.600 -5 -23.800 -6.500 -21.500C`).replace('C-2.400 -25.600 -5 -23.800 -6.500 -21.500C-6.500 -21.500', 'C-2.400 -25.600 -4.600 -24 -6.200 -21.500C-7.400 -19.800')
  const hatch = Array.from({ length: 17 }, (_, k) => { const y = -24 + k * 3, x = sqrt(R * R - y * y); return `M${n1(-x + 0.8)} ${y}h${n1(Math.min(9.5, x * 0.42) * (0.72 + 0.28 * abs(sin(k * 1.7))))}` }).join('')
  put('moon', 72, 72, mid(36, p('dark', ring(R)) + s('rim', ring(R), 1) + s('rim', Array.from({ length: 15 }, (_, k) => { const y = -21 + k * 3, x = sqrt(R * R - y * y); return `M${n1(x - 0.6)} ${y}h${n1(-Math.min(7, x * 0.3) * (0.7 + 0.3 * abs(cos(k * 2.1))))}` }).join(''), 0.55) + p('pale', sickle) + s('deep', hatch, 0.6)
    + s('deep', 'M-15.800 -7.400C-14.700 -8.700 -13 -9 -11.800 -8.300M-15.200 -5.600C-14.200 -6.500 -12.900 -6.500 -12 -5.800C-12.900 -5 -14.200 -4.900 -15.200 -5.600z', 0.8) + p('deep', ring(0.7, -13.4, -5.7)) + s('deep', 'M-9.800 5.900C-10.600 5.700 -11.300 5.800 -12 6.200M-11 1.700C-11.600 1.200 -12 .5 -11.900 -.3M-14.200 8.500C-13.400 9.600 -12.500 10.200 -11.400 10.300', 0.7)))
  // The full moon: its seas as fine rings round the edge, where the icon isn't, and a halo of points.
  const seas = [[-17, -10, 4.2], [-8, -20, 2.6], [15, -15, 3.4], [20, 5, 2.8], [-18, 12, 3], [3, 21, 3.6], [13, 17, 2], [-21, 1, 1.8]].map(([x, y, r]) => `M${x - r} ${y}a${r} ${r} 0 1 1 ${2 * r} 0a${r} ${r} 0 1 1 ${-2 * r} 0z`).join(''), limb = [1.8, 3.4, 5.2].map((d, k) => { const r = R - d, a = (-22 + k * 14) * RAD, b = (118 - k * 14) * RAD; return `M${(r * Math.cos(a)).toFixed(1)} ${(r * Math.sin(a)).toFixed(1)}A${r} ${r} 0 0 1 ${(r * Math.cos(b)).toFixed(1)} ${(r * Math.sin(b)).toFixed(1)}` }).join('')
  put('moonlit', 72, 72, mid(36, p('pour', ring(R)) + `<path fill="none" stroke="{onpour}" stroke-opacity=".46" stroke-width=".9" d="${seas}${limb}"/><circle fill="none" stroke="{pour}" stroke-width="1.5" stroke-linecap="round" stroke-dasharray="0 ${((2 * Math.PI * (R + 4.5)) / 36).toFixed(3)}" r="${R + 4.5}"/>`))
}

// ---- a knob that's a star, with a vernier under it: its marks are a little closer together than the ones on the scale, so as it moves they meet it one after another.
put('knob', 30, 30, `<g transform='translate(15 12.500)'>` + p('pour', rays(0, 0, 11.6, 8, { inner: 0.5, short: 0.74, digits: 2 }), " stroke='{line}' stroke-width='1' stroke-linejoin='round'") + p('onpour', ring(2), " opacity='.85'") + `</g>` + s('line', [-10.8, -5.4, 0, 5.4, 10.8].map((x) => `M${15 + x} ${x ? 25.5 : 24.6}V30`).join(''), 1))
put('speck', 10, 10, p('gold', star(5, 5, 4.6, 0.16)))

const out = { chart: { far: [far(0), far(OUT)].map((v) => +n1(v)), grid, galaxy, lines, stars, letters, twinkle }, astrolabe: { size: +n1(L4), plate, limb, net, rule }, art }
writeFileSync('src/look/worlds/atlas.json', JSON.stringify(out) + '\n')
console.log(`atlas.json ${(JSON.stringify(out).length / 1024).toFixed(0)} KB, ${all.length} stars, ${letters.length} letters`, Object.entries(out.chart).map(([k, v]) => `${k} ${(JSON.stringify(v).length / 1024).toFixed(1)}`).join(', '), '|', Object.entries(out.astrolabe).map(([k, v]) => `${k} ${(JSON.stringify(v).length / 1024).toFixed(1)}`).join(', '), '|', Object.entries(art).map(([k, v]) => `${k} ${(v.body.length / 1024).toFixed(1)}`).join(', '))
