// Draws Decant's name for the Paper look the way you'd write it with a pen, and fills the D with a marker: node scripts/logos/paper.mjs
// Everything comes from seeds, so running it again draws the very same hand.
import { readFileSync, writeFileSync } from 'node:fs'
import { chance, length, past, smooth, sway, thin, trace, wander } from '../worlds/pen.mjs'

const INK = 38, h = INK / 2, ease = (t) => t * (2 - t)
/** The outline of a line with round ends, as wide as `wide(how far along)` says. */
function nib(pts, wide) {
  const n = pts.length, left = [], right = [], long = length(pts)
  let at = 0
  const way = (i) => { const a = pts[Math.max(0, i - 1)], b = pts[Math.min(n - 1, i + 1)], l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; return [(b[0] - a[0]) / l, (b[1] - a[1]) / l] }
  pts.forEach((p, i) => { if (i) at += Math.hypot(p[0] - pts[i - 1][0], p[1] - pts[i - 1][1]); const [c, s] = way(i), w = wide(at, long) / 2; left.push([p[0] + s * w, p[1] - c * w]); right.push([p[0] - s * w, p[1] + c * w]) })
  const end = (i, w, turn) => { const [c, s] = way(i), a = Math.atan2(s, c) + turn; return Array.from({ length: 7 }, (_, k) => { const q = a - Math.PI / 2 + (Math.PI * (k + 1)) / 8; return [pts[i][0] + Math.cos(q) * w, pts[i][1] + Math.sin(q) * w] }) }
  return [...left, ...end(n - 1, wide(long, long) / 2, 0), ...right.reverse(), ...end(0, wide(0, long) / 2, Math.PI)]
}
const outline = (pts, wide) => smooth(thin(nib(pts, wide), 0.4), true, 1)
/** One line of the pen: it drifts off a little on a long way, and presses harder here and there. */
function line(d, seed, { wobble = 2.6, before = 0, after = 0, vary = 0.055 } = {}) {
  const a = wander(`${seed} a`), b = wander(`${seed} b`)
  return outline(sway(past(trace(d, 7)[0].pts, before, after), (at) => a(0.5 + at / 130) * wobble), (at, long) => INK * (1 + vary * b(at / 85)) * (0.74 + 0.26 * ease(Math.min(1, at / 46, (long - at) / 46))))
}
const r = 118 - h, cy = 226, top = 108 + h, low = 344 - h
// ---- the D: down the side first, then round from the top, and past the corner each time
const D = line('M36 8C38 110 31 230 33 341', 'stem') + line(`M9 ${h + 12}C50 ${h + 5} 92 ${h + 2} 134 ${h + 2}C232 ${h + 2} ${308 - h} 82 ${308 - h} 173C${308 - h} 262 232 ${low - 1} 132 ${low - 1}C90 ${low - 1} 48 ${low - 3} 4 ${low - 8}`, 'bowl')
// ---- the letters
const out = []
let x = 308 + 32
{ const c = x + 116; out.push(line(`M${c - r + 20} ${cy + 14}C${c - 24} ${cy + 11} ${c + 52} ${cy - 2} ${c + r - 3} ${cy - 20}C${c + r - 14} ${cy - 76} ${c + 44} ${top} ${c - 2} ${top}C${c - 60} ${top} ${c - r} ${cy - 54} ${c - r} ${cy + 4}C${c - r} ${cy + 62} ${c - 52} ${low} ${c + 6} ${low}C${c + 40} ${low} ${c + 66} ${low - 13} ${c + 88} ${low - 40}`, 'e')); x = c + 116 + 22 }
{ const c = x + 116; out.push(line(`M${c + 80} ${top + 32}C${c + 58} ${top + 8} ${c + 32} ${top} ${c + 4} ${top}C${c - 58} ${top} ${c - r} ${cy - 54} ${c - r} ${cy + 2}C${c - r} ${cy + 60} ${c - 54} ${low} ${c + 6} ${low}C${c + 38} ${low} ${c + 62} ${low - 12} ${c + 84} ${low - 38}`, 'c')); x = c + 84 + h + 20 }
{ const c = x + 116; out.push(line(`M${c + r - 1} ${cy - 40}C${c + 70} ${top + 14} ${c + 42} ${top} ${c + 2} ${top}C${c - 58} ${top} ${c - r} ${cy - 54} ${c - r} ${cy + 3}C${c - r} ${cy + 60} ${c - 54} ${low} ${c - 2} ${low}C${c + 46} ${low} ${c + 84} ${cy + 60} ${c + r - 3} ${cy + 12}`, 'a'), line(`M${c + r + 2} 106C${c + r + 3} 180 ${c + r - 4} 262 ${c + r + 3} 340`, 'stem of a')); x = c + 118 + 30 }
{ const s = x + h, e = s + 164; out.push(line(`M${s + 1} 104C${s + 3} 190 ${s - 2} 260 ${s + 1} 340`, 'n'), line(`M${s + 2} ${cy + 30}C${s + 12} ${cy - 46} ${s + 50} ${top + 1} ${s + 92} ${top + 1}C${e - 22} ${top + 1} ${e} ${top + 44} ${e} ${cy - 14}C${e} ${cy + 30} ${e - 3} 290 ${e + 2} 334`, 'arch')); x = e + h + 22 }
{ const s = x + 50; out.push(line(`M${s + 4} 42C${s + 2} 120 ${s - 2} 200 ${s} 262C${s + 1} 312 ${s + 24} ${low + 3} ${s + 78} ${low - 9}`, 't'), line(`M${x + 2} ${top + 12}C${x + 46} ${top + 5} ${x + 92} ${top + 2} ${x + 134} ${top - 3}`, 'bar')); x += 136 + h }
const letters = out.join('')

// ---- the marker: strokes up to the right, next to each other, which don't all stop where they should
const pitch = 46, wide = 34, lean = (54 * Math.PI) / 180, u = [Math.cos(lean), -Math.sin(lean)], v = [Math.sin(lean), Math.cos(lean)]
const hole = trace(`M34 ${h + 4}H134C232 ${h + 2} ${308 - h} 82 ${308 - h} 173C${308 - h} 262 232 ${low - 1} 132 ${low - 1}H34z`, 2)[0].pts
const dice = chance('marker'), fill = [], cross = pitch / Math.sin(lean)
// The liquid's surface is a row of short waves, one to a stroke, so that every stroke ends in a round tip of its own when it's half full.
const crest = -1.2 * 308 + 0.15 * cross, from = crest * v[0] + 166 * v[1]
const side = hole.map((p) => p[0] * v[0] + p[1] * v[1]), first = Math.min(...side), last = Math.max(...side)
for (let k = from + Math.ceil((first - from) / pitch) * pitch, i = 0; k < last; k += pitch, i++) {
  const ends = hole.flatMap((p, j) => { const q = hole[(j + 1) % hole.length], a = side[j] - k, b = side[(j + 1) % hole.length] - k, f = a / (a - b); return a * b < 0 ? [(p[0] + (q[0] - p[0]) * f) * u[0] + (p[1] + (q[1] - p[1]) * f) * u[1]] : [] })
  if (ends.length < 2) continue
  const a = Math.min(...ends) + dice.from(4, 12), b = Math.max(...ends) - dice.from(4, 12), w = wander(`marker ${i}`), n = Math.max(4, Math.round((b - a) / 7))
  if (b - a < 16) continue
  const pts = sway(Array.from({ length: n + 1 }, (_, j) => { const t = a + ((b - a) * j) / n; return [u[0] * t + v[0] * k, u[1] * t + v[1] * k] }), (s) => w(s / 120) * 3)
  fill.push(outline(pts, (s) => wide * (1 + 0.06 * w(40 + s / 80))))
}
writeFileSync(new URL('../../src/look/logos/paper.ts', import.meta.url), `// Written by scripts/logos/paper.mjs: change it there. A pen for the line and a marker for the liquid, drawn in one go.
import type { LogoArt } from '../logo.ts'

export default {
  box: [308, 344], wide: ${Math.ceil(x)},
  inside: '${fill.join('')}',
  wave: { high: 14, long: ${Math.round(cross * 10) / 10} },
  front: '<path d="${D}" fill="currentColor"/>',
  letters: '<path d="${letters}" fill="currentColor"/>',
  // A page from a dotted notebook, in the theme's own colours.
  tile: '<linearGradient id="{id}-a" x1="0" y1="0" x2=".5" y2="1"><stop stop-color="{tile2}"/><stop offset="1" stop-color="{tile}"/></linearGradient><pattern id="{id}-p" width="48" height="48" patternUnits="userSpaceOnUse" x="8" y="8"><circle cx="24" cy="24" r="3.6" fill="#fff" fill-opacity=".2"/></pattern><path d="M0 0h512v512H0z" fill="url(#{id}-a)"/><path d="M0 0h512v512H0z" fill="url(#{id}-p)"/>',
} satisfies LogoArt
`)
console.log('paper.ts', JSON.stringify({ wide: Math.ceil(x), strokes: fill.length, cross: cross.toFixed(1), letters: letters.length, D: D.length, inside: fill.join('').length }))

// ---- the stroke that marks the tool you're in, which looks.css stretches to any size. Its ends are cut at a slant, and it runs dry at the far one.
const upper = wander('upper'), lower = wander('lower'), edge = (y, w) => Array.from({ length: 15 }, (_, i) => [8 + i * 13, y + w(i * 0.55) * 1.7])
const mark = smooth([[3, 6], ...edge(3.5, upper), [199, 6], [194, 34], ...edge(36.5, lower).reverse(), [1, 33]], true, 1) + 'M200 13l-34 1.700 34 .7zM200 25l-20 .8 20 1.100z'.replace(/0z/, 'z').replace('1.700', '1.7')
const sheet = new URL('../../src/look/looks.css', import.meta.url)
writeFileSync(sheet, readFileSync(sheet, 'utf8').replace(/--marker: url\("[^"]*"\)/, `--marker: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 200 40' preserveAspectRatio='none'%3E%3Cpath fill-rule='evenodd' d='${mark}'/%3E%3C/svg%3E")`))
