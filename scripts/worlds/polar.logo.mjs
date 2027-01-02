// The name of Decant for Northern Lights. The D is a lantern of ice with cut sides, and the liquid is the light in it. The letters are bars of ice: two long flats
// that meet along a ridge, one of them lit, with the aurora's green and violet caught in some, and snow lying on top. Writes src/look/worlds/polar.logo.ts.
// Run it with: node scripts/worlds/polar.logo.mjs
import { writeFileSync } from 'node:fs'
import { chance } from './pen.mjs'

const n = (v) => String(Math.round(v * 10) / 10).replace(/^(-?)0\./, '$1.'), path = (p) => `M${p.map(([x, y]) => `${n(x)} ${n(y)}`).join('L')}z`
const unit = ([x, y]) => { const l = Math.hypot(x, y) || 1; return [x / l, y / l] }, LIGHT = unit([-0.55, -0.83])
/** How a flat that faces `out` is painted over the colour of the letters. */
function face(points, out, k) {
  const b = out[0] * LIGHT[0] + out[1] * LIGHT[1], d = path(points), tint = (out[0] > 0.3 && out[1] < 0.3) ? ['#39e6a2', 0.3] : (out[1] > 0.3 && k % 2) ? ['#9a7bff', 0.28] : null
  return (b > 0 ? `<path d="${d}" fill="#fff" fill-opacity="${n(0.06 + b * 0.26)}"/>` : `<path d="${d}" fill="#0a2a4d" fill-opacity="${n(0.05 - b * 0.24)}"/>`) + (tint ? `<path d="${d}" fill="${tint[0]}" fill-opacity="${tint[1]}"/>` : '')
}
/** A bar along a line, mitred where it turns. Its open ends come to a point, like crystals do. */
function bar(line, w, { closed = false, tip = 13 } = {}) {
  const m = line.length, dir = (i) => unit([line[(i + 1) % m][0] - line[i][0], line[(i + 1) % m][1] - line[i][1]])
  const side = (s) => line.map((p, i) => {
    const a = i || closed ? dir((i + m - 1) % m) : dir(0), b = i < m - 1 || closed ? dir(i) : dir(m - 2), na = [-a[1] * s, a[0] * s], nb = [-b[1] * s, b[0] * s], v = unit([na[0] + nb[0], na[1] + nb[1]]), k = (w / 2) / Math.max(0.5, v[0] * na[0] + v[1] * na[1])
    return [p[0] + v[0] * k, p[1] + v[1] * k]
  })
  const l = side(-1), r = side(1), base = [], faces = [], count = closed ? m : m - 1
  const a = dir(0), z = dir(m - 2), from = closed ? line[0] : [line[0][0] - a[0] * tip, line[0][1] - a[1] * tip], to = closed ? line[0] : [line[m - 1][0] + z[0] * tip, line[m - 1][1] + z[1] * tip]
  if (closed) base.push(path(l) + path(r.slice().reverse())); else base.push(path([from, ...l, to, ...r.slice().reverse()]))
  for (let i = 0; i < count; i++) {
    const j = (i + 1) % m, d = dir(i), p = !closed && i === 0 ? from : line[i], q = !closed && i === count - 1 ? to : line[j]
    faces.push(face([p, l[i], l[j], q], [d[1], -d[0]], i), face([p, q, r[j], r[i]], [-d[1], d[0]], i + 1))
  }
  return { base: base.join(''), faces: faces.join('') }
}
/** Snow lying from a to b. */
function snow(seed, a, b, high) {
  const r = chance(seed), k = Math.max(4, Math.round((b[0] - a[0]) / 22)), top = [], low = [], fold = []
  for (let i = 0; i <= k; i++) { const t = i / k, x = a[0] + (b[0] - a[0]) * t, y = a[1] + (b[1] - a[1]) * t, f = Math.sin(Math.PI * (0.1 + t * 0.8)) ** 0.6; top.push([x, y - high * f * r.from(0.84, 1.04)]); low.push([x, y + high * (i % 2 ? r.from(0.3, 0.52) : r.from(0.02, 0.2))]); fold.push([x, y - high * 0.16 * f]) }
  return `<path d="${path([...top, ...low.slice().reverse()])}" fill="#f6fbff"/><path d="${path([...fold, ...low.slice().reverse()])}" fill="#a9c8e6"/>`
}

// ---- the D
const outer = [[34, 0], [172, 0], [248, 36], [300, 112], [300, 232], [248, 308], [172, 344], [34, 344], [0, 310], [0, 34]], inner = [[50, 46], [160, 46], [212, 72], [250, 128], [250, 216], [212, 272], [160, 298], [50, 298], [46, 294], [46, 50]]
const ridge = outer.map((p, i) => [(p[0] + inner[i][0]) / 2, (p[1] + inner[i][1]) / 2])
const faces = outer.map((p, i) => { const j = (i + 1) % outer.length, q = outer[j], o = unit([q[1] - p[1], p[0] - q[0]]); return face([p, q, ridge[j], ridge[i]], o, i) + face([ridge[i], ridge[j], inner[j], inner[i]], [-o[0], -o[1]], i + 1) }).join('')
const mid = [150, 172], inside = inner.map(([x, y]) => [x + Math.sign(x - mid[0]) * 2, y + Math.sign(y - mid[1]) * 2])
// Its far sides are seen through the near ones, and there's a fine crack in the front.
const back = `<path d="${path(inside)}" fill="currentColor" fill-opacity=".15"/><path d="M84 48v248M206 72v200" stroke="currentColor" stroke-opacity=".26" stroke-width="5" fill="none"/>`
const front = `<path d="${path(outer)}${path(inner.slice().reverse())}" fill="currentColor"/>${faces}<path d="M62 70v170" stroke="#fff" stroke-opacity=".7" stroke-width="9"/>${snow('D', [22, 6], [214, 10], 36)}`

// ---- e, c, a, n, t
const W = 56, LETTERS = [
  { wide: 200, bars: [{ line: [[34, 229], [175, 229], [175, 174], [134, 133], [66, 133], [25, 174], [25, 278], [66, 319], [136, 319], [168, 296]] }], lies: [[46, 110], [154, 110]] },
  { wide: 184, bars: [{ line: [[160, 160], [130, 133], [66, 133], [25, 174], [25, 278], [66, 319], [130, 319], [160, 292]] }], lies: [[46, 110], [148, 110]] },
  { wide: 200, bars: [{ line: [[175, 174], [134, 133], [66, 133], [25, 174], [25, 278], [66, 319], [134, 319], [175, 278]], closed: true }, { line: [[175, 122], [175, 332]] }], lies: [[44, 110], [150, 110]] },
  { wide: 196, bars: [{ line: [[25, 122], [25, 332]] }, { line: [[40, 168], [74, 133], [130, 133], [171, 174], [171, 332]] }], lies: [[66, 110], [152, 110]] },
  { wide: 146, bars: [{ line: [[58, 56], [58, 282], [94, 319], [128, 319]] }, { line: [[14, 133], [124, 133]], w: 50 }], lies: [[82, 112], [134, 113]] },
]
let x = 330
const letters = LETTERS.map((l, i) => { const at = x; x += l.wide + [20, 16, 30, 16, 0][i]; const b = l.bars.map((o) => bar(o.line, o.w ?? W, o)); return `<g transform="translate(${at})">${b.map((v) => `<path d="${v.base}" fill="currentColor"/>${v.faces}`).join('')}${snow(`letter ${i}`, ...l.lies, 25)}</g>` }).join('')

// ---- the tile: a clear night, a curtain of light with its rays and its folds, and two hills
const r = chance('tile'), rays = []
for (let i = 0; i < 74; i++) { const t = i / 73, px = -14 + t * 540 + 26 * Math.sin(t * 15), low = 232 - 118 * t + 44 * Math.sin(t * 7.4 + 0.6), high = 150 + 70 * Math.sin(t * 9 + 2) + r.from(-22, 22); rays.push(`<path d="M${n(px - 6)} ${n(low)}h12v-${n(high)}h-12z" fill="url(#{id}r)" fill-opacity="${n(0.26 + 0.34 * Math.abs(Math.cos(t * 15)) * r.from(0.6, 1))}"/>`) }
const stars = Array.from({ length: 24 }, () => `<circle cx="${n(r.from(20, 492))}" cy="${n(r.from(16, 300))}" r="${n(r.from(0.9, 2.3))}"/>`).join('')
const tile = `<defs><linearGradient id="{id}s" x1="0" y1="0" x2="0" y2="1"><stop stop-color="#060b1e"/><stop offset=".6" stop-color="#0e2743"/><stop offset="1" stop-color="#1b4a63"/></linearGradient><linearGradient id="{id}r" x1="0" y1="0" x2="0" y2="1"><stop stop-color="#8a5cff" stop-opacity="0"/><stop offset=".4" stop-color="#6d6cff" stop-opacity=".5"/><stop offset=".72" stop-color="#2fe0a6"/><stop offset=".93" stop-color="#7dffc4"/><stop offset="1" stop-color="#ff8ad0" stop-opacity="0"/></linearGradient></defs><path d="M0 0h512v512H0z" fill="url(#{id}s)"/><g fill="#e8f5ff" fill-opacity=".8">${stars}</g>${rays.join('')}<path d="M0 400 74 318 128 372 196 300 300 420 372 322 436 384 512 330V512H0z" fill="#12283f"/><path d="M74 318 128 372 150 420 92 430 84 372zM196 300 300 420 214 430 226 374 200 350zM372 322 436 384 452 430 388 430 396 376z" fill="#4d7ea6"/><path d="M0 424 120 404 260 428 390 408 512 426V512H0z" fill="#cfe4f6"/><path d="M0 452 150 436 300 460 512 444V512H0z" fill="#9fc2e2"/>`

writeFileSync('src/look/worlds/polar.logo.ts', `// Made by scripts/worlds/polar.logo.mjs: a lantern of cut ice, and letters of the same with snow on them.
import type { LogoArt } from '../logo'

export default {
  box: [300, 344], wide: ${Math.ceil(x)}, wave: { high: 15, long: 210 },
  inside: '${path(inside)}',
  back: '${back}',
  front: '${front}',
  letters: '${letters}',
  tile: '${tile}',
} satisfies LogoArt
`)
console.log('polar.logo.ts', (front.length + letters.length + tile.length) / 1024 | 0, 'KB')
