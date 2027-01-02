// Decant's name for Ocean, standing in the sea. node scripts/worlds/ocean-logo.mjs writes src/look/worlds/ocean.logo.ts.
// The letters are tubes of glass bent from single lines. One waterline runs through all of them, and it's the same one the liquid in the D has when it's
// half full. What's under it is drawn a second time the way water shows it: moved to one side, a little shallower, and the colour of the sea.
import { writeFileSync } from 'node:fs'
import { ribbon, smooth, thin, trace } from './pen.mjs'

const n = (v) => +v.toFixed(1)
const H = 344, D = 308, LINE = H / 2
/** The swell. logo.ts draws the one in the D from the same numbers, so they meet at the glass. */
const WAVE = { high: 26, long: 400 }, FROM = -1.2 * D - 0.1 * WAVE.long

// ---- the water
const half = WAVE.long / 2
/** How high the water is at x. */
const level = (x) => {
  const at = (((x - FROM) % WAVE.long) + WAVE.long) % WAVE.long, up = at < half, u = (up ? at : at - half) / half
  // Along is a cubic in t, so t is found by halving.
  let lo = 0, hi = 1
  for (let i = 0; i < 24; i++) { const t = (lo + hi) / 2, v = 3 * (1 - t) ** 2 * t * 0.36 + 3 * (1 - t) * t * t * 0.64 + t ** 3; if (v < u) lo = t; else hi = t }
  const t = (lo + hi) / 2, y = 3 * t * (1 - t) * WAVE.high
  return LINE + (up ? -y : y)
}
const crest = (times) => `M${n(FROM)} ${LINE}c${n(half * 0.36)}-${WAVE.high} ${n(half * 0.64)}-${WAVE.high} ${half} 0${`s${n(half * 0.64)} ${WAVE.high} ${half} 0s${n(half * 0.64)}-${WAVE.high} ${half} 0`.repeat(times)}`

/** Where a point is seen once it's under water. */
const ASIDE = 13
const seen = ([x, y]) => {
  const top = level(x), deep = y - top
  if (deep <= 0) return [x, y]
  return [x - ASIDE + 2.6 * Math.sin(deep / 27 + x / 300), top + deep * 0.985]
}

// ---- the letters
const W = 56, hs = W / 2, TOP = 82, BASE = 330, CY = (TOP + BASE) / 2, RY = (BASE - TOP - W) / 2, RX = 88
const on = (c, deg, rx = RX, ry = RY) => `${n(c + rx * Math.cos((deg * Math.PI) / 180))} ${n(CY + ry * Math.sin((deg * Math.PI) / 180))}`
const letters = []
let at = D + 27
{
  // The bar of the e lies right under the surface, so the surface is its upper edge. It climbs a little, the way old ones do.
  const c = at + hs + RX, lean = (Math.asin((CY - level(c + 78)) / RY) * 180) / Math.PI, l = c - RX, r = c + RX * Math.cos((lean * Math.PI) / 180) + ASIDE + 5
  letters.push({ name: 'e', c, d: [`M${on(c, -lean)}A${RX} ${RY} 0 0 0 ${n(c - RX)} ${CY}A${RX} ${RY} 0 0 0 ${on(c, 46)}`], bar: Array.from({ length: 12 }, (_, i) => { const x = l + ((r - l) * i) / 11; return [x, level(x) + 11] }) })
  at = c + RX + hs + 16
}
{ const c = at + hs + RX; letters.push({ name: 'c', c, d: [`M${on(c, -46)}A${RX} ${RY} 0 1 0 ${on(c, 46)}`] }); at = c + RX * Math.cos(0.8) + hs + 19 }
{ const c = at + hs + RX; letters.push({ name: 'a', c, d: [`M${n(c + RX)} ${CY}A${RX} ${RY} 0 1 1 ${n(c + RX)} ${n(CY - 0.1)}`, `M${n(c + RX)} ${TOP + hs}V${BASE - hs}`] }); at = c + RX + hs + 31 }
{ const s = at + hs, w = 2 * RX - 10, r = w / 2; letters.push({ name: 'n', c: s + r, r, d: [`M${n(s)} ${TOP + hs}V${BASE - hs}`, `M${n(s)} ${n(TOP + hs + r)}a${r} ${r} 0 0 1 ${w} 0V${BASE - hs}`] }); at = s + w + hs + 20 }
{ const s = at + hs + 22; letters.push({ name: 't', c: s, d: [`M${n(s)} 36V${BASE - hs - 50}a50 50 0 0 0 50 50h12`, `M${n(at + hs - 8)} ${TOP + hs + 2}h${106}`] }); at = s + 50 + 12 + hs }
const WIDE = Math.ceil(at + 2)

const traced = (d) => trace(d, 3).map((s) => s.pts)
const line = (pts, closed = false) => smooth(thin(pts, 0.18), closed, 1)
const dry = (l) => l.d.join('')
/** The same letter, under water. */
const wet = (l) => l.d.flatMap(traced).map((pts) => line(pts.map(seen))).join('')

// ---- the D: a ship's window
const shape = (t) => { const r = 78 - t, R = 172 - t; return `M${t} 78a${r} ${r} 0 0 1 ${r}-${r}h${D - 172 - 78}a${R} ${R} 0 0 1 0 ${H - 2 * t}h-${D - 172 - 78}a${r} ${r} 0 0 1-${r}-${r}z` }
const RING = 47
const below = (d) => line(traced(d)[0].map(seen), true)
/** The outline the liquid is cut to: as the window is above the water, and where the water shows it below. */
const inside = below(shape(RING - 2))
/** Along the middle of the ring, evenly: its bolts. */
const mid = traced(shape(RING / 2))[0], bolts = Array.from({ length: 8 }, (_, i) => mid[Math.round(((i + 0.5) / 8) * (mid.length - 1))])
const dot = ([x, y], r) => `M${n(x - r)} ${n(y)}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0-${2 * r} 0z`
const up = bolts.filter(([x, y]) => y < level(x)), down = bolts.filter(([x, y]) => y >= level(x)).map(seen)
/** A shine along a line: full in the middle, nothing at its ends. */
const shine = (d, w) => smooth(thin(ribbon(trace(d, 3)[0].pts, (t) => w * Math.sin(Math.PI * t) ** 0.7), 0.15), true, 1)

const SEA = '#1f9db8', ink = (much) => `color-mix(in oklab,currentColor ${much}%,${SEA})`
const clip = (id, d) => `<clipPath id="{id}${id}"><path d="${d}"/></clipPath>`
/** What's above the line, and what's under it. The second reaches a hair up behind the first, so that nothing shows between them. */
const over = `${crest(8)}V-400H${n(FROM)}z`, under = `${crest(8).replace(`M${n(FROM)} ${LINE}`, `M${n(FROM)} ${LINE - 3}`)}V900H${n(FROM)}z`
const grad = (id, y1, y2, stops) => `<linearGradient id="{id}${id}" x1="0" y1="${y1}" x2="0" y2="${y2}" gradientUnits="userSpaceOnUse">${stops.map(([o, c, a = 1]) => `<stop offset="${o}" stop-color="${c}"${a === 1 ? '' : ` stop-opacity="${a}"`}/>`).join('')}</linearGradient>`

const rim = 9
const front = [
  clip('u', over), clip('w', under), grad('r', LINE - 10, H, [[0, ink(64)], [1, ink(30)]]), grad('k', 0, LINE, [[0, SEA, 0.06], [1, SEA, 0.28]]),
  // Glass in front of the liquid: a shine that bends with the window, and its answer on the far side.
  `<path d="${shine(`M${RING + 21} 214V98a31 31 0 0 1 31-31h74`, 17)}" fill="#fff" opacity=".55"/><path d="${shine('M228 226a112 112 0 0 1-76 62', 12)}" fill="#fff" opacity=".34"/>`,
  `<g clip-path="url(#{id}w)"><path d="${below(shape(0))}${below(shape(RING))}" fill="url(#{id}r)" fill-rule="evenodd"/></g>`,
  `<g clip-path="url(#{id}u)" fill-rule="evenodd"><path d="${shape(0)}${shape(RING)}" fill="currentColor"/><path d="${shape(rim)}${shape(RING - rim)}" fill="url(#{id}k)"/></g>`,
  `<path d="${shine(`M14 118V80a62 62 0 0 1 62-62h54`, 10)}" fill="#fff"/>`,
  `<path d="${[...up, ...down].map((p) => dot(p, 8.5)).join('')}" fill="#06394c" opacity=".55"/><path d="${[...up, ...down].map(([x, y]) => dot([x - 2, y - 2.4], 3.4)).join('')}" fill="#fff" opacity=".7"/>`,
].join('')
const back = `<path d="${inside}" fill="currentColor" opacity=".14"/>`

const stroke = (w) => `fill="none" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round"`
const group = (l, d) => `<g class="${l.name}">${d}</g>`, path = (d, more = '') => `<path ${more}d="${d}"/>`
/** The shine on each tube, a little to the upper left of its middle: round the shoulder of the round ones, down the side of the straight ones. */
const arc = (c, rx, ry, from, to, top = CY) => `M${n(c + rx * Math.cos((from * Math.PI) / 180))} ${n(top + ry * Math.sin((from * Math.PI) / 180))}A${rx} ${ry} 0 0 1 ${n(c + rx * Math.cos((to * Math.PI) / 180))} ${n(top + ry * Math.sin((to * Math.PI) / 180))}`
const glint = { e: (l) => [arc(l.c, RX + 11, RY + 11, 207, 274)], c: (l) => [arc(l.c, RX + 11, RY + 11, 207, 274)], a: (l) => [arc(l.c, RX + 11, RY + 11, 207, 266)], n: (l) => [arc(l.c, l.r + 11, l.r + 11, 222, 292, TOP + hs + l.r), `M${n(l.c - l.r - 12)} 152V${TOP + hs - 4}`], t: (l) => [`M${n(l.c - 12)} 92V32`, `M${n(l.c - 42)} ${TOP + hs - 9}h54`] }
/** The surface, as far as it can be made out between the letters. */
const surface = [`<linearGradient id="{id}y" x1="${D - 20}" x2="${WIDE + 12}" gradientUnits="userSpaceOnUse"><stop stop-color="#fff" stop-opacity=".5"/><stop offset=".92" stop-color="#fff" stop-opacity=".4"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>`,
  `<path d="${line(Array.from({ length: 70 }, (_, i) => { const x = D - 8 + ((WIDE + 12 - D) * i) / 69; return [x, level(x)] }))}" fill="none" stroke="url(#{id}y)" stroke-width="6"/>`].join('')
const drawn = [
  surface,
  clip('a', over), clip('b', under), grad('g', LINE - 10, BASE, [[0, ink(64)], [1, ink(30)]]), grad('h', 0, LINE + 18, [[0, SEA, 0.06], [1, SEA, 0.34]]),
  `<g clip-path="url(#{id}b)"><g stroke="url(#{id}g)" ${stroke(W)}>${letters.map((l) => group(l, path(wet(l)) + (l.bar ? path(line(l.bar.map(seen)), 'stroke-width="34" ') : ''))).join('')}</g></g>`,
  `<g clip-path="url(#{id}a)" ${stroke(W)}><g stroke="currentColor">${letters.map((l) => group(l, path(dry(l)))).join('')}</g><g stroke="url(#{id}h)" stroke-width="${W - 2 * rim}">${letters.map((l) => group(l, path(dry(l)))).join('')}</g>` +
    `<g fill="#fff" stroke="none">${letters.map((l) => group(l, path(glint[l.name](l).map((d) => shine(d, 10)).join('')))).join('')}</g></g>`,
].join('')

// ---- the app icon: the same window, and above it the surface as somebody diving sees it
const RAYS = [[-64, 30], [-39, 20], [-17, 34], [12, 18], [31, 36], [58, 24]]
/** A ring of light on the underside of the swell: round, but never quite. */
const ripple = (rx, ry, w, seed) => { const pts = Array.from({ length: 90 }, (_, i) => { const a = (i / 90) * 2 * Math.PI, k = 1 + 0.055 * Math.sin(a * 7 + seed) + 0.03 * Math.sin(a * 11 - seed * 2); return [256 + rx * k * Math.cos(a), -34 + ry * k * Math.sin(a)] }); return `<path d="${smooth(pts, true, 1)}" stroke-width="${w}"/>` }
const air = [[56, 410, 15], [40, 350, 8], [80, 340, 5], [430, 150, 11], [452, 108, 6], [408, 446, 8]]
const tile = [
  `<radialGradient id="{id}s" cx="256" cy="-60" r="650" gradientUnits="userSpaceOnUse"><stop stop-color="#f2fffb"/><stop offset=".12" stop-color="#b6f3ec"/><stop offset=".24" stop-color="#45bfcd"/><stop offset=".46" stop-color="#12809a"/><stop offset=".74" stop-color="#0a4c6b"/><stop offset="1" stop-color="#052741"/></radialGradient>`,
  `<linearGradient id="{id}x" x1="0" y1="0" x2="0" y2="470" gradientUnits="userSpaceOnUse"><stop stop-color="#e6fffa" stop-opacity=".5"/><stop offset="1" stop-color="#e6fffa" stop-opacity="0"/></linearGradient>`,
  `<path d="M0 0h512v512H0z" fill="url(#{id}s)"/>`,
  `<path d="${RAYS.map(([a, w]) => { const t = (deg) => Math.tan((deg * Math.PI) / 180), y = 560; return `M${n(256 + t(a) * 40)} -20L${n(256 + t(a - w / 5) * y)} ${y - 40}H${n(256 + t(a + w / 5) * y)}z` }).join('')}" fill="url(#{id}x)" opacity=".5"/>`,
  `<g fill="none" stroke="#f2fffb">${[[150, 62, 11, 0.4, 0.8], [232, 96, 8, 1.9, 0.5], [322, 134, 6, 3.1, 0.3]].map(([a, b, w, k, o]) => `<g opacity="${o}">${ripple(a, b, w, k)}</g>`).join('')}</g>`,
  `<g fill="#e6fffa" fill-opacity=".16" stroke="#e6fffa" stroke-opacity=".75" stroke-width="3.5">${air.map(([x, y, r]) => `<circle cx="${x}" cy="${y}" r="${r}"/>`).join('')}</g>`,
].join('')

const code = `// Decant's name standing in the sea, and a ship's window for its D. Drawn by scripts/worlds/ocean-logo.mjs: change it there.
import type { LogoArt } from '../logo'

export default {
  box: [${D}, ${H}],
  wide: ${WIDE},
  wave: { high: ${WAVE.high}, long: ${WAVE.long} },
  inside: '${inside}',
  back: '${back}',
  front: '${front}',
  letters: '${drawn}',
  tile: '${tile}',
} satisfies LogoArt
`
writeFileSync('src/look/worlds/ocean.logo.ts', code)
console.log('logo', WIDE, (code.length / 1024).toFixed(1), 'KB')
