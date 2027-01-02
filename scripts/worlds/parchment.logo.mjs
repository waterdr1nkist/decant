// Writes Parchment's logo the way a scribe opens a book: a drawn initial in a ruled square, and the rest of the word with a broad quill.
// node scripts/worlds/parchment.logo.mjs writes src/look/worlds/parchment.logo.ts.
import { writeFileSync } from 'node:fs'
import { chance, pen, ribbon, smooth, thin, trace, wander } from './pen.mjs'

const W = 344, H = 344 // the square the initial stands in
const n1 = (v) => Math.round(v * 10) / 10
/** Shapes that overlap in one path would cut holes in each other if they went round different ways. */
const ring = (pts) => (pts.reduce((a, [x, y], i) => { const [u, v] = pts[(i + 1) % pts.length]; return a + x * v - u * y }, 0) < 0 ? pts.slice().reverse() : pts)
const solid = (pts, off = 0.16) => smooth(ring(thin(pts, off)), true, 1)

// ---------------------------------------------------------------- the quill
/** A broad nib, held at one angle and drawn along a line. Its edge leaves the outline behind: wide on the way down, a hair along its own slant, and cut off
    at that slant where it's lifted. `w` by `t` is the nib, and `deg` how far its edge is turned up from the line of writing. */
function quill(d, seed, { w = 43, t = 7, deg = 33, off = 0.16, rough = 0.55 } = {}) {
  const jit = wander(seed)
  return trace(d, 1.5).map(({ pts }) => {
    const turn = (i) => (typeof deg === 'function' ? deg(i / (pts.length - 1)) : deg) * (Math.PI / 180)
    const edge = (i, a) => { // the point of the nib that's furthest out towards `a`
      const f = turn(i), ux = Math.cos(f), uy = -Math.sin(f), nx = Math.cos(a), ny = Math.sin(a), p = nx * ux + ny * uy, q = nx * -uy + ny * ux, A = w / 2, B = t / 2, l = Math.hypot(A * p, B * q) || 1
      const along = (A * A * p) / l, across = (B * B * q) / l, k = 1 + (jit(i / 9 + a) * rough) / 20
      return [pts[i][0] + (along * ux - across * uy) * k, pts[i][1] + (along * uy + across * ux) * k]
    }
    const way = (i) => { const a = pts[Math.max(0, i - 2)], b = pts[Math.min(pts.length - 1, i + 2)]; return Math.atan2(b[1] - a[1], b[0] - a[0]) }
    const left = [], right = [], n = pts.length, cap = (i, from) => Array.from({ length: 9 }, (_, k) => edge(i, from + (Math.PI * (k + 1)) / 10))
    for (let i = 0; i < n; i++) { const a = way(i); left.push(edge(i, a - Math.PI / 2)); right.push(edge(i, a + Math.PI / 2)) }
    return solid([...left, ...cap(n - 1, way(n - 1) - Math.PI / 2), ...right.reverse(), ...cap(0, way(0) + Math.PI / 2)], off)
  }).join('')
}

// ---------------------------------------------------------------- e c a n t
/** One easy movement of the hand through every point. */
const flow = (pts) => pts.slice(1).reduce((d, p, i) => { const a = pts[Math.max(0, i - 1)], b = pts[i], c = pts[Math.min(pts.length - 1, i + 2)], k = 1 / 6; return `${d}C${n1(b[0] + (p[0] - a[0]) * k)} ${n1(b[1] + (p[1] - a[1]) * k)} ${n1(p[0] - (c[0] - b[0]) * k)} ${n1(p[1] - (c[1] - b[1]) * k)} ${n1(p[0])} ${n1(p[1])}` }, `M${n1(pts[0][0])} ${n1(pts[0][1])}`)
// The middle of the nib runs between these two lines.
const top = 128, low = 289, mid = (top + low) / 2
let at = W + 28, letters = ''
/** Writes a letter that takes up `wide`, and moves on. */
const write = (wide, strokes, gap = 0) => { strokes.forEach((s, i) => { const [pts, o] = Array.isArray(s[0][0]) ? s : [s]; letters += quill(flow(pts.map(([x, y]) => [at + x, y])), `${n1(at)}${i}`, o) }); at += wide + gap }
const round = [[74, top - 1], [46, top + 8], [22, top + 38], [12, mid + 2], [20, low - 36], [42, low - 8], [72, low + 1], [102, low - 10]]
write(134, [
  [[110, top + 13], [94, top + 2], ...round, [136, low - 35]],
  [[66, top], [92, top + 1], [114, top + 15], [124, top + 42], [117, mid - 14], [101, mid - 4]],
  [[[17, mid + 5], [62, mid + 1], [106, mid - 3]], { w: 30, t: 9, deg: 38 }],
], 28)
write(120, [
  [[104, top + 13], [90, top + 2], ...round.map(([x, y]) => [x * 0.96, y]), [128, low - 34]],
  [[62, top], [88, top + 1], [113, top + 15]],
], 25)
write(130, [
  [[16, top + 30], [34, top + 8], [64, top - 2], [92, top + 11], [104, top + 46], [105, mid + 8], [105, low - 42], [109, low - 13], [121, low], [142, low - 14]],
  [[105, mid - 13], [68, mid - 8], [30, mid + 14], [16, low - 40], [26, low - 11], [54, low - 2], [84, low - 19], [105, low - 42]],
], 33)
write(150, [
  [[0, top + 17], [24, top - 3]], [[24, top - 2], [24, mid], [24, low - 1]], [[24, low - 2], [42, low - 12]],
  [[25, top + 42], [46, top + 12], [80, top - 2], [110, top + 10], [122, top + 44], [123, mid + 8], [123, low - 42], [127, low - 13], [139, low], [160, low - 14]],
], 28)
write(92, [
  [[37, top - 56], [37, top], [37, mid], [37, low - 44], [42, low - 14], [60, low], [97, low - 20]],
  [[[0, top + 4], [30, top - 2], [62, top + 3], [95, top - 8]], { w: 36, t: 9, deg: 33 }],
])
const WIDE = Math.ceil(at + 14)

// ---------------------------------------------------------------- the initial
// It's built up, the way versals are: both sides of every stroke are drawn. The room inside it is a flask, which the liquid rises in.
const OUT = 'M24 30C52 39 84 31 126 27C238 18 300 90 300 172C300 256 238 326 126 317C84 313 52 305 24 314L22 302C45 295 55 287 57 267C62 208 62 136 57 77C55 57 45 49 22 42z'
const FLASK = 'M126 55C144 51 166 51 182 56C188 80 190 92 205 111C226 138 233 168 229 205C225 246 204 282 168 288C150 291 134 291 122 287C106 262 99 232 99 200C99 168 105 142 114 118C122 96 126 78 126 55z'
/** One long line of the pen: it never runs quite straight, and it's a little heavier where the hand slows down. */
function line(pts, seed, width, { amp = 1.3, reach = 46, heavy = 0.16, ends = 0.55 } = {}) {
  const a = wander(seed), b = wander(seed + 'w'), long = pts.length * 1.5, way = (i) => { const p = pts[Math.max(0, i - 2)], q = pts[Math.min(pts.length - 1, i + 2)], l = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1; return [-(q[1] - p[1]) / l, (q[0] - p[0]) / l] }
  const moved = pts.map(([x, y], i) => { const [u, v] = way(i), k = amp * a((i * 1.5) / reach); return [x + u * k, y + v * k] })
  return solid(ribbon(moved, (t) => width * (1 + heavy * b((t * long) / 30)) * Math.min(1, ends + (t * long) / 26, ends + ((1 - t) * long) / 26)))
}
const on = (d) => trace(d, 1.5)[0].pts
/** A square whose sides cross at the corners, as every box in this style does. */
const square = (x1, y1, x2, y2, seed, width, over) => [[x1 - over, y1, x2 + over, y1], [x2, y1 - over, x2, y2 + over], [x2 + over, y2, x1 - over, y2], [x1, y2 + over, x1, y1 - over]].map(([a, b, c, d], i) => line(on(`M${a} ${b}L${c} ${d}`), seed + i, width)).join('')
/** An ivy leaf at the end of its stalk, pointing towards `a`, and a stem that gets thinner as it goes. */
const LEAF = [[0, 0], [[-3, -4], [-9, 1], [-15, -3]], [[-19, -8], [-14, -12], [-10, -13]], [[-16, -13], [-23, -16], [-27, -24]], [[-19, -26], [-13, -25], [-8, -23]], [[-9, -30], [-5, -37], [0, -44]], [[5, -37], [9, -30], [8, -23]], [[13, -25], [19, -26], [27, -24]], [[23, -16], [16, -13], [10, -13]], [[14, -12], [19, -8], [15, -3]], [[9, 1], [3, -4], [0, 0]]]
const leaf = (x, y, k, deg) => { const a = (deg * Math.PI) / 180, c = Math.cos(a), s = Math.sin(a), p = ([u, v]) => `${n1(x + (u * c - v * s) * k)} ${n1(y + (u * s + v * c) * k)}`; return LEAF.map((q, i) => (i ? `C${q.map(p).join(' ')}` : `M${p(q)}`)).join('') + 'z' }
const stem = (d, from, to) => solid(ribbon(on(d), (t) => from + (to - from) * t))
/** The same below the middle as above it. */
const both = (f) => f((y) => n1(y), 1) + f((y) => n1(H - y), -1)

const frame = square(9.500, 9.500, W - 9.500, H - 9.500, 'frame', 8.5, 5)
const ivy = both((y, k) => stem(`M282 ${y(108)}C294 ${y(98)} 294 ${y(82)} 286 ${y(66)}`, 9, 7) + leaf(286, k > 0 ? 70 : H - 70, 1.22, k > 0 ? 45 : 135))
const fine = square(21, 21, W - 21, H - 21, 'rule', 2.6, 0) +
  both((y, k) => stem(`M286 ${y(66)}C270 ${y(40)} 246 ${y(30)} 232 ${y(34)}C222 ${y(38)} 226 ${y(49)} 235 ${y(46)}`, 5, 2.4) + stem(`M292 ${y(92)}C310 ${y(104)} 318 ${y(122)} 314 ${y(136)}C310 ${y(145)} 301 ${y(139)} 306 ${y(131)}`, 5, 2.4) + leaf(253, k > 0 ? 34 : H - 34, 0.34, k > 0 ? 20 : 160)) +
  stem(`M38 282C52 250 24 222 38 190C50 162 26 130 40 98C44 86 36 74 30 82`, 5, 2.6) + leaf(42, 246, 0.42, 62) + leaf(33, 208, 0.42, -62) + leaf(43, 172, 0.42, 62) + leaf(34, 130, 0.42, -62) + leaf(41, 100, 0.36, 50)
// Inside the letter: a line that follows its bowl, and pearls that get smaller.
const inlay = line(on('M206 74C252 98 272 132 272 172C272 212 252 248 208 272'), 'inlay', 4.6, { amp: 0.6, ends: 0.1 }) + [[262, 172, 6.2], [257, 150, 4.800], [257, 194, 4.800], [248, 131, 3.6], [248, 213, 3.6]].map(([x, y, q]) => `M${n1(x - q - 7)} ${y}a${q} ${q} 0 1 0 ${n1(q * 2)} 0a${q} ${q} 0 1 0 ${n1(-q * 2)} 0z`).join('')
// The flask's rim, its collar, and the light on its shoulder.
const glass = line(on('M127 70C146 75 164 75 184 70'), 'rim', 4, { amp: 0.3, ends: 0.8 }) + line(on('M119 104C146 112 172 112 200 104'), 'collar', 4, { amp: 0.3, ends: 0.8 })
const light = line(on('M121 146C112 170 110 206 117 236'), 'light', 7, { amp: 0.4, ends: 0.1 })

const back = `<path class="ground" fill="var(--pour)" opacity=".17" d="M9 9H${W - 9}V${H - 9}H9z"/>`
const front = `<g fill="var(--pour)"><path d="${frame}${ivy}"/><path class="fine" d="${fine}"/></g><path fill="currentColor" fill-rule="evenodd" d="${OUT}${FLASK}"/><g class="fine"><path fill="var(--pour)" d="${inlay}"/><path fill="currentColor" opacity=".7" d="${glass}"/><path fill="var(--pour-pale)" opacity=".8" d="${light}"/></g>`
// A book's cover, for the app icon: leather, tooled in gold, with a darker panel let into the middle for the letter.
const cover = (k, w, o = 1) => `<path transform="translate(${n1(256 - 256 * k)} ${n1(256 - 256 * k)}) scale(${k})" d="M0 186C0 60 60 0 186 0h140c126 0 186 60 186 186v140c0 126-60 186-186 186H186C60 512 0 452 0 326z" fill="none" stroke="#e3ba6a" stroke-width="${n1(w / k)}" opacity="${o}"/>`
const spray = [0, 90, 180, 270].map((a) => `<g transform="rotate(${a} 256 256) translate(83 83) rotate(-45)"><path fill="#e3ba6a" d="${leaf(0, 0, 0.94, 0)}"/></g>`).join('')
const tile = `<radialGradient id="{id}c" cx=".36" cy=".28" r=".95"><stop stop-color="#a0683b"/><stop offset=".5" stop-color="#7b4725"/><stop offset="1" stop-color="#452310"/></radialGradient><path d="M0 0h512v512H0z" fill="url(#{id}c)"/>${cover(0.9, 7)}${cover(0.83, 2.6, 0.85)}${spray}<path d="M104 102H412V410H104z" fill="#35100c"/>`
const logo = { box: [W, H], wide: WIDE, inside: FLASK, wave: { high: 17, long: 190 }, back, front, letters: `<path fill="currentColor" d="${letters}"/>`, tile }
writeFileSync('src/look/worlds/parchment.logo.ts', `// Drawn by scripts/worlds/parchment.logo.mjs: an initial with a flask inside it, in a ruled square with a vine, and the rest with a broad quill.
import type { LogoArt } from '../logo'
export default ${JSON.stringify(logo)} satisfies LogoArt
`)
console.log('wide', WIDE, 'kB', (JSON.stringify(logo).length / 1024).toFixed(1))
