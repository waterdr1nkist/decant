// Draws everything in Parchment: the ink round each box, the scroll, the bookmark, and the map at the back of the page.
// node scripts/worlds/parchment.mjs writes src/look/worlds/parchment.json and parchment.art.css.
// The frames are cut in nine, so one drawing fits a box of any size. Their colours are {ink}, {page} and so on, and are filled in as the style is worn.
import { writeFileSync } from 'node:fs'
import { chance, pack, pen, ribbon, smooth, sway, thin, trace, wander } from './pen.mjs'

const P = 6 // how far in from the edge of the picture a frame's line lies
const n1 = (v) => Math.round(v * 10) / 10
const ink = (pts, wide, digits = 1) => smooth(thin(ribbon(pts, wide), 0.12), true, digits)
const taper = (long, head = 7, tail = 9) => (t) => Math.min(1, 0.35 + (t * long) / head, 0.25 + ((1 - t) * long) / tail)
/** One short stroke of the pen: two curves, pointed at both ends. This thin it looks like a drawn outline, at a fifth of the size. */
const dash = (x1, y1, x2, y2, w = 1, bow = 0) => { const dx = x2 - x1, dy = y2 - y1, l = Math.hypot(dx, dy) || 1, mx = dx / 2 - dy * bow, my = dy / 2 + dx * bow, u = (-dy / l) * w * 1.15, v = (dx / l) * w * 1.15; return `M${pack([x1, y1], 10)}q${pack([mx + u, my + v, dx, dy], 10)}q${pack([mx - u - dx, my - v - dy, -dx, -dy], 10)}z` }

/** How far the line strays at `s`, for a side `long` with its corners `S` long. It's back on course wherever the picture is cut, so the pieces always meet. */
function stray(seed, long, S, amp, loose) {
  const w = wander(seed), r = chance(seed), a = r.from(-loose, loose), b = r.from(-loose, loose)
  return (s) => s < S ? a * (1 - s / S) ** 2 : s > long - S ? b * (1 - (long - s) / S) ** 2 : amp * Math.sin((Math.PI * (s - S)) / (long - 2 * S)) ** 2 * w(s / 15) * 1.5
}
/** Four strokes that cross at the corners. */
function crossed(seed, W, H, S, { amp = 1.1, /** How much its short sides stray. They're cut short in a low box, which would bunch up every bend. */ upright = 0.2, width = 1.5, over = 3.5, loose = 1, side = 0 } = {}) {
  const r = chance(seed + 'o'), sides = [[P, P, W - P, P], [W - P, P, W - P, H - P - side], [W - P, H - P - side, P, H - P - side], [P, H - P - side, P, P]], fill = [], lines = []
  sides.forEach(([x1, y1, x2, y2], k) => {
    const long = Math.hypot(x2 - x1, y2 - y1), by = stray(`${seed}${k}`, long, S - P, k % 2 ? amp * upright : amp, loose), w2 = wander(`${seed}${k}w`), ux = (x2 - x1) / long, uy = (y2 - y1) / long
    const at = (s) => { const o = by(Math.max(0, Math.min(long, s))); return [x1 + ux * s - uy * o, y1 + uy * s + ux * o] }
    const pts = []; for (let s = -r.from(0.6, over); s <= long + r.from(0.8, over); s += 1.5) pts.push(at(s))
    const mid = (s) => (s < S || s > long - S ? 0 : Math.sin((Math.PI * (s - S)) / (long - 2 * S)) ** 2), shape = taper(long + over, 8, 12)
    lines.push(ink(pts, (t) => width * shape(t) * (1 + 0.45 * mid(t * long) * w2((t * long) / 11))))
    for (let s = 0; s < long; s += 3) fill.push(at(s))
  })
  return { /* The colour is under the line, where nobody sees how roughly it was put there. */ fill: smooth(thin(fill, 0.4), true, 1), line: lines.join('') }
}
/** One stroke all the way round, that goes a little past where it began. */
function looped(seed, W, H, S, R, { amp = 0.9, width = 1.5, side = 0 } = {}) {
  const x = P, y = P, w = W - 2 * P, h = H - 2 * P - side, ring = trace(`M${x + R} ${y}h${w - 2 * R}a${R} ${R} 0 0 1 ${R} ${R}v${h - 2 * R}a${R} ${R} 0 0 1 ${-R} ${R}h${2 * R - w}a${R} ${R} 0 0 1 ${-R} ${-R}v${2 * R - h}a${R} ${R} 0 0 1 ${R} ${-R}z`, 1.5)[0].pts
  const cut = (v, top) => Math.min(1, Math.abs(v - S) / 12, Math.abs(v - (top - S)) / 12)
  const w1 = wander(seed), w2 = wander(seed + 'w'), at = (i) => i * 1.5
  const moved = sway(ring, (along) => { const i = Math.min(ring.length - 1, Math.round(along / 1.5)), [px, py] = ring[i]; return amp * 1.4 * w1(along / 13) * cut(px, W) ** 2 * cut(py, H) ** 2 }, true)
  const lap = 9, line = [...moved, ...moved.slice(1, lap)].map(([a, b], i, all) => { const k = Math.max(0, i - moved.length + 1) / lap, j = Math.max(0, 1 - i / lap); return [a + k * 0.6 - j * 0.4, b - k * 1.3 + j * 0.9] })
  const shape = taper(line.length * 1.5, 9, 12)
  return { fill: smooth(thin(moved.slice(0, -1), 0.35), true, 1), line: ink(line, (t) => width * shape(t) * (1 + 0.4 * w2(at(t * line.length) / 12) * cut(ring[Math.round(t * (ring.length - 1))][0], W) * cut(ring[Math.round(t * (ring.length - 1))][1], H))) }
}
/** Shading under and beside a box: short strokes that repeat wherever the picture does. */
function shade(seed, W, H, S, { deep = 7, gap = 4.4, side = 0, w = 0.95 } = {}) {
  let d = ''
  const run = (long, put) => { const inner = long - 2 * S, count = Math.round(inner / gap), g = inner / count, r = chance(seed + long), vary = Array.from({ length: count }, () => [r.from(0.75, 1.1), r.from(-0.6, 0.6), r.from(-0.08, 0.08)]); for (let k = -Math.floor((S - P - 7) / g); k * g + S < long - P + 5; k++) { const [l, o, b] = vary[((k % count) + count) % count]; put(S + k * g + o, l, b) } }
  run(W, (x, l, b) => { d += dash(x + 1.5, H - P - side + 1.6, x + 1.5 - deep * 0.72 * l, H - P - side + 1.6 + deep * l, w, b) })
  run(H, (y, l, b) => { if (y < H - P - side + 2) d += dash(W - P + 1.6, y + 1.5, W - P + 1.6 + deep * l, y + 1.5 - deep * 0.72 * l, w, b) })
  return d
}
const p = (fill, d, more = '') => `<path fill='{${fill}}'${more} d='${d}'/>`
const art = {}
/** slice: how the picture is cut: top, right, bottom, left. */
const put = (name, W, H, slice, body) => (art[name] = { w: W, h: H, slice, body })

// ---- boxes. Each comes in a few hands, so that neighbours are never the same.
for (let i = 0; i < 3; i++) { const b = crossed(`card${i}`, 232, 152, 26, { amp: 1.2, width: 1.35, over: 4.5 }); put(`card${i}`, 232, 152, [26, 26, 26, 26], p('pale', b.line)) }
for (let i = 0; i < 2; i++) { const b = crossed(`plate${i}`, 262, 182, 30, { upright: 0.9, amp: 1.3, width: 1.7, over: 5 }), W = 262, H = 182; put(`plate${i}`, W + 6, H + 6, [30, 36, 36, 30], p('pale', shade(`plate${i}`, W, H, 30)) + p('ink', b.line)) }
{ const b = crossed('leaf', 440, 330, 34, { upright: 1, amp: 1.7, width: 1.9, over: 1, loose: 1.4 }); put('leaf', 440, 330, [34, 34, 34, 34], p('ink', b.line)) }
// A key: a box with a side to it. Pressed, the side is gone. Pointed at, it's the same box on darker paper, which Parchment.svelte makes.
for (let i = 0; i < 3; i++) {
  const o = { amp: 0.7, width: 1.5, over: 2.4, loose: 0.7 }, W = 142, H = 62, up = crossed(`btn${i}`, W, H, 17, { ...o, side: 3 }), low = crossed(`low${i}`, W, H, 17, { ...o, width: 1.1, amp: 0.5 })
  let hatch = ''; const r = chance(`h${i}`), g = (W - 34) / 24; for (let k = -2; k < 27; k++) { const v = chance(`h${i}${((k % 24) + 24) % 24}`); hatch += dash(17 + k * g + v.from(-0.5, 0.5), H - P - 2.6, 16 + k * g + v.from(-0.5, 0.5), H - P + 0.3, 0.8) }
  put(`btn${i}`, W, H, [17, 17, 20, 17], p('page', low.fill) + p('ink', low.line) + p('ink', hatch) + p('page', up.fill) + p('ink', up.line))
  if (i < 2) { const down = crossed(`btn${i}`, W, H, 17, o); put(`down${i}`, W, H, [17, 17, 20, 17], p('wash', down.fill) + p('ink', down.line)) }
}
// The main button, cut in wood and coloured by hand: light along the top, shading in the corner.
for (const [name, side] of [['pour', 3.5], ['pour-down', 0]]) {
  const W = 182, H = 68, top = looped('pour', W, H, 20, 7, { side, amp: 0.8, width: 1.5 }), low = looped('pour', W, H, 20, 7, { amp: 0.8, width: 1.3 })
  let light = '', dark = ''; const g = (W - 40) / 30
  for (let k = -3; k < 33; k++) { const v = chance(`p${((k % 30) + 30) % 30}`), x = 20 + k * g; if (v() < 0.72) light += dash(x, P + 4 + v.from(0, 1.5), x + g * v.from(0.6, 1.5), P + 3.6 + v.from(0, 1.2), 0.9); dark += dash(x + 2, H - P - side - 2.5, x + 2 + v.from(2, 4), H - P - side - v.from(6, 12), 1) }
  put(name, W, H, [20, 20, 23, 20], (side ? p('deep', low.fill) + p('deep', low.line) : '') + p('pour', top.fill) + p('deep', dark, " opacity='.5'") + p('glint', light, " opacity='.5'") + p('deep', top.line))
}
for (let i = 0; i < 2; i++) { const b = crossed(`in${i}`, 182, 58, 15, { amp: 0.7, width: 1.25, over: 2, loose: 0.6 }); put(`input${i}`, 182, 58, [15, 15, 15, 15], p('edge', b.line)); const o = crossed(`in${i}`, 182, 58, 15, { amp: 0.7, width: 2.3, over: 2.6, loose: 0.6 }); if (!i) put(`focus${i}`, 182, 58, [15, 15, 15, 15], p('focus', o.line)) }
{ const b = looped('pill', 120, 44, 19, 15, { amp: 0.5, width: 1.3 }); put('pill', 120, 44, [19, 19, 19, 19], p('ink', b.line)) }
{ const b = looped('cap', 48, 40, 14, 5, { amp: 0.35, width: 1.15 }); put('cap', 48, 40, [14, 14, 14, 14], p('soft', b.line)) }
// ---- a bookmark, with a stitch along both edges
{
  const W = 240, H = 46, w = [wander('r1'), wander('r2')], edge = (y, k) => Array.from({ length: 58 }, (_, i) => [2 + i * 4, y + w[k](i / 4) * 0.9]), top = edge(4, 0), low = edge(H - 4, 1)
  const end = [[W - 3, 3.4], [W - 17, H / 2 + 0.6], [W - 2.5, H - 3.6]], fill = `M${[...top, ...end, ...low.reverse()].map((q) => q.map(n1).join(' ')).join('L')}z`
  let stitch = ''; for (let x = 8; x < W - 24; x += 7.2) stitch += dash(x, 9 + w[0](x / 20) * 0.6, x + 4, 9 + w[0]((x + 4) / 20) * 0.6, 1) + dash(x, H - 9 + w[1](x / 20) * 0.6, x + 4, H - 9 + w[1]((x + 4) / 20) * 0.6, 1)
  let fold = ''; for (let i = 0; i < 9; i++) fold += dash(5 + i * 1.9, 6 + i * 0.6, 4 + i * 1.5, H - 7 - i * 1.4, 0.9)
  put('mark', W, H, [0, 30, 0, 26], p('pour', fill) + p('deep', fold, " opacity='.55'") + p('onpour', stitch, " opacity='.5'") + p('deep', pen(`M2 4H${W - 3}L${W - 17} ${H / 2}L${W - 3} ${H - 4}H2`, 'mark', { width: 1.5, wobble: 0.5, over: 0, digits: 1, even: 1, off: 0.2, reach: 9 })))
}
// ---- a scroll: a sheet, and a roll for each end of it
const points = (pts) => `M${pts.map((q) => q.map(n1).join(' ')).join('L')}`
/** A line drawn freely, for pictures. */
const draw = (d, seed, o = {}) => pen(d, seed, { width: 1.4, wobble: 0.45, over: 0.6, even: 1, off: 0.2, digits: 1, reach: 8, ...o })
/** A round thing that isn't quite. */
const blob = (x, y, r, seed, rough = 0.1, bumps = 5) => { const c = chance(seed), a = c() * 6, b = c() * 6; return smooth(Array.from({ length: 28 }, (_, i) => { const t = (i / 28) * 2 * Math.PI, k = r * (1 + rough * (0.6 * Math.sin(t * bumps + a) + 0.4 * Math.sin(t * (bumps - 2) + b))); return [x + Math.cos(t) * k, y + Math.sin(t) * k] }), true, 1) }
{
  const W = 320, H = 240, S = 44, sideAt = (x, k, seed) => { const w = wander(seed), pts = []; for (let y = 0; y <= H; y += 3) { const mid = y < S || y > H - S ? 0 : Math.sin((Math.PI * (y - S)) / (H - 2 * S)) ** 2; pts.push([x + k * mid * (w(y / 15) * 2.8 + (Math.abs(((y + seed.length * 31) % 74) - 37) < 3 ? 4.5 : 0)), y]) } return pts }
  const l = sideAt(14, 1, 'sl'), r = sideAt(W - 14, -1, 'sri'); let inner = ''; for (let y = 6; y < H - 4; y += 4.6) { const v = chance(`i${Math.round(y)}`); inner += dash(W - 17, y, W - 17 - v.from(3, 9), y + v.from(2, 4.5), 0.85) }
  put('sheet', W, H, [S, S, S, S], p('sheet', `${points(thin([...l, ...r.slice().reverse()], 0.3))}z`) + p('pale', inner) + p('ink', ink(l, () => 1.5) + ink(r, () => 1.5)))
  const R = 380, Y = 20, q = 16, E = 70, L = R - 2 * E, a = stray('topa', R, E, 1.1, 0.4), b = stray('topb', R, E, 1.3, 0.4), x1 = 25, x2 = R - 25, top = [], low = []
  for (let x = x1; x <= x2; x += 3) { top.push([x, Y - q + a(x)]); low.push([x, Y + q + b(x)]) }
  // The stick it's rolled on, turned at both ends.
  const knob = (k, x) => `M${x} ${Y - 5}H${x - 6 * k}C${x - 6 * k} ${Y - 9} ${x - 17 * k} ${Y - 9} ${x - 18 * k} ${Y}C${x - 17 * k} ${Y + 9} ${x - 6 * k} ${Y + 9} ${x - 6 * k} ${Y + 5}H${x}z`
  const round = (x, k) => `M${x} ${Y - q}C${x - 9 * k} ${Y - q} ${x - 9 * k} ${Y + q} ${x} ${Y + q}C${x + 7 * k} ${Y + q} ${x + 7 * k} ${Y - q} ${x} ${Y - q}z`, curl = (x, k) => `M${x + 1.5 * k} ${Y + q - 2}C${x - 6 * k} ${Y + q - 4} ${x - 6.5 * k} ${Y - q + 5} ${x + 0.5 * k} ${Y - q + 4}C${x + 5 * k} ${Y - q + 5} ${x + 4.5 * k} ${Y + 8} ${x + 0.5 * k} ${Y + 8}C${x - 3 * k} ${Y + 7} ${x - 2.5 * k} ${Y - 5} ${x + 0.5 * k} ${Y - 4}`
  let grain = '', under = ''; const g = L / 12, f = L / 44
  for (let k = -4; k < 17; k++) { const v = chance(`top${((k % 12) + 12) % 12}`), x = E + k * g; for (const [t, far] of [[0.34, 0.8], [0.52, 1], [0.68, 1.15], [0.84, 1.3]]) { const o = v.from(-3, 5), from = Math.max(x1 + 12, x + o), to = Math.min(x2 - 8, x + o + g * far * v.from(0.55, 0.95)); if (to - from > 4) grain += dash(from, Y + q * 2 * t - q, to, Y + q * 2 * t - q + v.from(-0.3, 0.3), 1) } }
  for (let k = -7; k < 52; k++) { const v = chance(`f${((k % 44) + 44) % 44}`), x = E + k * f; if (x > 38 && x < R - 38) under += dash(x, Y + q + 1.5, x + v.from(-0.8, 0.2), Y + q + v.from(5, 11), 0.9) }
  put('roll', R, 50, [0, E, 0, E], p('pale', under) + p('soft', knob(1, x1 - 4) + knob(-1, x2 + 4)) + p('ink', draw(knob(1, x1 - 4), 'kl', { width: 1.3, wobble: 0.2 }) + draw(knob(-1, x2 + 4), 'kr', { width: 1.3, wobble: 0.2 })) + p('shade', `${points(thin([...top, ...low.slice().reverse()], 0.3))}z${round(x1, 1)}${round(x2, -1)}`) + p('pale', grain) + p('ink', ink(top, () => 1.5) + ink(low, () => 1.6) + draw(round(x1, 1), 'rl', { width: 1.5, wobble: 0.3, over: 0 }) + draw(round(x2, -1), 'rr', { width: 1.5, wobble: 0.3, over: 0 }) + draw(curl(x1, 1) + curl(x2, -1), 'rc', { width: 1.1, wobble: 0.2, over: 0 })))
}
// ---- small things: a ring round what the keyboard is on, a scrap of paper to write a word on, ruled lines, and a ribbon lying loose
{ const a = looped('ring', 150, 62, 20, 10, { amp: 1, width: 1.9 }), b = looped('ring2', 150, 62, 20, 9, { amp: 1.6, width: 0.9 }); put('ring', 150, 62, [20, 20, 20, 20], p('focus', a.line) + p('focus', b.line, " opacity='.7'")) }
{ const b = crossed('chip', 120, 40, 12, { amp: 0.5, width: 1, over: 1.4, loose: 0.5 }); put('chip', 120, 40, [12, 12, 12, 12], p('wash', b.fill) + p('pale', b.line)); put('tag', 120, 40, [12, 12, 12, 12], p('sheet', b.fill) + p('ink', b.line)) }
{ const W = 300, pts = [], w = wander('rule'); for (let x = 0; x <= W; x += 3) pts.push([x, 5 + w(x / 21) * 1.15 * Math.sin((Math.PI * x) / W) ** 2]); const d = ink(pts, (t) => 1.05 * (1 + 0.4 * w(t * 20 + 50) * Math.sin(Math.PI * t) ** 2)); put('under', W, 30, [0, 0, 10, 0], `<g transform='translate(0 20)'>${p('pale', d)}</g>`) }
{ const W = 240, H = 46, both = `M4 4H${W - 4}L${W - 15} ${H / 2}L${W - 4} ${H - 4}H4L15 ${H / 2}z`; let stitch = ''; for (let x = 15; x < W - 18; x += 7.2) stitch += dash(x, 9, x + 4, 9.2, 1) + dash(x, H - 9, x + 4, H - 9.2, 1); put('slip', W, H, [0, 30, 0, 30], p('pour', both) + p('onpour', stitch, " opacity='.5'") + p('deep', draw(both, 'slip', { width: 1.5, wobble: 0.5 }))) }
// How far along something is: two ruled lines, and a stroke of red between them.
{ const b = looped('trough', 220, 24, 11, 5, { amp: 0.5, width: 1.05 }); put('trough', 220, 24, [11, 11, 11, 11], p('wash', b.fill) + p('soft', b.line)) }
{ const W = 160, H = 24, y1 = P + 1.8, y2 = H - P - 1.8, g = (W - 24) / 34; let d = ''; for (let k = -2; k < 37; k++) { const v = chance(`run${((k % 34) + 34) % 34}`), x = 12 + k * g; if (x > 5 && x < W - 7) d += dash(x - 1.5, y2 - 0.4, x + 1.5 + v.from(0, 1.2), y1 + v.from(0.2, 1.8), 0.9) } put('run', W, H, [0, 12, 0, 12], p('pour', `M3.500 ${H / 2}L5 ${y1}H${W - 4}L${W - 2.5} ${H / 2 - 1.5}L${W - 5} ${y2}H5z`) + p('deep', d, " opacity='.65'")) }
// The red line that a slider's blot pulls along behind it.
{ const pts = [], w = wander('pull'); for (let x = 0; x <= 228; x += 3) pts.push([x, 12 + w(x / 17) * 1.1 * Math.sin((Math.PI * x) / 228) ** 2]); put('pull', 240, 24, [0, 12, 0, 1], p('pour', ink(pts, (t) => 3 * (1 + 0.28 * w(t * 22) * Math.sin(Math.PI * t) ** 2)))) }
// A scrollbar is one stroke of a wide pen.
{ const r = (x, seed) => { const w = wander(seed); return Array.from({ length: 21 }, (_, i) => [x + w(i / 2.4) * 0.5 * Math.sin((Math.PI * i) / 20), 5 + i * 3]) }, a = r(3.9, 'sa').slice(1), b = r(8.1, 'sb').slice(1).reverse(), flip = (q) => q.map(([x, y]) => [y, x]), all = [[6, 1.5], ...a, [5.6, 68.8], ...b]; put('thumb', 12, 70, [16, 0, 16, 0], p('soft', smooth(all, true, 1))); put('thumb-across', 70, 12, [0, 16, 0, 16], p('soft', smooth(flip(all), true, 1))) }
// The seal: red wax, with the bottle pressed into it.
{
  const edge = smooth(Array.from({ length: 44 }, (_, i) => { const t = (i / 44) * 2 * Math.PI, k = 42 + 2.6 * Math.sin(t * 7 + 1) + 1.9 * Math.sin(t * 4 + 2.4) + 1.2 * Math.sin(t * 11); return [50 + Math.cos(t) * k, 50 + Math.sin(t) * k] }), true, 1), ring = blob(50, 50, 31, 'ring', 0.015)
  const flask = 'M44 30.500H56M45.500 31C46 36 46 39 45.500 42C38 46 34.500 51 35 58C35.500 66 41 70.500 50 70.500S64.500 66 65 58C65.500 51 62 46 54.500 42C54 39 54 36 54.500 31', wine = 'M37.500 56.500C41 54.500 45 58.500 50 56.500S59 54.500 62.500 56.500C62.500 64 58 68 50 68S37.500 64 37.500 56.500z'
  let rays = '', lit = ''; for (let i = 0; i < 46; i++) { const t = (i / 46) * 2 * Math.PI, c = Math.cos(t), s = Math.sin(t), v = chance(`ray${i}`), far = v.from(37, 40.5); if (c + s > -0.35) rays += dash(50 + c * 34, 50 + s * 34, 50 + c * far, 50 + s * far, 1.3); else lit += dash(50 + c * 35.500, 50 + s * 35.500, 50 + c * far, 50 + s * far, 1.4) }
  put('seal', 100, 100, null, p('pour', edge) + p('deep', rays, " opacity='.75'") + p('glint', lit, " opacity='.75'") + p('deep', draw(edge, 'sedge', { width: 2.4, wobble: 0.3 })) + p('deep', ring, " opacity='.28'") + p('deep', draw(ring, 'sring', { width: 1.9, wobble: 0.3 })) + p('glint', wine, " opacity='.5'") + p('onpour', draw(flask, 'sflask', { width: 2.6, wobble: 0.25 }), " opacity='.88'"))
}
// ---- what each tool does, as the picture on its scroll. Each stands in for a drawing of the base's, at the size it has there.
const box = (d, colour, seed, o) => p(colour, d) + p('ink', draw(d, seed, o)), bow = (x, y, w, tall, seed, k = 1) => { const r = chance(seed), j = () => r.from(-k, k); return `M${n1(x + j())} ${n1(y + j())}L${n1(x + w + j())} ${n1(y + j())}L${n1(x + w + j())} ${n1(y + tall + j())}L${n1(x + j())} ${n1(y + tall + j())}z` }
{ // a strip of film
  const strip = bow(2, 9, 246, 66, 'film', 1.2), at = (n) => 7 + n * 48.3, cells = [0, 1, 2, 3, 4].map((n) => bow(at(n), 22, 43, 40, `cell${n}`, 0.8)); let holes = '', dark = ''
  for (let i = 0; i < 16; i++) for (const y of [13, 66.5]) holes += bow(7.5 + i * 15.2, y, 7.5, 5, `hole${i}${y}`, 0.4)
  for (const n of [0, 4]) for (let i = 1; i < 9; i++) { const a = 2 + i * 9; dark += dash(Math.max(at(n) + 2, at(n) + a - 38), Math.min(60, 22 + a), Math.min(at(n) + 41, at(n) + a), Math.max(24, 22 + a - 41), 0.95) }
  const hill = [1, 2, 3].map((n) => draw(`M${n1(at(n) + 2)} 53C${n1(at(n) + 9)} 44 ${n1(at(n) + 13)} 44 ${n1(at(n) + 19)} 51C${n1(at(n) + 25)} 38 ${n1(at(n) + 33)} 37 ${n1(at(n) + 41)} 50M${n1(at(n) + 28)} 32a4.5 4.5 0 1 0 9 0a4.5 4.5 0 1 0-9 0`, `hill${n}`, { width: 1.3 })).join('')
  put('film', 250, 84, null, box(strip, 'shade', 'filmline', { width: 1.6 }) + p('ink', holes) + p('sheet', cells[0] + cells[4]) + p('pour', cells[1] + cells[2] + cells[3]) + p('pale', dark) + p('onpour', hill, " opacity='.85'") + p('ink', cells.map((d, n) => draw(d, `cl${n}`, { width: 1.25 })).join('')))
}
{ // a sound, one stroke of the pen after another
  const at = [18, 34, 26, 52, 70, 44, 62, 88, 74, 50, 80, 58, 36, 64, 42, 24, 38, 20], bar = (hi, n) => { const x = 8 + n * 13.7, v = chance(`bar${n}`); return ink(trace(`M${x + v.from(-0.8, 0.8)} ${46 - hi / 2}C${x + v.from(-1.4, 1.4)} ${46 - hi / 5} ${x + v.from(-1.4, 1.4)} ${46 + hi / 5} ${x + v.from(-0.8, 0.8)} ${46 + hi / 2}`, 1)[0].pts, (t) => 5.6 * (0.32 + 0.68 * Math.sin(Math.PI * Math.min(1, t * 0.86 + 0.1)) ** 0.7)) }, kept = (n) => n > 2 && n < 15
  put('wave', 250, 92, null, p('soft', at.map((v, n) => (kept(n) ? '' : bar(v, n))).join('')) + p('pour', at.map((v, n) => (kept(n) ? bar(v, n) : '')).join('')))
}
{ // a picture in a frame, being cropped
  const view = bow(13, 13, 124, 82, 'view', 0.6), sun = 'M104 25a11 11 0 1 0 .1 0z', far = 'M13 76C26 62 32 50 42 47C52 54 58 66 68 70C76 62 82 56 87 56C102 66 120 82 137 90'; let rays = '', dark = ''
  for (let i = 0; i < 9; i++) { const a = (i / 9) * 6.283; rays += dash(104 + Math.cos(a) * 15, 36 + Math.sin(a) * 15, 104 + Math.cos(a) * 20, 36 + Math.sin(a) * 20, 1.1) } for (let i = 0; i < 10; i++) dark += dash(45 + i * 2.3, 52 + i * 2.6, 37 + i * 1.5, 70 + i * 2.5, 1); for (let i = 0; i < 14; i++) dark += dash(90 + i * 3.2, 60 + i * 2.2, 82 + i * 3.3, 74 + i * 1.5, 1)
  put('snap', 150, 122, null, box(bow(3, 3, 144, 116, 'snap', 1), 'sheet', 'snapf', { width: 1.6 }) + p('wash', view) + p('shade', `${far}L137 95H13z`) + p('pale', dark) + p('ink', draw(far, 'snaph', { width: 1.5 }) + rays) + p('pour', sun) + p('ink', draw(sun, 'snaps', { width: 1.2 }) + draw(view, 'snapv', { width: 1.1 })) + p('pour', draw('M33 42V26H50M33 68V84H50M118 68V84H101', 'crop', { width: 3.6, wobble: 0.3, over: 0 })))
}
{ // a page somebody has written on, with one line struck out in red
  const words = (y, x2, seed) => { const r = chance(seed); let d = '', x = 15; while (x < x2) { const w = r.from(7, 17); d += `M${n1(x)} ${n1(y)}` + Array.from({ length: Math.round(w / 3.4) }, () => `q.9-${n1(r.from(1.4, 3.6))} 1.7 0t1.7 0`).join(''); x += w + 4.5 } return d }
  put('page', 96, 122, null, box('M5 3H66L90 27V119H5z', 'sheet', 'pagef', { width: 1.6 }) + box('M66 3V26H90z', 'shade', 'pagec', { width: 1.3 }) + `<path fill='none' stroke='{ink}' stroke-width='1.1' stroke-linecap='round' opacity='.72' d='${words(38, 56, 'pw1') + words(51, 76, 'pw2') + words(89, 76, 'pw3') + words(102, 54, 'pw4')}'/>` + p('pour', draw('M14 70C32 67 54 72 78 69', 'struck', { width: 9, wobble: 0.5, vary: 0.5 })))
}
{ // a tap, a funnel, a sieve, and a shelf
  let a = '', b = '', c = ''; for (let i = 0; i < 9; i++) { a += dash(17 + i * 3.6, 36, 15 + i * 3.6, 31 - (i % 3), 0.95); b += dash(55 - i * 1.9, 15.5 + i * 2.2, 49 - i * 1.5, 15 + i * 2.3, 0.95); c += dash(53 - i * 2.1, 20 + i * 1.9, 47.5 - i * 2, 22 + i * 1.9, 0.9) }
  put('tap', 90, 58, null, box('M1 21H44C60 21 67 31 67 46V50H51V47C51 40 47 37 41 37H1z', 'shade', 'tapb', { width: 1.6 }) + box('M26 11H39V21H26z', 'shade', 'tapn') + box('M14 9C12 5 15 2 19 3C27 5 37 5 45 3C50 2 52 5 50 9C49 12 46 12 43 11H21C18 12 15 12 14 9z', 'shade', 'tapt', { width: 1.5 }) + box('M48 49H70V55H48z', 'shade', 'tapl') + p('ink', draw('M8 21V37M12 21V37', 'tapr', { width: 1.1 }) + a))
  const cup = 'M4 9C20 6 44 6 60 9L39 34L38 55L27 58L26 34z', wine = 'M13.500 18C26 20 39 15 51 17.500L37 33.500L36.500 52L28.500 54L27.500 33.500z', sieve = 'M5 13H57C58 26 48 38 31 38S4 26 5 13z'
  put('funnel', 64, 60, null, p('sheet', cup) + p('pour', wine) + p('ink', draw(cup, 'fun', { width: 1.6 }) + draw('M4 9C20 12.500 44 12.500 60 9', 'funr', { width: 1.1 }) + b))
  put('sieve', 74, 66, null, box(sieve, 'sheet', 'siv', { width: 1.6 }) + p('ink', draw('M3.500 12.500C20 10 42 10.500 58.500 12.500', 'sivr', { width: 2 }) + draw('M57 14C63 12 67 9 72 6.500', 'sivh', { width: 2.8 }) + c + [[18, 21], [28, 19.5], [38, 21], [23, 29], [33, 30], [43, 27]].map(([x, y], i) => blob(x, y, 1.8, `sv${i}`, 0.12)).join('')) + p('pour', [[25, 46, 8], [37, 44, 11], [31, 55, 8]].map(([x, y, l]) => `M${x} ${y}c3.600 ${n1(l * 0.6)} 2.600 ${l} 0 ${l}s-3.600-${n1(l * 0.4)} 0-${l}z`).join('')))
  put('plank', 260, 16, null, box([30, 216].map((x) => `M${x} 9C${x} 13 ${x + 2} 14 ${x + 8} 13.500C${x + 13} 13 ${x + 14} 11 ${x + 14} 9z`).join(''), 'shade', 'feet', { width: 1.2 }) + box('M2 2.500C60 1 190 3.500 258 2L257 8.500C190 9.500 70 7.500 3 9z', 'shade', 'plank', { width: 1.5 }) + p('pale', dash(14, 5, 60, 4.6, 1) + dash(76, 6.2, 120, 6, 1) + dash(134, 4.6, 190, 5.2, 1) + dash(204, 6.3, 246, 5.8, 1)))
}
// ---- what you slide, switch and mark with
{ const b = pen('M12 2.500C17.500 2.300 21.600 6.600 21.500 12S17.300 21.600 12 21.500 2.400 17.300 2.500 12 6.700 2.600 12 2.500z', 'knob', { width: 1.7, wobble: 0.5, digits: 2 }), f = 'M12 3C17 3 21 7 21 12s-4 9-9 9-9-4-9-9 4-9 9-9z'; put('knob', 24, 24, null, p('page', f) + p('ink', b) + p('ink', dash(8, 17.500, 16.500, 15, 0.8) + dash(9.500, 19.200, 17.500, 16.800, 0.8))); const spot = blob(12, 12, 9.4, 'blot7', 0.13, 5); put('knob-on', 24, 24, null, p('pour', spot) + p('deep', draw(spot, 'blot', { width: 1.6, wobble: 0.25 })) + p('deep', dash(8, 17.500, 16.500, 15, 1) + dash(9.500, 19.200, 17.500, 16.800, 1)) + p('glint', dash(7, 9.500, 11, 6, 1.1), " opacity='.7'")) }
{ const pts = []; const w = wander('rule'); for (let x = 0; x <= 240; x += 3) pts.push([x, 4 + w(x / 16) * 1.1 * Math.sin((Math.PI * x) / 240) ** 2 * 1.3]); put('rule', 240, 8, null, p('pale', ink(pts, (t) => 1.15 * (1 + 0.35 * w(t * 20) * Math.sin(Math.PI * t) ** 2)))) }

// ---------------------------------------------------------------- the map
const line = (d, seed, o = {}) => pen(d, seed, { width: 1.35, wobble: 0.55, over: 0.9, even: 1.2, off: 0.24, digits: 1, reach: 9, ...o })
const turn = (x, y, a) => { const c = Math.cos(a), s = Math.sin(a); return [n1(x * c - y * s), n1(x * s + y * c)] }
const map = {}
{ // a compass rose
  let ring = '', star = '', dark = '', back = ''
  for (const r of [79, 73.500, 47]) ring += line(`M${r} 0A${r} ${r} 0 1 1 ${-r} 0A${r} ${r} 0 1 1 ${r} 0z`, `c${r}`, { width: r === 79 ? 1.6 : 0.95, wobble: 0.5 })
  for (let i = 0; i < 72; i++) { const a = (i * Math.PI) / 36, [x1, y1] = turn(0, -73.500, a), [x2, y2] = turn(0, i % 9 ? -77.500 : -79, a); if (i % 9) ring += dash(x1, y1, x2, y2, i % 3 ? 0.7 : 1.3); else { const [x, y] = turn(0, -84.500, a); ring += `M${n1(x - 1.6)} ${y}a1.6 1.6 0 1 0 3.2 0a1.600 1.600 0 1 0-3.200 0z` } }
  const point = (a, long, base, seed) => {
    const tip = turn(0, -long, a), l = turn(-base, -base, a), r = turn(base, -base, a)
    back += `M0 0L${l.join(' ')}L${tip.join(' ')}L${r.join(' ')}z`
    star += line(`M0 0L${l.join(' ')}L${tip.join(' ')}L${r.join(' ')}z`, seed, { over: 0.3, wobble: 0.3 }) + line(`M0 0L${tip.join(' ')}`, seed + 'm', { width: 1, wobble: 0.3 })
    for (let t = 0.1; t < 0.97; t += 0.052) { // one half of every point is in shadow
      const along = -long * t, wide = along > -base ? -along : base * (1 - (-along - base) / (long - base)); if (wide < 0.5) continue
      dark += dash(...turn(0.4, along, a), ...turn(wide * 0.94, along + wide * 0.18, a), 1.15)
    }
  }
  for (let i = 0; i < 4; i++) point(Math.PI / 4 + (i * Math.PI) / 2, 58, 9, `d${i}`)
  const small = { back, star, dark }; back = star = dark = ''
  for (let i = 0; i < 4; i++) point((i * Math.PI) / 2, i ? 92 : 97, 12, `m${i}`)
  const lily = 'M0-101C-3-106-4-111 0-118C4-111 3-106 0-101zM-1-103C-6-103-9-107-8-113C-4-113-2-109-1-103zM1-103C6-103 9-107 8-113C4-113 2-109 1-103zM-5-101H5'
  map.rose = { ring, small, big: { back, star, dark }, lily: line(lily, 'lily', { width: 1.2, wobble: 0.25, over: 0.3 }) }
}
{ // a sea serpent
  const head = 'M22 0C26-22 24-38 14-46C8-50-4-48-12-43.500L-14-48C-7-54 2-56 7-57C-4-57.500-15-60-21-66C-19-74-9-77-2-77C4-87 16-89 25-82C43-72 51-40 48 0', hump1 = 'M62 0C62-56 127-56 127 0', in1 = 'M84 0C84-25 105-25 105 0', hump2 = 'M141 0C141-43 192-43 192 0', in2 = 'M158 0C158-19 175-19 175 0', tail = 'M205 0C206-26 216-42 233-48C226-56 227-65 236-72C238-61 245-55 256-53C248-46 241-42 235-40C223-34 219-18 219 0'
  let back = '', fine = ''
  const spikes = (d, from, to, count, high, seed) => { const pts = trace(d, 1)[0].pts; for (let i = 0; i < count; i++) { const at = Math.floor((from + ((to - from) * i) / (count - 1)) * (pts.length - 1)), q = pts[at], e = pts[Math.min(pts.length - 1, at + 5)], dx = e[0] - q[0], dy = e[1] - q[1], l = Math.hypot(dx, dy) || 1, k = high * (0.75 + 0.35 * Math.sin((Math.PI * i) / (count - 1))); back += line(`M${n1(q[0])} ${n1(q[1])}L${n1(q[0] + dx * 0.2 + (dy / l) * k)} ${n1(q[1] + dy * 0.2 - (dx / l) * k)}L${n1(e[0] + dx * 0.35)} ${n1(e[1] + dy * 0.35)}`, `${seed}${i}`, { over: 0.2, wobble: 0.2, width: 1.15 }) } }
  spikes('M25-82C43-72 51-40 48 0', 0.02, 0.8, 7, 8, 'sp'); spikes(hump1, 0.16, 0.8, 7, 8, 'sq'); spikes(hump2, 0.18, 0.78, 5, 6.5, 'sr')
  for (const [cx, rx, ry, a, b, count] of [[94.500, 24, 32, 0.12, 0.88, 11], [94.500, 18, 24, 0.14, 0.86, 9], [166.500, 18.500, 24, 0.14, 0.86, 8]]) for (let i = 0; i < count; i++) { const t = Math.PI * (a + ((b - a) * i) / (count - 1)), x = cx - Math.cos(t) * rx, y = -Math.sin(t) * ry, o = t - Math.PI / 2, [ax, ay] = turn(-3, 1.2, o), [bx, by] = turn(3, 1.2, o), [mx, my] = turn(0, -4, o); fine += line(`M${n1(x + ax)} ${n1(y + ay)}Q${n1(x + mx)} ${n1(y + my)} ${n1(x + bx)} ${n1(y + by)}`, `sc${cx}${rx}${i}`, { width: 0.85, wobble: 0.12, over: 0.1 }) }
  for (let i = 0; i < 9; i++) { const y = -5 - i * 4.700, x = 23 + Math.sin(i / 3) * 1.6 - Math.max(0, i - 5) * 2; fine += dash(x, y, x + 8 - i * 0.2, y - 2.5, 0.95, 0.15) }
  for (let i = 0; i < 4; i++) fine += dash(208 + i * 2.6, -14 - i * 7.500, 216 + i * 2.6, -12 - i * 7.500, 0.85, -0.2)
  const water = [[-6, 3, 62], [54, 4, 80], [132, 3, 70], [196, 4, 42], [16, 11, 54], [96, 12, 66], [176, 11, 46], [-26, 9, 26]].map(([x, y, l], i) => line(`M${x} ${y}` + Array.from({ length: Math.round(l / 12) }, (_, k) => `q3-${k % 2 ? 3 : 4} 6 0t6 0`).join(''), `w${i}`, { width: 1, wobble: 0.3 })).join('')
  map.worm = { skin: `${head}z${hump1}z${hump2}z${tail}z`, holes: `${in1}z${in2}z`, lines: [head, hump1, in1, hump2, in2, tail].map((d, i) => line(d, `b${i}`, { width: 1.6, wobble: 0.4 })).join('') + back, fine: fine + `M6.600-71a2 2 0 1 0 4 0a2 2 0 1 0-4 0z` + dash(-15, -67.500, -13, -69, 1.5) + line('M-8-51C-16-51-22-50-28-53M-21-51L-27-47', 'tongue', { width: 1, wobble: 0.2 }) + line('M24-81C32-88 42-88 50-84C44-81 41-77 40-71C36-74 31-76 26-76', 'ear', { width: 1.2, wobble: 0.3 }), water }
}
{ // mountains, and a wood at their feet
  let lines = '', fine = '', skin = ''
  const peak = (x, h, w, seed) => {
    const r = chance(seed), tip = [x, -h], l = [x - w, 0], e = [x + w * 0.96, 0], j = (v) => r.from(-v, v)
    const left = `M${n1(l[0])} 0L${n1(x - w * 0.62 + j(3))} ${n1(-h * 0.36 + j(3))}L${n1(x - w * 0.3 + j(3))} ${n1(-h * 0.63 + j(4))}L${x} ${-h}`, right = `L${n1(x + w * 0.3 + j(3))} ${n1(-h * 0.66 + j(4))}L${n1(x + w * 0.6 + j(3))} ${n1(-h * 0.34 + j(3))}L${n1(e[0])} 0`
    const ridge = [[x, -h], [x + w * 0.06 + j(2), -h * 0.72], [x - w * 0.05 + j(2), -h * 0.5], [x + w * 0.1 + j(3), -h * 0.28], [x + w * 0.02 + j(2), -h * 0.1]]
    skin += `${left}${right}z`; lines += line(left + right, seed, { width: 1.5, wobble: 0.8 }) + line('M' + ridge.map((q) => q.map(n1).join(' ')).join('L'), seed + 'r', { width: 1.1, wobble: 0.5 })
    for (let t = 0.07; t < 0.93; t += 5.400 / h) { // shaded on the side away from the sun
      const y = -h * (1 - t), k = ridge.findIndex((q) => q[1] >= y), a = ridge[Math.max(0, k - 1)], b = ridge[Math.max(1, k)] ?? ridge.at(-1), x1 = a[0] + (b[0] - a[0]) * Math.min(1, Math.max(0, (y - a[1]) / (b[1] - a[1] || 1))), x2 = x + w * 0.9 * t
      if (x2 - x1 > 4) fine += dash(x1 + 1.5, y, x1 + (x2 - x1) * r.from(0.55, 0.86), y + Math.min(16, (x2 - x1) * 0.38), 1)
    }
  }
  peak(66, 62, 40, 'p1'); peak(206, 74, 46, 'p2'); peak(132, 104, 58, 'p3'); peak(268, 46, 32, 'p4')
  const tree = (x, y, k, seed) => { const d = `M${x - 1.5 * k} ${y}V${y - 6 * k}M${x + 1.5 * k} ${y}V${y - 6 * k}`, crown = `M${x - 7 * k} ${y - 6 * k}C${x - 13 * k} ${y - 9 * k} ${x - 10 * k} ${y - 16 * k} ${x - 6 * k} ${y - 16 * k}C${x - 5 * k} ${y - 23 * k} ${x + 5 * k} ${y - 23 * k} ${x + 6 * k} ${y - 16 * k}C${x + 11 * k} ${y - 15 * k} ${x + 12 * k} ${y - 8 * k} ${x + 7 * k} ${y - 6 * k}C${x + 2 * k} ${y - 4 * k} ${x - 3 * k} ${y - 4 * k} ${x - 7 * k} ${y - 6 * k}z`; skin += crown; lines += line(d, seed, { width: 1 }) + line(crown, seed + 'c', { width: 1.25, wobble: 0.5 }); for (let i = 0; i < 4; i++) fine += dash(x + (1 + i * 2) * k, y - (8 + i * 0.5) * k, x + (4 + i * 1.5) * k, y - (12 + i) * k, 0.9) }
  for (const [x, y, k] of [[22, 16, 1], [42, 22, 1.15], [64, 17, 0.95], [86, 25, 1.1], [300, 12, 1], [320, 20, 1.15], [342, 14, 0.9]]) tree(x, y, k, `t${x}`)
  map.land = { skin, lines, fine }
}
{ // a ship
  const hull = 'M-46-20L-41-4C-37 8-27 12-10 12H18C31 12 39 4 45-16L31-12L29-5H-25L-29-20z', sails = ['M-30-62C-20-58-8-58 0-63C4-52 4-42-1-32C-9-28-21-28-31-32C-26-42-26-52-30-62z', 'M6-76C17-72 29-72 38-77C43-63 43-49 37-36C28-31 15-31 5-36C10-49 11-63 6-76z', 'M-54-50C-48-47-42-47-36-50C-33-43-33-36-37-29C-42-26-48-26-54-29C-51-36-51-43-54-50z']
  let fine = ''; for (let i = 0; i < 6; i++) fine += dash(-34 + i * 12.500, 4.500, -25 + i * 12.500, 4.200, 0.9); for (let i = 0; i < 5; i++) fine += dash(33 - i * 0.4, -68 + i * 7, 38 - i * 0.2, -66 + i * 7, 0.9) + dash(-4, -56 + i * 5, 0.500, -55 + i * 5, 0.85)
  for (const x of [-16, 0, 16]) fine += `M${x - 2}-1.500h4v3.500h-4z`
  map.ship = { skin: hull + sails.join(''), lines: line(hull, 'hull', { width: 1.5 }) + sails.map((d, i) => line(d, `sail${i}`, { width: 1.35 })).join('') + line('M-15-28V-5M-15-63V-76M22-31V-6M22-76V-92M-45-26V-18M-45-50V-58M43-14L66-34M22-92L38-88L22-84M-15-76L-2-73L-15-70', 'mast', { width: 1.2 }), fine, water: [[-60, 15, 48], [-4, 16, 60], [-34, 22, 52], [30, 23, 34]].map(([x, y, l], i) => line(`M${x} ${y}` + Array.from({ length: Math.round(l / 12) }, () => 'q3-4 6 0t6 0').join(''), `sw${i}`, { width: 1, wobble: 0.3 })).join('') }
}
{ // a bottle somebody has put a letter in
  const at = (d) => trace(d, 1).map((s) => `${points(s.pts.map(([x, y]) => turn((x - 20) * 1.25, (y - 24) * 1.25, 1.12)))}${s.closed ? 'z' : ''}`).join('')
  const glass = at('M14 5.500C17 4.800 23 4.800 26 5.500L25.500 8C24.700 10 24.800 12 25.200 14C31 16 35 19 35 25V42C35 45 33 46 30 46H10C7 46 5 45 5 42V25C5 19 9 16 14.800 14C15.200 12 15.300 10 14.500 8z'), cork = at('M16 5.200L15.500-1.500C18-2.200 22-2.200 24.500-1.500L24 5.200z'), note = at('M13 21C17 19.500 23 19.500 27 21V41C23 39.500 17 39.500 13 41z'), ties = at('M13 30C17 28.500 23 28.500 27 30M17.500 24.500H23M17.500 35.500H23')
  map.bottle = { skin: glass + cork, lines: line(glass, 'bot', { width: 1.5, wobble: 0.35 }) + line(cork, 'botc', { width: 1.2, wobble: 0.3 }) + line(note, 'botn', { width: 1.1, wobble: 0.3 }) + line(ties, 'bott', { width: 1, wobble: 0.2 }), water: [[-46, 15, 50], [2, 17, 50], [-28, 23, 62], [-12, 30, 30]].map(([x, y, l], i) => line(`M${x} ${y}` + Array.from({ length: Math.round(l / 12) }, () => 'q3-4 6 0t6 0').join(''), `bw${i}`, { width: 1, wobble: 0.3 })).join('') }
}
{ // the way the ship goes: how high the line is at 41 places between its two ends, and the cross where it stops
  const at = (x) => 0.5 + 0.34 * Math.sin(2 * Math.PI * (x * 1.2 + 0.62)) + 0.13 * Math.sin(2 * Math.PI * (x * 2.7 + 0.1)), y = Array.from({ length: 41 }, (_, i) => Math.round(at(i / 40) * 1000) / 1000)
  map.way = { y, d: smooth(y.map((v, i) => [i * 25, v * 100]), false, 1), cross: line('M-11-9L11 9M10-10L-10 11', 'cross', { width: 3, wobble: 0.6 }) }
}
writeFileSync('src/look/worlds/parchment.json', JSON.stringify({ art, map }))

// ---------------------------------------------------------------- masks, which take whatever colour is behind them
const url = (box, body, more = '') => `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns='http://www.w3.org/2000/svg' viewBox='${box}'${more}>${body}</svg>`).replace(/%20/g, ' ').replace(/%3D/g, '=').replace(/%3A/g, ':').replace(/%2F/g, '/').replace(/%27/g, "'").replace(/%2C/g, ',')}")`
const flow = (d, seed, o) => pen(d, seed, { width: 2, wobble: 0.4, over: 0.5, digits: 1, even: 1, ...o })
const masks = {
  // A flourish for under a title, a line for under a word, and the small one on each side of a heading.
  swash: url('0 0 260 22', `<path d='${ink(trace('M4 13C40 4 92 5 140 10S214 17 236 9C248 4 250 14 240 15C228 16 226 4 244 2', 1)[0].pts, (t) => 0.7 + 2.3 * Math.sin(Math.PI * Math.min(1, t * 1.25)) ** 1.4)}'/>`),
  scrawl: url('0 0 120 8', `<path d='${flow('M2 5C24 2 46 6 66 4S104 3 118 4.500', 'scrawl', { width: 1.7 })}'/>`, " preserveAspectRatio='none'"),
  curl: url('0 0 46 12', `<path d='${ink(trace('M2 7C12 2 20 11 29 7S38 1 34 2.500S33 9 44 6.500', 0.8)[0].pts, (t) => 0.5 + 1.5 * Math.sin(Math.PI * t) ** 1.2)}'/>`),
  // The pen going back and forth, to darken something. It repeats sideways.
  scribble: url('0 0 64 40', `<path fill='none' stroke='#000' stroke-width='1.5' stroke-linejoin='round' d='${(() => { let d = 'M-4 41'; for (let i = 0; i < 9; i++) { const v = chance(`z${i % 8}`); d += `L${n1(i * 8 + 6 + v.from(-0.8, 0.8))} ${n1(v.from(-2, 1.5))}L${n1(i * 8 + 4 + v.from(-0.8, 0.8))} ${n1(39 + v.from(0, 2.5))}` } return d })()}'/>`),
  // A tick, from a pen cut wide: thin going down, and thick coming up.
  tick: url('0 0 24 24', `<path d='${ink(trace('M2.500 13.500C5 14.500 7.500 17.500 9 21C11.500 13 16 6.500 22.500 2', 0.6)[0].pts, (t) => (t < 0.28 ? 1 + t * 8 : 3.4 - (t - 0.28) * 3.4))}'/>`),
  chevron: url('0 0 14 9', `<path d='${flow('M1.500 2C4 4.500 5.600 6 7.200 7.200C8.800 5.800 10.600 4 12.600 1.700', 'chevron', { width: 1.9, wobble: 0.15, even: 0.5 })}'/>`),
  // A hand in the margin, pointing at the line that matters. Scribes drew these.
  hand: url('0 0 34 20', `<path fill-rule='evenodd' d='M1 5.500L8.500 4V17L1 15.500zM10 5C13 3.500 16 3.200 19 4.200L31 5.200C33.300 5.500 33.300 8.700 31 8.900L21.500 8.800C23.200 9.600 23.200 11.800 21.600 12.200C22.600 13.200 22 15 20.500 15.200C20.800 16.600 19.800 17.600 18.300 17.600C15.500 17.900 12.500 17.500 10 16.200zM17.500 9.700C15 9 14.600 7.600 13 7.300L13.600 6.400C15.600 6.800 16.400 8.200 18 8.700z'/>`),
  // A picture's edge, cut with a knife that wasn't quite straight.
  deckle: url('0 0 120 120', `<path d='${points([[0, 0, 1, 0, 0, 1], [120, 0, 0, 1, -1, 0], [120, 120, -1, 0, 0, -1], [0, 120, 0, -1, 1, 0]].flatMap(([x, y, ux, uy, vx, vy], k) => { const w = wander(`deckle${k}`); return Array.from({ length: 24 }, (_, i) => { const s = i * 5, o = 1.1 + (s < 14 || s > 106 ? 0 : Math.sin((Math.PI * (s - 14)) / 92) ** 2) * w(s / 7); return [x + ux * s + vx * o, y + uy * s + vy * o] }) }))}z'/>`),
  // Splashes of ink, to show a colour with, and a ring to go round the one that's chosen.
  ...Object.fromEntries([0, 1, 2].map((i) => [`blot${i}`, url('0 0 40 40', `<path d='${blob(20, 20, 17.4, `blot${i}x`, 0.075, 5 + i)}'/>`)])),
  hoop: url('0 0 48 48', `<path d='${draw(blob(24, 24, 20.8, 'hoop', 0.03), 'hoop', { width: 2.1, wobble: 0.5 })}'/>`),
}
writeFileSync('src/look/worlds/parchment.art.css', `/* Drawn by scripts/worlds/parchment.mjs. */\n:root[data-look='parchment'] {\n${Object.entries(masks).map(([k, v]) => `  --${k}: ${v};`).join('\n')}\n}\n`)
const kb = (o) => (JSON.stringify(o).length / 1024).toFixed(1)
console.log('frames', kb(art), 'map', kb(map), 'masks', kb(masks), Object.entries(art).map(([k, v]) => `${k} ${(v.body.length / 1024).toFixed(1)}`).join(', '))
