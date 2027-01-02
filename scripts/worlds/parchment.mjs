// Draws everything in Parchment: the ink round each box, the scroll, the bookmark, and the map at the back of the page.
// node scripts/worlds/parchment.mjs writes src/look/worlds/parchment.json and parchment.art.css.
// The frames are cut in nine, so one drawing fits a box of any size. Their colours are {ink}, {page} and so on, and are filled in as the style is worn.
import { writeFileSync } from 'node:fs'
import { chance, pack, pen, ribbon, smooth, sway, thin, trace, wander } from './pen.mjs'

const P = 6 // how far in from the edge of the picture a frame's line lies
const n1 = (v) => Math.round(v * 10) / 10
const ink = (pts, wide, digits = 1) => smooth(thin(ribbon(pts, wide), 0.07), true, digits)
const taper = (long, head = 7, tail = 9) => (t) => Math.min(1, 0.35 + (t * long) / head, 0.25 + ((1 - t) * long) / tail)
/** One short stroke of the pen. */
const dash = (x1, y1, x2, y2, w = 1, bow = 0) => { const mx = (x1 + x2) / 2 - (y2 - y1) * bow, my = (y1 + y2) / 2 + (x2 - x1) * bow, pts = trace(`M${x1} ${y1}Q${mx} ${my} ${x2} ${y2}`, 1.5)[0].pts; return ink(pts, (t) => w * (0.5 + 0.7 * Math.sin(Math.PI * Math.min(1, t * 0.8 + 0.12)))) }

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
  return { fill: smooth(thin(fill, 0.12), true, 1), line: lines.join('') }
}
/** One stroke all the way round, that goes a little past where it began. */
function looped(seed, W, H, S, R, { amp = 0.9, width = 1.5, side = 0 } = {}) {
  const x = P, y = P, w = W - 2 * P, h = H - 2 * P - side, ring = trace(`M${x + R} ${y}h${w - 2 * R}a${R} ${R} 0 0 1 ${R} ${R}v${h - 2 * R}a${R} ${R} 0 0 1 ${-R} ${R}h${2 * R - w}a${R} ${R} 0 0 1 ${-R} ${-R}v${2 * R - h}a${R} ${R} 0 0 1 ${R} ${-R}z`, 1.5)[0].pts
  const cut = (v, top) => Math.min(1, Math.abs(v - S) / 12, Math.abs(v - (top - S)) / 12)
  const w1 = wander(seed), w2 = wander(seed + 'w'), at = (i) => i * 1.5
  const moved = sway(ring, (along) => { const i = Math.min(ring.length - 1, Math.round(along / 1.5)), [px, py] = ring[i]; return amp * 1.4 * w1(along / 13) * cut(px, W) ** 2 * cut(py, H) ** 2 }, true)
  const lap = 9, line = [...moved, ...moved.slice(1, lap)].map(([a, b], i, all) => { const k = Math.max(0, i - moved.length + 1) / lap, j = Math.max(0, 1 - i / lap); return [a + k * 0.6 - j * 0.4, b - k * 1.3 + j * 0.9] })
  const shape = taper(line.length * 1.5, 9, 12)
  return { fill: smooth(thin(moved.slice(0, -1), 0.12), true, 1), line: ink(line, (t) => width * shape(t) * (1 + 0.4 * w2(at(t * line.length) / 12) * cut(ring[Math.round(t * (ring.length - 1))][0], W) * cut(ring[Math.round(t * (ring.length - 1))][1], H))) }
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
// A key: a box with a side to it. Pressed, the side is gone.
for (let i = 0; i < 3; i++) {
  const o = { amp: 0.7, width: 1.5, over: 2.4, loose: 0.7 }, W = 142, H = 62, up = crossed(`btn${i}`, W, H, 17, { ...o, side: 3 }), low = crossed(`low${i}`, W, H, 17, { ...o, width: 1.1, amp: 0.5 })
  let hatch = ''; const r = chance(`h${i}`), g = (W - 34) / 24; for (let k = -2; k < 27; k++) { const v = chance(`h${i}${((k % 24) + 24) % 24}`); hatch += dash(17 + k * g + v.from(-0.5, 0.5), H - P - 2.6, 16 + k * g + v.from(-0.5, 0.5), H - P + 0.3, 0.8) }
  put(`btn${i}`, W, H, [17, 17, 20, 17], p('page', low.fill) + p('ink', low.line) + p('ink', hatch) + p('page', up.fill) + p('ink', up.line))
  put(`over${i}`, W, H, [17, 17, 20, 17], p('page', low.fill) + p('ink', low.line) + p('ink', hatch) + p('wash', up.fill) + p('ink', up.line))
  const down = crossed(`btn${i}`, W, H, 17, o); put(`down${i}`, W, H, [17, 17, 20, 17], p('wash', down.fill) + p('ink', down.line))
}
// The main button, cut in wood and coloured by hand: light along the top, shading in the corner.
for (const [name, side] of [['pour', 3.5], ['pour-down', 0]]) {
  const W = 182, H = 68, top = looped('pour', W, H, 20, 7, { side, amp: 0.8, width: 1.5 }), low = looped('pour', W, H, 20, 7, { amp: 0.8, width: 1.3 })
  let light = '', dark = ''; const g = (W - 40) / 30
  for (let k = -3; k < 33; k++) { const v = chance(`p${((k % 30) + 30) % 30}`), x = 20 + k * g; if (v() < 0.72) light += dash(x, P + 4 + v.from(0, 1.5), x + g * v.from(0.6, 1.5), P + 3.6 + v.from(0, 1.2), 0.9); dark += dash(x + 2, H - P - side - 2.5, x + 2 + v.from(2, 4), H - P - side - v.from(6, 12), 1) }
  put(name, W, H, [20, 20, 23, 20], (side ? p('deep', low.fill) + p('deep', low.line) : '') + p('pour', top.fill) + p('deep', dark, " opacity='.5'") + p('glint', light, " opacity='.5'") + p('deep', top.line))
}
for (let i = 0; i < 2; i++) { const b = crossed(`in${i}`, 182, 58, 15, { amp: 0.7, width: 1.25, over: 2, loose: 0.6 }); put(`input${i}`, 182, 58, [15, 15, 15, 15], p('edge', b.line)); const o = crossed(`in${i}`, 182, 58, 15, { amp: 0.7, width: 2.3, over: 2.6, loose: 0.6 }); put(`focus${i}`, 182, 58, [15, 15, 15, 15], p('focus', o.line)) }
{ const b = looped('pill', 120, 44, 19, 15, { amp: 0.5, width: 1.3 }); put('pill', 120, 44, [19, 19, 19, 19], p('ink', b.line)) }
{ const b = looped('cap', 48, 40, 14, 5, { amp: 0.35, width: 1.15 }); put('cap', 48, 40, [14, 14, 14, 14], p('soft', b.line)) }
// ---- a bookmark, with a stitch along both edges
{
  const W = 240, H = 46, w = [wander('r1'), wander('r2')], edge = (y, k) => Array.from({ length: 58 }, (_, i) => [2 + i * 4, y + w[k](i / 4) * 0.9]), top = edge(4, 0), low = edge(H - 4, 1)
  const end = [[W - 3, 3.4], [W - 17, H / 2 + 0.6], [W - 2.5, H - 3.6]], fill = `M${[...top, ...end, ...low.reverse()].map((q) => q.map(n1).join(' ')).join('L')}z`
  let stitch = ''; for (let x = 8; x < W - 24; x += 7.2) stitch += dash(x, 9 + w[0](x / 20) * 0.6, x + 4, 9 + w[0]((x + 4) / 20) * 0.6, 1) + dash(x, H - 9 + w[1](x / 20) * 0.6, x + 4, H - 9 + w[1]((x + 4) / 20) * 0.6, 1)
  let fold = ''; for (let i = 0; i < 9; i++) fold += dash(5 + i * 1.9, 6 + i * 0.6, 4 + i * 1.5, H - 7 - i * 1.4, 0.9)
  put('mark', W, H, [0, 30, 0, 26], p('pour', fill) + p('deep', fold, " opacity='.55'") + p('onpour', stitch, " opacity='.5'") + p('deep', pen(`M2 4H${W - 3}L${W - 17} ${H / 2}L${W - 3} ${H - 4}H2`, 'mark', { width: 1.5, wobble: 0.5, over: 0, digits: 1 })))
}
// ---- a scroll: a sheet between two rolls
{
  const W = 380, H = 300, S = 66, L = W - 2 * S, hold = (seed, amp) => stray(seed, W, S, amp, 0.6)
  const roll = (y, up, seed) => {
    const a = hold(seed + 'a', 1.2), b = hold(seed + 'b', 1.4), r = 17, x1 = 20, x2 = W - 20, top = [], low = []
    for (let x = x1; x <= x2; x += 3) { top.push([x, y - r + a(x)]); low.push([x, y + r + b(x)]) }
    const body = `M${[...top, ...low.slice().reverse()].map((q) => q.map(n1).join(' ')).join('L')}z`, round = (x, k) => `M${x} ${y - r}C${x - 9 * k} ${y - r} ${x - 9 * k} ${y + r} ${x} ${y + r}C${x + 7 * k} ${y + r} ${x + 7 * k} ${y - r} ${x} ${y - r}z`
    let lines = '', g = L / 12
    for (let k = -4; k < 17; k++) { const v = chance(`${seed}${((k % 12) + 12) % 12}`), x = S + k * g; for (const [q, l] of [[0.34, 0.8], [0.52, 1], [0.68, 1.15], [0.84, 1.3]]) { const o = v.from(-3, 5), x0 = Math.max(x1 + 12, x + o), x9 = Math.min(x2 - 8, x + o + g * l * v.from(0.55, 0.95)); if (x9 - x0 > 4) lines += dash(x0, y + up * (r * 2 * q - r), x9, y + up * (r * 2 * q - r) + v.from(-0.3, 0.3), 0.95) } }
    const curl = (x, k) => `M${x + 1.5 * k} ${y + r - 2}C${x - 6 * k} ${y + r - 4} ${x - 6.5 * k} ${y - r + 5} ${x + 0.5 * k} ${y - r + 4}C${x + 5 * k} ${y - r + 5} ${x + 4.5 * k} ${y + 8} ${x + 0.5 * k} ${y + 8}C${x - 3 * k} ${y + 7} ${x - 2.5 * k} ${y - 5} ${x + 0.5 * k} ${y - 4}`
    return p('shade', body + round(x1, 1) + round(x2, -1)) + p('pale', lines) + p('ink', ink(top, () => 1.5) + ink(low, () => 1.6) + pen(round(x1, 1), seed + 'l', { width: 1.5, wobble: 0.3, over: 0, digits: 1 }) + pen(round(x2, -1), seed + 'r', { width: 1.5, wobble: 0.3, over: 0, digits: 1 })) + p('ink', pen(curl(x1, 1) + curl(x2, -1), seed + 'c', { width: 1.1, wobble: 0.2, over: 0, digits: 1 }))
  }
  const sideAt = (x, k, seed) => { const w = wander(seed), pts = []; for (let y = 30; y <= H - 30; y += 3) { const mid = y < S || y > H - S ? 0 : Math.sin((Math.PI * (y - S)) / (H - 2 * S)) ** 2; pts.push([x + k * mid * (w(y / 17) * 2.6 + (Math.abs(((y + seed.length * 31) % 74) - 37) < 3 ? 4.5 : 0)), y]) } return pts }
  const l = sideAt(34, 1, 'sl'), r = sideAt(W - 34, -1, 'sri')
  let fall = ''; const g = L / 44; for (let k = -6; k < 51; k++) { const v = chance(`f${((k % 44) + 44) % 44}`), x = S + k * g; if (x > 38 && x < W - 38) fall += dash(x, 46, x + v.from(-0.6, 0.6), 46 + v.from(4, 11), 0.9) }
  let inner = ''; for (let y = S - 12; y < H - S + 12; y += 4.6) { const v = chance(`i${Math.round(y)}`); inner += dash(W - 37, y, W - 37 - v.from(3, 8), y + v.from(2, 4), 0.85) }
  put('scroll', W, H, [S, S, S, S], p('sheet', `M${[...l, ...r.slice().reverse()].map((q) => q.map(n1).join(' ')).join('L')}z`) + p('pale', fall + inner) + p('ink', ink(l, () => 1.5) + ink(r, () => 1.5)) + roll(28, 1, 'top') + roll(H - 28, 1, 'low'))
}
// ---- what you slide, switch and mark with
{ const b = pen('M12 2.500C17.500 2.300 21.600 6.600 21.500 12S17.300 21.600 12 21.500 2.400 17.300 2.500 12 6.700 2.600 12 2.500z', 'knob', { width: 1.7, wobble: 0.5, digits: 2 }), f = 'M12 3C17 3 21 7 21 12s-4 9-9 9-9-4-9-9 4-9 9-9z'; put('knob', 24, 24, null, p('page', f) + p('ink', b) + p('ink', dash(8, 17.500, 16.500, 15, 0.8) + dash(9.500, 19.200, 17.500, 16.800, 0.8))); put('knob-on', 24, 24, null, p('pour', f) + p('deep', b) + p('deep', dash(8, 17.500, 16.500, 15, 1) + dash(9.500, 19.200, 17.500, 16.800, 1)) + p('glint', dash(7, 9.500, 11, 6, 1.1), " opacity='.7'")) }
{ const pts = []; const w = wander('rule'); for (let x = 0; x <= 240; x += 3) pts.push([x, 4 + w(x / 16) * 1.1 * Math.sin((Math.PI * x) / 240) ** 2 * 1.3]); put('rule', 240, 8, null, p('pale', ink(pts, (t) => 1.15 * (1 + 0.35 * w(t * 20) * Math.sin(Math.PI * t) ** 2)))) ; put('rule-ink', 240, 8, null, p('ink', ink(pts, (t) => 1.7 * (1 + 0.35 * w(t * 20) * Math.sin(Math.PI * t) ** 2)))) }

// ---------------------------------------------------------------- the map
const line = (d, seed, o = {}) => pen(d, seed, { width: 1.35, wobble: 0.55, over: 0.9, even: 1, off: 0.09, digits: 1, reach: 9, ...o })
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
{ // the way there, and the cross at the end of it
  const pts = trace('M0 0C60-40 110 30 170-6S250-96 330-70S420 20 470-30', 1)[0].pts, r = chance('route'); let d = ''
  for (let i = 0; i < pts.length - 12; i += 17) d += dash(...pts[i], ...pts[Math.min(pts.length - 1, i + 9 + Math.round(r() * 2))], 2.1)
  map.way = d + line('M462-44L484-18M485-43L461-19', 'cross', { width: 3, wobble: 0.6 })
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
  cork: url('0 0 24 24', `<path d='M5 8h14l-2 12H7z'/>`),
  // The grain of old paper: a few fibres and some speckles.
  grain: url('0 0 320 320', (() => { const r = chance('grain'); let d = ''; for (let i = 0; i < 74; i++) { const x = r() * 320, y = r() * 320, a = r() * 6.28, l = r.from(5, 20); d += `<path opacity='${n1(r.from(0.2, 0.7))}' stroke-width='${n1(r.from(0.4, 0.9))}' d='M${n1(x)} ${n1(y)}q${n1(Math.cos(a) * l + r.from(-5, 5))} ${n1(Math.sin(a) * l + r.from(-5, 5))} ${n1(Math.cos(a) * l * 1.8)} ${n1(Math.sin(a) * l * 1.800)}'/>` } let dots = ''; for (let i = 0; i < 120; i++) dots += `<circle cx='${n1(r() * 320)}' cy='${n1(r() * 320)}' r='${n1(r() ** 3 * 1.5 + 0.3)}' opacity='${n1(r.from(0.2, 0.8))}'/>`; return `<g fill='none' stroke='#000'>${d}</g>${dots}` })(), " width='320' height='320'"),
}
writeFileSync('src/look/worlds/parchment.art.css', `/* Drawn by scripts/worlds/parchment.mjs. */\n:root[data-look='parchment'] {\n${Object.entries(masks).map(([k, v]) => `  --${k}: ${v};`).join('\n')}\n}\n`)
const kb = (o) => (JSON.stringify(o).length / 1024).toFixed(1)
console.log('frames', kb(art), 'map', kb(map), 'masks', kb(masks), Object.entries(art).map(([k, v]) => `${k} ${(v.body.length / 1024).toFixed(1)}`).join(', '))
