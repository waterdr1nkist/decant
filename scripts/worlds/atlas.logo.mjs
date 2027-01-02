// The name as the title of an old chart: a D whose bowl is a waxing moon with a graduated edge, and the rest in a copperplate italic.
// node scripts/worlds/atlas.logo.mjs writes src/look/worlds/atlas.logo.ts. Every letter starts as a single line here, and the pen makes it thick going down and thin going up.
import { writeFileSync } from 'node:fs'
import { ribbon, smooth, star, straight, thin, trace } from './pen.mjs'
const SLANT = Math.tan((12 * Math.PI) / 180), BASE = 344, n1 = (v) => Math.round(v * 10) / 10
const area = (p) => p.reduce((s, q, i) => { const n = p[(i + 1) % p.length]; return s + q[0] * n[1] - n[0] * q[1] }, 0)
/** One stroke, leaning. They all go round the same way, so where two cross there's never a hole. */
const stroke = (d, x, thick = 44, hair = 17) => trace(d, 2.5).map((s) => { const shape = ribbon(s.pts, (t, a) => (hair + (thick - hair) * Math.max(0, Math.sin(a)) ** 1.2) * Math.min(1, 0.55 + t * 7, 0.55 + (1 - t) * 7)).map(([u, v]) => [u + x + (BASE - v) * SLANT, v]); return smooth(thin(area(shape) < 0 ? shape.reverse() : shape, 0.35), true, 1) }).join('')
const dot = (x, y, r, at) => `M${n1(x + at + (BASE - y) * SLANT - r)} ${y}a${r} ${r} 0 1 1 ${2 * r} 0a${r} ${r} 0 1 1 ${-2 * r} 0z`
const LETTERS = [
  [300, ['M34 256C88 252 142 226 142 180C142 152 124 137 99 137C53 137 22 190 22 250C22 310 50 341 90 341C122 341 146 322 164 296']],
  [462, ['M146 180C142 152 124 137 100 137C54 137 22 190 22 250C22 310 50 341 90 341C122 341 146 322 164 296'], [[142, 180, 19]]],
  [622, ['M168 172C154 148 130 137 108 137C56 137 22 198 22 258C22 310 44 341 76 341C116 341 152 288 168 236', 'M176 134V292C176 328 186 341 202 341C218 341 232 326 242 304']],
  [846, ['M22 184C30 154 46 138 62 138', 'M66 136V344', 'M66 262C82 192 124 137 158 137C186 137 192 160 192 192V292C192 328 202 341 218 341C234 341 248 326 258 304']],
  [1086, ['M78 62V288C78 326 90 341 112 341C132 341 150 326 160 306']],
]
const letters = LETTERS.map(([x, lines, dots = []]) => lines.map((d) => stroke(d, x)).join('') + dots.map(([a, b, r]) => dot(a, b, r, x)).join('')).join('')
// The cross of the t is a star, drawn out sideways.
const cross = (() => { const x = 1086 + 84 + (BASE - 144) * SLANT, y = 144, p = [[-74, 0], [-15, -9], [0, -30], [15, -9], [74, 0], [15, 9], [0, 30], [-15, 9]]; return straight(p.map(([u, v]) => [x + u, y + v]), true, 1) })()
// A mark for every seven and a half degrees, cut into the thick of the moon.
const marks = Array.from({ length: 19 }, (_, k) => (-67.5 + k * 7.5) * (Math.PI / 180)).map((a, k) => { const r2 = 161, r1 = r2 - (k % 3 ? 14 : 24) * Math.cos(a) ** 0.6, w = 3.1, c = Math.cos(a), s = Math.sin(a), at = (r, q) => [136 + r * c - q * s, 172 + r * s + q * c]; return straight([at(r1, -w), at(r2, -w), at(r2, w), at(r1, w)], true, 1) }).join('')
const D = 'M0 0H136A172 172 0 0 1 136 344H0V325H36V19H0zM86 19V325H130C200 325 240 262 240 172C240 82 200 19 130 19z'
const ring = (r) => `<circle cx="256" cy="256" r="${r}"/>`, ticks = Array.from({ length: 72 }, (_, k) => { const a = (k * Math.PI) / 36, r = k % 6 ? 213 : 206; return `M${n1(256 + 221 * Math.cos(a))} ${n1(256 + 221 * Math.sin(a))}L${n1(256 + r * Math.cos(a))} ${n1(256 + r * Math.sin(a))}` }).join('')
const tile = `<rect width="512" height="512" rx="116" fill="#15234b"/><g fill="none" stroke="#d9b263">${ring(232).replace('/>', ' stroke-width="7"/>')}${ring(221).replace('/>', ' stroke-width="2"/>')}<path stroke-width="3.5" d="${ticks}"/></g><path fill="#f1d698" d="${star(74, 74, 20, 0.14)}${star(438, 438, 20, 0.14)}${star(438, 74, 12, 0.14)}${star(74, 438, 12, 0.14)}"/>`
writeFileSync('src/look/worlds/atlas.logo.ts', `// Drawn by scripts/worlds/atlas.logo.mjs.
import type { LogoArt } from '../logo'

export default {
  box: [308, 344], wide: 1262,
  inside: 'M82 14H132C206 14 246 80 246 172C246 264 206 330 132 330H82z',
  front: \`<path fill="currentColor" fill-rule="evenodd" d="${D}${marks}"/>\`,
  letters: \`<path fill="currentColor" d="${letters}${cross}"/>\`,
  tile: \`${tile}\`,
} satisfies LogoArt
`)
