// Models Decant's name in clay, for the Clay look, and writes src/look/logos/clay.ts: node scripts/logos/clay.mjs
// Each letter is a fat line that's been blown up. Where two of them touch, the softer one is pressed flat against the other. Then the whole row is lit from
// the top left. The light is drawn as flat steps on top of one another, like the lines on a map, so it stays soft at any size and needs no filter.
import { writeFileSync } from 'node:fs'
import { pack, trace } from '../worlds/pen.mjs'

const TALL = 344, STEP = 2, EDGE = 30
const mix = (a, b, t) => a + (b - a) * t
/** The smaller of the two, with a soft fillet `k` wide where they meet, and the larger of the two with a soft edge. */
const join = (a, b, k) => { const h = Math.max(0, k - Math.abs(a - b)) / k; return Math.min(a, b) - (h * h * k) / 4 }
const meet = (a, b, k) => -join(-a, -b, k)

// ---------------------------------------------------------------- what the letters are rolled from: lines, and how fat each is at its start, its middle and its end
/** How far a place is from the clay. Inside it, it's less than nothing. */
const roll = (d, a, b = a, c = (a + b) / 2) => { const pts = trace(d, 3).flatMap((s) => s.pts); return (x, y) => pts.reduce((best, p, i) => { const t = i / (pts.length - 1); return Math.min(best, Math.hypot(x - p[0], y - p[1]) - (t < 0.5 ? mix(a, c, t * 2) : mix(c, b, t * 2 - 1))) }, 1e9) }
const solid = (d) => { const pts = trace(d, 3)[0].pts; return (x, y) => { let best = 1e9, inside = false; for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) { const [ax, ay] = pts[i], [bx, by] = pts[j], dx = bx - ax, dy = by - ay, l = dx * dx + dy * dy, t = l ? Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / l)) : 0; best = Math.min(best, Math.hypot(x - ax - dx * t, y - ay - dy * t)); if (ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax) inside = !inside } return inside ? -best : best } }
const both = (k, ...parts) => (x, y) => parts.map((f) => f(x, y)).reduce((a, b) => join(a, b, k))
const ring = (cx, cy, r, from, to) => { const on = (a) => `${cx + r * Math.cos((a * Math.PI) / 180)} ${cy + r * Math.sin((a * Math.PI) / 180)}`; return `M${on(from)}${Array.from({ length: 60 }, (_, i) => `L${on(from + ((to - from) * (i + 1)) / 60)}`).join('')}` }

// The D is a pot with a window in its belly.
const POT = 'M84 2C38 2 8 28 5 78 1 140 1 206 5 266 8 316 38 342 84 342H136C240 342 306 272 306 175 306 78 240 2 136 2z'
const WINDOW = 'M112 64C82 64 68 82 67 114 66 152 66 191 67 229 68 261 82 279 112 279H135C201 279 241 237 241 172 241 107 201 64 135 64z'
const TOP = 94, MID = TALL - 125, LOW = TALL - 38
const ROW = [
  { at: 0, wide: 306, is: solid(POT) },
  // The bar of the e is a small wave, like the liquid in the D.
  { at: 300, wide: 250, is: both(20, roll(ring(125, MID, 90, -2, -322), 33, 35, 36), roll(`M35 ${MID + 4}c30-20 56-20 88-4s58 12 92-4`, 25)) },
  { at: 541, wide: 208, is: roll(ring(122, MID, 88, -47, -313), 36, 36, 37) },
  { at: 748, wide: 248, is: both(30, roll(ring(122, MID, 87, 0, 360), 35), roll(`M210 ${TOP + 38}V${LOW}`, 37)) },
  { at: 999, wide: 222, is: both(30, roll(`M38 ${TOP + 38}V${LOW}`, 38), roll(`M38 ${TOP + 130}C38 ${TOP + 70} 68 ${TOP + 36} 112 ${TOP + 36}S184 ${TOP + 68} 184 ${TOP + 124}V${LOW}`, 36)) },
  { at: 1214, wide: 170, is: both(20, roll(`M78 ${TOP - 32}V${TALL - 92}C78 ${TALL - 54} 96 ${TALL - 37} 132 ${TALL - 37}`, 37, 35), roll(`M32 ${TOP + 34}H142`, 31)) },
]
/** Which of two neighbours gives way: 0 the first, 1 the second, and a half both. */
const GIVES = [1, 0.5, 0, 0.5, 1], GAP = 11, WIDE = ROW.at(-1).at + 174

// ---------------------------------------------------------------- pressed together
const cols = Math.ceil((WIDE + EDGE * 2) / STEP), rows = Math.ceil((TALL + EDGE * 2) / STEP), at = (i) => i * STEP - EDGE
const grid = (f) => { const g = new Float32Array(cols * rows); for (let j = 0; j < rows; j++) for (let i = 0; i < cols; i++) g[j * cols + i] = f(at(i), at(j)); return g }
const FAR = 99, alone = ROW.map((l) => grid((x, y) => (x < l.at - 90 || x > l.at + l.wide + 90 ? FAR : l.is(x - l.at, y))))
const hole = solid(WINDOW), window = grid((x, y) => (x < 306 ? hole(x, y) : FAR))
const clay = alone.map((g, n) => g.map((v, i) => {
  let d = n ? v : Math.max(v, -window[i])
  for (const m of [n - 1, n + 1]) { const other = alone[m]?.[i] ?? FAR, gives = m < n ? GIVES[m] : 1 - GIVES[n]; if (other < 90 && gives) d = meet(d, gives === 1 ? GAP - other : (v - other + GAP) / 2, 18) }
  return d
}))

/** Where a field is nothing: every line on its map at that height, closed, and always with what's less on the same side. */
function contour(g) {
  const next = new Map(), v = (i, j) => g[j * cols + i]
  // Where the line crosses one side of a square, with the name of that side: two squares share it, so it's what the pieces are joined by.
  const cut = (i, j, k, l) => { const a = v(i, j), b = v(k, l), t = a / (a - b); return { p: [at(i) + (k - i) * STEP * t, at(j) + (l - j) * STEP * t], id: (j * cols + i) * 2 + (l - j) } }
  for (let j = 0; j < rows - 1; j++) for (let i = 0; i < cols - 1; i++) {
    const n = (v(i, j) < 0 ? 1 : 0) | (v(i + 1, j) < 0 ? 2 : 0) | (v(i + 1, j + 1) < 0 ? 4 : 0) | (v(i, j + 1) < 0 ? 8 : 0)
    if (!n || n === 15) continue
    const side = { t: () => cut(i, j, i + 1, j), r: () => cut(i + 1, j, i + 1, j + 1), b: () => cut(i, j + 1, i + 1, j + 1), l: () => cut(i, j, i, j + 1) }
    for (const [from, to] of ['', 'tl', 'rt', 'rl', 'br', 'tl br', 'bt', 'bl', 'lb', 'tb', 'rt lb', 'rb', 'lr', 'tr', 'lt'][n].split(' ')) { const a = side[from](), b = side[to](); next.set(a.id, [a.p, b.id]) }
  }
  const out = []
  while (next.size) { const pts = []; let id = next.keys().next().value; for (let e; (e = next.get(id)); ) { pts.push(e[0]); next.delete(id); id = e[1] } out.push(pts) }
  return out
}

// ---------------------------------------------------------------- written down in as few curves as will do (Schneider's way of fitting them)
const less = (a, b) => [a[0] - b[0], a[1] - b[1]], dot = (a, b) => a[0] * b[0] + a[1] * b[1], unit = (a) => { const l = Math.hypot(...a) || 1; return [a[0] / l, a[1] / l] }, along = (p, d, k) => [p[0] + d[0] * k, p[1] + d[1] * k]
const bez = (c, t) => { const u = 1 - t, k = [u * u * u, 3 * u * u * t, 3 * u * t * t, t * t * t]; return [0, 1].map((a) => c.reduce((s, p, i) => s + p[a] * k[i], 0)) }
function curves(pts, t1, t2, off, deep = 0) {
  const first = pts[0], last = pts.at(-1), d = Math.hypot(...less(last, first)) / 3
  if (pts.length < 3) return [[first, along(first, t1, d), along(last, t2, d), last]]
  let u = [0]; pts.forEach((p, i) => i && u.push(u[i - 1] + Math.hypot(...less(p, pts[i - 1])))); u = u.map((v) => v / u.at(-1))
  let worst = 0, split = 0
  for (let round = 0; round < 24; round++) {
    let c00 = 0, c01 = 0, c11 = 0, x0 = 0, x1 = 0
    pts.forEach((p, i) => { const t = u[i], v = 1 - t, b1 = 3 * v * v * t, b2 = 3 * v * t * t, A = t1.map((q) => q * b1), B = t2.map((q) => q * b2), rest = less(p, [0, 1].map((a) => first[a] * (v * v * v + b1) + last[a] * (t * t * t + b2))); c00 += dot(A, A); c01 += dot(A, B); c11 += dot(B, B); x0 += dot(A, rest); x1 += dot(B, rest) })
    const det = c00 * c11 - c01 * c01; let a = det ? (x0 * c11 - x1 * c01) / det : d, b = det ? (c00 * x1 - c01 * x0) / det : d
    if (a < d * 0.05 || b < d * 0.05) a = b = d
    const c = [first, along(first, t1, a), along(last, t2, b), last]
    worst = 0; pts.forEach((p, i) => { const e = Math.hypot(...less(bez(c, u[i]), p)); if (e > worst) { worst = e; split = i } })
    if (worst < off) return [c]
    if (worst > off * 9) break
    u = u.map((t, i) => { const q = bez(c, t), h = 1e-3, q1 = bez(c, t + h), q0 = bez(c, t - h), v = [(q1[0] - q0[0]) / (2 * h), (q1[1] - q0[1]) / (2 * h)], w = [(q1[0] - 2 * q[0] + q0[0]) / (h * h), (q1[1] - 2 * q[1] + q0[1]) / (h * h)], e = less(q, pts[i]), down = dot(v, v) + dot(e, w); return down ? Math.max(0, Math.min(1, t - dot(e, v) / down)) : t })
  }
  split = Math.max(1, Math.min(pts.length - 2, split))
  const t = unit(less(pts[Math.max(0, split - 2)], pts[Math.min(pts.length - 1, split + 2)]))
  return [...curves(pts.slice(0, split + 1), t1, t, off, deep + 1), ...curves(pts.slice(split), t.map((v) => -v), t2, off, deep + 1)]
}
const area = (p) => Math.abs(p.reduce((s, a, i) => { const b = p[(i + 1) % p.length]; return s + a[0] * b[1] - b[0] * a[1] }, 0)) / 2
function write(pts, off, digits) {
  // Begun where it's straightest, so that the join doesn't show.
  const n = pts.length, turn = (i) => 1 - dot(unit(less(pts[(i + 4) % n], pts[i])), unit(less(pts[i], pts[(i + n - 4) % n]))), from = pts.reduce((best, _, i) => (turn(i) < turn(best) ? i : best), 0)
  const loop = Array.from({ length: n + 1 }, (_, i) => pts[(from + i) % n]), t = unit(less(loop[2], loop[n - 2])), k = 10 ** digits, tidy = (p) => p.map((v) => Math.round(v * k) / k)
  let here = tidy(loop[0]), out = `M${pack(here, k)}c`
  out += pack(curves(loop, t, t.map((v) => -v), off).flatMap(([, a, b, c]) => { const to = tidy(c), rel = [a, b, to].flatMap((p) => less(p, here)); here = to; return rel }), k)
  return out + 'z'
}
const draw = (g, off = 1.3, digits = 0) => contour(g).filter((p) => p.length > 14 && area(p) > 90).map((p) => write(p, off, digits)).join('')

// ---------------------------------------------------------------- lit
const blur = (g, s) => { const r = Math.ceil((s * 2.6) / STEP), k = Array.from({ length: r * 2 + 1 }, (_, i) => Math.exp(-0.5 * (((i - r) * STEP) / s) ** 2)), t = k.reduce((a, b) => a + b), pass = (from, dx, dy) => { const to = new Float32Array(from.length); for (let j = 0; j < rows; j++) for (let i = 0; i < cols; i++) { let v = 0; for (let q = -r; q <= r; q++) { const x = Math.min(cols - 1, Math.max(0, i + q * dx)), y = Math.min(rows - 1, Math.max(0, j + q * dy)); v += from[y * cols + x] * k[q + r] } to[j * cols + i] = v / t } return to }; return pass(pass(g, 1, 0), 0, 1) }
/** How bright each place is, from -1 to 1. Away from the edge it bulges like a cushion `fat` thick. */
function lit(g, fat, soft) {
  const high = blur(g.map((v) => { const s = Math.min(1, Math.max(0, -v) / fat); return fat * Math.sqrt(1 - (1 - s) ** 2) }), soft), L = [-0.36, -0.74, 0.57], out = new Float32Array(g.length)
  for (let j = 1; j < rows - 1; j++) for (let i = 1; i < cols - 1; i++) { const k = j * cols + i, dx = (high[k + 1] - high[k - 1]) / (2 * STEP), dy = (high[k + cols] - high[k - cols]) / (2 * STEP); out[k] = (L[2] - dx * L[0] - dy * L[1]) / Math.hypot(dx, dy, 1) }
  return out
}
const light = clay.map((g, n) => lit(g, n ? 36 : 40, n ? 7 : 6))
/** The part of a letter that's darker, or brighter, than `level`. */
const part = (n, level, more) => clay[n].map((v, i) => Math.max(v - 0.3, (more ? level - light[n][i] : light[n][i] - level) * 60))

const outline = clay.map((g) => draw(g, 0.45, 1)), all = (ns) => ns.map((n) => outline[n]).join('')
const steps = (ns, levels, fill, more) => levels.map((l) => `<path fill="${fill}" d="${ns.map((n) => draw(part(n, l, more))).join('')}"/>`).join('')
// Shade is the colour of whatever it's standing on, and in the app icon that's the tile. It only ever darkens, so dark letters on something pale don't go chalky.
// Light falls fully on pale clay and only a little on dark, where white would look like snow.
const DARK = 'var(--glass,{tile})', PALE = 'oklch(from currentColor 1 0 0/calc(.09 + .36*clamp(0,(l - .4)*2.5,1)))'
const art = (name, ns, dark, pale) => `<defs><path id="{id}${name}" d="${all(ns)}"/></defs>${[[3, 8, 0.13], [6, 17, 0.1]].map(([x, y, o]) => `<use href="#{id}${name}" opacity="${o}" transform="translate(${x} ${y})"/>`).join('')}<g style="isolation:isolate"><use href="#{id}${name}" fill="color-mix(in oklab,currentColor 90%,${DARK})"/><g style="mix-blend-mode:darken" fill-opacity="${+(0.56 / dark.length).toFixed(3)}">${steps(ns, dark, DARK)}</g>${steps(ns, pale, PALE, true)}</g>`
// The app's icon: a cushion of the same clay, lit from the same side, with the mark pressed into it a little.
const puff = (a, b, fill, o) => `<path fill="${fill}" opacity="${o}" d="M0 0h512v512H0zM${a} ${a + 150}C${a} ${a + 42} ${a + 42} ${a} ${a + 150} ${a}H${512 - b - 150}C${512 - b - 42} ${a} ${512 - b} ${a + 42} ${512 - b} ${a + 150}V${512 - b - 150}C${512 - b} ${512 - b - 42} ${512 - b - 42} ${512 - b} ${512 - b - 150} ${512 - b}H${a + 150}C${a + 42} ${512 - b} ${a} ${512 - b - 42} ${a} ${512 - b - 150}z" fill-rule="evenodd"/>`
const TILE = `<linearGradient id="{id}b" x1=".2" y1="0" x2=".7" y2="1"><stop stop-color="color-mix(in oklab,{tile2},#fff 12%)"/><stop offset="1" stop-color="{tile}"/></linearGradient><path fill="url(#{id}b)" d="M0 0h512v512H0z"/>${[14, 26, 38, 50].map((v) => puff(-60, v, '#000', 0.09)).join('')}${[12, 22, 32].map((v) => puff(v, -60, '#fff', 0.08)).join('')}`
const text = `import type { LogoArt } from '../logo.ts'

// Modelled by scripts/logos/clay.mjs: change that and run it again, not this.
export default {
  box: [308, ${TALL}], wide: ${WIDE}, wave: { high: 34, long: 300 },
  inside: '${WINDOW}',
  back: '<path d="${WINDOW}" opacity=".34"/>',
  front: '${art('p', [0], [0.52, 0.42, 0.31, 0.19, 0.06, -0.08, -0.22], [0.7, 0.79, 0.87])}<path fill="none" stroke="#fff" stroke-width="12" stroke-linecap="round" opacity=".36" d="M91 158c-2-30 2-52 18-66"/>',
  letters: '${art('w', [1, 2, 3, 4, 5], [0.5, 0.36, 0.2, 0.02, -0.18], [0.74, 0.85])}',
  tile: '${TILE}',
} satisfies LogoArt
`
writeFileSync(new URL('../../src/look/logos/clay.ts', import.meta.url), text)
console.log((text.length / 1024).toFixed(1), 'KB')
