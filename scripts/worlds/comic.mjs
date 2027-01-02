// Draws everything in Comic that isn't a box: the masthead, the bursts, the lines of speed, the dots it's printed in, and the city at the bottom of the page.
// node scripts/worlds/comic.mjs writes src/look/worlds/comic.json. The boxes are inked as the app runs, by comic.draw.ts, and the icons are drawn by comic.icons.mjs.
// Colours are {names} that ink.ts fills in as the style is worn.
import { writeFileSync } from 'node:fs'
import { chance, straight, thin, trace } from './pen.mjs'

const n1 = (v) => Math.round(v * 10) / 10
const poly = (pts, digits = 1) => straight(pts, true, digits)
/** A row of dots is a dashed line with round ends and no dashes, which is a lot shorter to write than the dots are. */
const row = (x1, x2, y, r, gap) => `<path d="M${n1(x1)} ${n1(y)}H${n1(x2)}" stroke-width="${n1(r * 2)}" stroke-dasharray="0 ${gap}"/>`

// ---------------------------------------------------------------- the masthead
// Letters cut from card with a knife, 210 high. They're leant over and stretched towards both ends, the way the name on a cover is.
const LETTERS = {
  e: [140, 17, 'M0 0H142L134 54H62V79H122L116 128H62V156H144L136 210H0z'],
  c: [156, 14, 'M157 74H102C100 59 94 53 83 53C67 53 61 66 61 105C61 145 67 157 83 157C96 157 102 150 104 135H160C156 186 129 213 82 213C28 213-1 176-1 105C-1 34 28-3 82-3C130-3 155 23 157 74z'],
  a: [168, 15, 'M52 0H118L176 210H111L105 177H64L58 210H-6zM85 62L73 128H97z'],
  n: [166, 3, 'M0 0H62L110 102V0H168V210H110L58 108V210H0z'],
  t: [160, 0, 'M-4 0H166L157 57H112V210H49V57H3z'],
}
const BASE = 300, LEAN = 0.165
const logo = (() => {
  let at = 298
  const end = at + Object.values(LETTERS).reduce((s, [w, gap]) => s + w + gap, 0), from = at
  const word = Object.values(LETTERS).map(([w, gap, d]) => {
    const x0 = at, cut = ([x, y]) => { const t = ((x0 + x - from) / (end - from)) * 2 - 1, up = (210 - y) * (0.89 + 0.16 * t * t); return [x0 + x + up * LEAN, BASE - up] }
    at += w + gap
    return trace(d, 4).map((s) => poly(thin(s.pts.slice(0, -1).map(cut), 0.25))).join('')
  }).join('')
  const big = (d) => trace(d, 4).map((s) => poly(thin(s.pts.slice(0, -1).map(([x, y]) => { const up = 282 - y; return [21 + x + up * LEAN, BASE + 2 - up] }), 0.25))).join('')
  const d = big('M0 0H118C216 0 258 54 258 141C258 228 216 282 118 282H0z'), hole = big('M61 59H114C170 59 194 84 194 141C194 198 170 223 114 223H61z'), room = big('M56 54H115C174 54 199 82 199 141C199 200 174 228 115 228H56z')
  const gap = 23, dots = (x2) => { let s = ''; for (let j = 0; j < 11; j++) { const r = (1 - j / 10.5) * gap * 0.57; if (r > 1.6) s += row(j % 2 ? gap / 2 : 0, x2, BASE + 6 - (j * gap) / 2, r, gap) } return s }
  // It's splashed over the top: a crown of it behind the E, and drops that have got away.
  const tear = (x, y, r, a) => { const c = Math.cos(a), q = Math.sin(a), at = (u, v) => `${n1(x + (u * c - v * q) * r)} ${n1(y + (u * q + v * c) * r)}`; return `M${at(-2.3, 0)}C${at(-1.1, -0.25)} ${at(-0.75, -1)} ${at(0.05, -1)}C${at(0.65, -1)} ${at(1, -0.55)} ${at(1, 0)}C${at(1, 0.55)} ${at(0.65, 1)} ${at(0.05, 1)}C${at(-0.75, 1)} ${at(-1.1, 0.25)} ${at(-2.3, 0)}z` }
  const splash = 'M262 104C290 88 300 62 302 40C304 20 320 12 332 20C345 29 341 44 334 54C328 64 334 72 344 69C356 65 356 46 368 37C382 27 398 36 396 50C394 62 380 64 378 74C377 82 388 84 398 79C410 72 424 78 422 90C420 102 404 104 396 112L262 116z' + tear(424, 42, 9.500, -0.7) + tear(372, 12, 7, -1.100) + tear(456, 66, 6.500, -0.4)
  const first = tear(311, 22, 12.500, -1)
  // Light on the edge that faces the lamp: one short stroke and a dab.
  const shine = (() => { const g = (x, y) => { const up = 282 - y; return `${n1(21 + x + up * LEAN)} ${n1(BASE + 2 - up)}` }; return `M${g(20, 150)}L${g(20, 44)}M${g(20, 24)}L${g(20, 20)}` })()
  return { wide: Math.ceil(at + 46), word, d, hole, room, dots: dots(at + 50), less: dots(330), splash, first, shine }
})()

// ---------------------------------------------------------------- bursts
/** An irregular star: `n` points that reach out to 1, with how deep and how crooked they are. */
function star(seed, n, deep, crooked = 0.5, { rx = 1, ry = 1, long = 0.2 } = {}) {
  const r = chance(seed), pts = [], step = Math.PI / n
  for (let i = 0; i < n * 2; i++) { const a = -Math.PI / 2 + i * step + r.from(-0.42, 0.42) * step * crooked, k = i % 2 ? deep * r.from(1 - 0.12 * crooked, 1 + 0.12 * crooked) : 1 - r() * long; pts.push([Math.cos(a) * k * rx, Math.sin(a) * k * ry]) }
  return pts
}
/** The same outline, drawn in from its edges by what `by(i)` says. At a sharp point that leaves a heavy tip of ink, as a brush does. */
function inset(pts, by) {
  const n = pts.length, area = pts.reduce((s, [x, y], i) => { const [u, v] = pts[(i + 1) % n]; return s + x * v - u * y }, 0), way = Math.sign(area)
  const side = (i) => { const [x, y] = pts[i], [u, v] = pts[(i + 1) % n], l = Math.hypot(u - x, v - y) || 1, d = by(i) * way; return [x - ((v - y) / l) * d, y + ((u - x) / l) * d, (u - x) / l, (v - y) / l] }
  return pts.map((_, i) => { const [x1, y1, a, b] = side((i + n - 1) % n), [x2, y2, c, d] = side(i), k = a * d - b * c; if (Math.abs(k) < 1e-3) return [x2, y2]; const t = ((x2 - x1) * d - (y2 - y1) * c) / k; return [x1 + a * t, y1 + b * t] })
}
const move = (pts, x, y, k = 1, l = k) => pts.map(([a, b]) => [x + a * k, y + b * l])

const tile = (() => {
  const s = move(star('tile2', 13, 0.72, 0.7, { long: 0.14 }), 256, 258, 262), ink = inset(s, (i) => 11 + (i % 3) * 3)
  let d = ''; const gap = 30; for (let j = 0; j < 17; j++) { const r = (1 - j / 17) * gap * 0.55; d += row(j % 2 ? gap / 2 : 0, 540, 516 - (j * gap) / 2, r, gap) }
  return `<path fill="#22b0dd" d="M0 0h512v512H0z"/><g fill="none" stroke="#0e7fb4" stroke-linecap="round">${d}</g><path fill="#ffd21f" d="${poly(move(s, 9, 10))}"/><path fill="#17130d" d="${poly(s)}"/><path fill="#fffdf6" d="${poly(ink)}"/>`
})()

// ---------------------------------------------------------------- what the page is drawn with
const art = {}, draw = (name, w, h, body) => { art[name] = { w, h, slice: null, body } }
/** A star with its line: a colour that's slipped, the ink, and what's inside. */
const inked = (pts, wide, fill, slip, [sx, sy] = [4, 4]) => { const hole = inset(pts, (i) => wide * (0.8 + ((i * 7) % 5) * 0.11)); return { hole, body: `${slip ? `<path fill="${slip}" d="${poly(move(pts, sx, sy))}"/>` : ''}<path fill="{ink}" d="${poly(pts)}"/><path fill="${fill}" d="${poly(hole)}"/>` } }
/** Dots that fade away from a corner, at the slant that printers use. */
function fade(w, h, p, n, big, colour, flip = false) {
  let d = ''; const q = Math.SQRT1_2
  for (let i = 0; i < n; i++) { const r = p * big * (1 - i / n), x = w - i * p * q, y = h - i * p * q, o = (i % 2) * p; if (r > 0.45) d += `<path d="M${n1(x - (400 + o) * q)} ${n1(y + (400 + o) * q)}L${n1(x + 400 * q)} ${n1(y - 400 * q)}" stroke-width="${n1(r * 2)}" stroke-dasharray="0 ${p * 2}"/>` }
  return `<g fill="none" stroke="${colour}" stroke-linecap="round"${flip ? ` transform="matrix(-1 0 0 -1 ${w} ${h})"` : ''}>${d}</g>`
}
// Behind an empty page's words: a burst drawn three times over, so that it can boil, and lines that all run to its middle.
for (let i = 0; i < 3; i++) {
  const pts = move(star(`burst ${i}`, 21, 0.8, 0.95, { long: 0.15 }), 460, 300, 448, 288), { hole, body } = inked(pts, 5, '{star}', '{starslip}', [9, 9])
  let rings = ''; for (let k = 0.62, j = 0; k < 1; k += 0.05, j++) rings += `<ellipse cx="460" cy="300" rx="${n1(448 * k)}" ry="${n1(288 * k)}" pathLength="72" stroke-dasharray="0 1" stroke-dashoffset="${(j % 2) / 2}" stroke-width="${n1(2 + (k - 0.62) * 34)}"/>`
  draw(`burst${i}`, 920, 600, `<clipPath id="c"><path d="${poly(hole)}"/></clipPath>${body}<g clip-path="url(#c)" fill="none" stroke="{stardot}" stroke-linecap="round">${rings}</g>`)
}
{ const r = chance('rays'); let d = ''; for (let i = 0; i < 74; i++) { const a = ((i + r.from(-0.35, 0.35)) / 74) * 2 * Math.PI, w = r.from(0.006, 0.021), k = r.from(0.7, 0.98), at = (t, m) => `${n1(500 + Math.cos(t) * 500 * m)} ${n1(320 + Math.sin(t) * 320 * m)}`; d += `M${at(a, k)}L${at(a - w, 1.9)}L${at(a + w, 1.9)}z` } draw('rays', 1000, 640, `<path fill="{ray}" d="${d}"/>`) }
draw('knob', 32, 32, inked(move(star('knob', 9, 0.7, 0.35, { long: 0.08 }), 16, 16, 15), 2.300, '{pour}').body)
draw('puff', 48, 48, inked(move(star('puff', 12, 0.74, 0.7), 23, 23, 22), 2.400, '{spot}').body)
draw('puffred', 48, 48, inked(move(star('puff', 12, 0.74, 0.7), 23, 23, 22), 2.400, '#d8301f').body)
draw('pop', 150, 110, inked(move(star('pop', 16, 0.82, 0.9, { long: 0.13 }), 73, 53, 72, 52), 3, '{pour}', '{under}', [4, 4]).body)
// The box that a page's name is lettered in, and its shadow. No two of its sides are parallel.
{ const pts = [[7, 8.5], [72, 7.2], [141, 5.4], [208, 4.5], [210, 23], [208.500, 42], [140, 42.800], [71, 44.600], [5.500, 45.500], [7.500, 27]], hole = inset(pts, (i) => [2.600, 2.900, 2.500, 3.500, 3.100, 3.800, 3.300, 3.700, 2.700, 2.400][i]), d = poly(pts); draw('cap', 220, 54, `<path fill="{drop}" transform="translate(5 5)" d="${d}"/><path fill="{paper}" d="${d}"/><path fill="{cap}" transform="translate(2.2 2)" d="${poly(hole)}"/><path fill="{ink}" fill-rule="evenodd" d="${d}${poly(hole)}"/>`) }
// The chosen tool: a shout that's wider than its panel. It's stretched in one piece.
draw('hero', 264, 66, (() => { const pts = [[28, 9], [120, 7.500], [204, 9], [222, 2], [219, 13], [245, 9], [229, 21], [259, 27], [230, 35], [247, 48], [222, 46], [218, 59], [202, 53], [116, 55], [26, 53], [12, 58], [17, 45], [2, 39], [13, 29], [4, 17], [18, 16], [13, 4]], { hole, body } = inked(pts, 3.400, '{pour}', '{under}', [4, 5]); return `<clipPath id="c"><path d="${poly(hole)}"/></clipPath>${body}<g clip-path="url(#c)"><g transform="translate(-4 -4)">${fade(264, 66, 6, 13, 0.62, '{tint}')}</g></g>` })())
// Dots for each panel, and for two corners of the page, twice, so that they can swell.
for (const [k, c] of [['one', '{dot1}'], ['two', '{dot2}'], ['three', '{dot3}'], ['four', '{dot4}']]) draw(`dots-${k}`, 150, 110, fade(150, 110, 6, 22, 0.66, c))
for (const [k, big] of [['a', 0.5], ['b', 0.72]]) { draw(`low-${k}`, 420, 320, fade(420, 320, 9, 42, big, '{dot}')); draw(`high-${k}`, 420, 320, fade(420, 320, 9, 34, big, '{dot}', true)) }
// A city at night, which repeats, and the windows that go on and off in it.
{ const r = chance('city 4'); let d = '', lit = '', now = ''; for (let x = 0; x < 300;) { const w = Math.min(300 - x, Math.round(r.from(22, 46))), h = Math.round(r.from(38, 112)), t = 150 - h; d += `M${x} 150V${t}H${x + w}V150z`; const k = r()
    if (k < 0.25) d += `M${x + w / 2 - 1} ${t}v-22h2v22z`; else if (k < 0.5) d += `M${x + 4} ${t}v-7h${w - 8}v7z`; else if (k < 0.72 && w > 26) { const c = x + w / 2; d += `M${c - 8} ${t}l2-10h-3v-13l9-8 9 8v13h-3l2 10h-2l-2-9h-8l-2 9z` } else if (k < 0.85) d += `M${x} ${t}l${w}-9V${t}z`
    for (let wy = t + 7; wy < 144; wy += 9) for (let wx = x + 5; wx < x + w - 6; wx += 7) { const l = r(); if (l < 0.2) lit += `M${wx} ${wy}h3v4h-3z`; else if (l < 0.26) now += `M${wx} ${wy}h3v4h-3z` } x += w }
  for (const [k, c, l] of [['city', '{city}', '{lamp}'], ['town', '{town}', '{townlamp}']]) { draw(k, 300, 150, `<path fill="${c}" d="${d}"/><path fill="${l}" d="${lit}"/>`); draw(`${k}-now`, 300, 150, `<path fill="${l}" d="${now}"/>`) } }
// Three frames of a page that comes in fast.
for (let i = 0; i < 3; i++) { const r = chance(`speed ${i}`); let d = ''; for (let j = 0; j < 17; j++) { const y = (j + r()) * 36, edge = Math.abs(y - 300) / 300, long = r.from(200, 420) + edge * 420, x = r.from(-80, 1080 - long * 0.7), t = r.from(2, 5) + edge * 7; d += `M${n1(x)} ${n1(y + 30)}L${n1(x + long)} ${n1(y + 30 - long * 0.075 - t / 2)}L${n1(x + long * 0.94)} ${n1(y + 30 - long * 0.07 + t / 2)}z` } draw(`speed${i}`, 1000, 600, `<path fill="{ink}" d="${d}"/>`) }
// A job that's finished: a star, and three lines that fly out of it.
const bang = move(star('bang', 11, 0.62, 0.8), 40, 40, 36), boom = { star: poly(bang), hole: poly(inset(bang, (i) => 2.400 + (i % 3) * 0.4)) }

const out = { logo: { ...logo, tile }, art, boom }
writeFileSync('src/look/worlds/comic.json', JSON.stringify(out))
for (const [k, v] of Object.entries(out)) console.log(k, (JSON.stringify(v).length / 1024).toFixed(1), 'KB')
