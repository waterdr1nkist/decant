// Draws Campfire: the forest round the clearing, the fire, and everything made of wood. Nothing here has a colour of its own, only the names of some,
// which campfire.css gives for each hour of the day. Run it after changing something: node scripts/worlds/campfire.mjs
import { writeFileSync } from 'node:fs'
import { chance, pack, wander } from './pen.mjs'

const mix = (a, b, t) => a + (b - a) * t, clamp = (v, a, b) => Math.min(b, Math.max(a, v))
/** Corner to corner with straight sides, like paper cut with a knife. Everything goes round the same way, so that two things on top of each other never make a hole. */
const cut = (list, digits = 1, closed = true) => {
  const k = 10 ** digits, round = list.reduce((t, a, i) => { const b = list[(i + 1) % list.length]; return t + a[0] * b[1] - b[0] * a[1] }, 0), pts = closed && round < 0 ? [...list].reverse() : list, p = pts.map(([x, y]) => [Math.round(x * k) / k, Math.round(y * k) / k])
  return `M${pack(p[0], k)}${p.slice(1).map((q, i) => `l${pack([q[0] - p[i][0], q[1] - p[i][1]], k)}`).join('')}${closed ? 'z' : ''}`
}

// ---------------------------------------------------------------- the forest
const W = 1900, H = 560
/** One side of a spruce, from the top down. Every bough leaves the trunk, hangs to a point, and comes back in short steps where its twigs end.
 *  Near the top they reach up, lower down they hang, and here and there one has broken off. */
function side(r, h, w, { step, droop, twigs, bare, full }) {
  const pts = [], lights = []
  let t = 0.035
  while (t < 1 - bare - 0.001) {
    const u = t / (1 - bare), reach = w * (0.045 + 0.955 * u ** 0.86) * r.from(0.74, 1.12) * (r() < 0.12 ? 0.62 : 1), y = -h + t * h, next = Math.min(1 - bare, t + step * (0.5 + 0.8 * u) * r.from(0.7, 1.35))
    const hang = droop * (-0.25 + 1.35 * u) * r.from(0.75, 1.25), gap = (next - t) * h, low = y + reach * hang + gap * 0.55, root = reach * r.from(full, full + 0.16)
    pts.push([root, y], [mix(root, reach, 0.55), mix(y, low, 0.34)], [reach, low])
    lights.push([[root * 0.8, y + gap * 0.1], [mix(root, reach, 0.55), mix(y, low, 0.34)], [reach, low], [mix(root, reach, 0.45), mix(y, low, 0.62) + gap * 0.1]])
    for (let k = 0; k < twigs; k++) { const a = 1 - (k + 0.5) / (twigs + 0.5), b = 1 - (k + 0.86) / (twigs + 0.5); pts.push([mix(root, reach, a), low - reach * hang * (1 - a) * 0.5 + gap * 0.06], [mix(root, reach, b) * 1.03, low - reach * hang * (1 - b) * 0.45 + gap * r.from(0.24, 0.5)]) }
    t = next
  }
  return { pts, lights }
}
/** A spruce standing at (x, y). `lights` are the tops of the boughs on its right, where the moon or the morning is. */
function spruce(r, x, y, h, w, o = {}) {
  const how = { step: 0.075, droop: 0.42, twigs: 1, bare: 0.04, full: 0.3, ...o }, a = side(r, h, w, how), b = side(r, h, w, how), lean = r.from(-0.02, 0.02) * h, trunk = Math.max(0.6, w * 0.07), k = how.digits ?? 1
  const put = ([px, py], s) => [x + px * s - lean * (py / h) ** 2, y + py]
  return {
    d: cut([put([0, -h * 1.03], 1), ...a.pts.map((p) => put(p, 1)), put([trunk, -h * how.bare], 1), put([trunk * 1.25, 5], 1), put([-trunk * 1.25, 5], 1), put([-trunk, -h * how.bare], 1), ...b.pts.reverse().map((p) => put(p, -1))], k),
    lights: a.lights.filter((_, i) => i > 2).map((l) => cut(l.map((p) => put(p, 1)), k)).join(''),
  }
}
/** How high the ground is at x: lowest in the middle of the clearing, and up at both sides. */
const ground = (seed, base, sides, rough) => { const w = wander(seed); return (x) => { const u = (x - W / 2) / (W / 2); return base - sides * Math.abs(u) ** 1.7 - w(x / 210) * rough - w(x / 70 + 40) * rough * 0.3 } }
function ridge(seed, base, sides, rough, trees) {
  const at = ground(seed, base, sides, rough), r = chance(seed), pts = []
  for (let x = -20; x <= W + 20;) { const y = at(x); if (trees) { const h = trees * r.from(0.45, 1.15), w = h * r.from(0.17, 0.25); pts.push([x, y], [x + w * 0.55, y - h * 0.45], [x + w * 0.5, y - h * 0.5], [x + w, y - h], [x + w * 1.5, y - h * 0.5], [x + w * 1.45, y - h * 0.45], [x + w * 2, y]); x += w * r.from(1.5, 2.3) } else { pts.push([x, y]); x += 46 } }
  return cut([...pts, [W + 20, H + 20], [-20, H + 20]])
}
/** A stand of spruces along a piece of ground. `thick` is how close together, `open` keeps them off the middle, and `at` names places and heights. */
function stand(seed, floor, { high = [0, 0], thick = 0, open = 0, at = [], ...o }) {
  const r = chance(seed), trees = [...at]
  for (let x = -10; x < W + 20 && thick;) {
    const u = Math.abs((x - W / 2) / (W / 2)), tall = mix(high[0], high[1], r()) * (1 + 0.55 * u ** 2)
    if (u > open * r.from(0.8, 1.15)) trees.push([x, tall]); x += tall * thick * r.from(0.5, 1.6)
  }
  const drawn = trees.sort((a, b) => b[1] - a[1]).map(([x, tall]) => spruce(r, x, floor(x) + r.from(2, 8), tall, tall * r.from(0.15, 0.215), o))
  const land = []; for (let x = -20; x <= W + 20; x += 50) land.push([x, floor(x)])
  return { d: drawn.map((t) => t.d).join('') + cut([...land, [W + 20, H + 20], [-20, H + 20]]), lights: drawn.map((t) => t.lights).join('') }
}
/** Grass: blades in tufts, close together here and there. */
function grass(seed, floor, { high, gap, tuft }) {
  const r = chance(seed), w = wander(`${seed} thick`), top = []
  for (let x = -10; x < W + 20;) {
    const much = clamp(0.5 + 0.9 * w(x / 90), 0.1, 1), y = floor(x)
    for (let n = Math.round(tuft * much * r.from(0.6, 1.2)); n > 0; n--) { const h = high * much * r.from(0.45, 1.1), lean = h * r.from(-0.4, 0.4), b = r.from(1.3, 2.4); top.push([x, y], [x + b * 0.5 + lean * 0.4, y - h * 0.6], [x + b * 0.5 + lean, y - h], [x + b * 0.9 + lean * 0.35, y - h * 0.5], [x + b, y]); x += b * r.from(0.8, 1.7) }
    x += Math.max(4, gap * r.from(0.5, 1.6) * (1.3 - much))
  }
  return cut([...top, [W + 30, H + 20], [-20, H + 20]])
}
const far = ground('far', 372, 84, 16), mid = ground('mid', 430, 74, 13), near = ground('near', 486, 52, 9), front = ground('front', 541, 20, 6)
const woods = {
  hills: [ridge('hill a', 300, 46, 46, 0), ridge('hill b', 336, 70, 30, 17)],
  far: stand('far trees', far, { high: [58, 108], thick: 0.19, digits: 0, step: 0.12, full: 0.36 }).d + cut([...Array.from({ length: 39 }, (_, i) => [i * 50, far(i * 50) - 27]), [1900, 470], [0, 470]], 0),
  mid: stand('mid trees', mid, { high: [112, 196], thick: 0.21, open: 0.2, step: 0.085, full: 0.3 }),
  near: stand('near trees', near, { at: [[96, 430], [205, 330], [292, 410], [372, 286], [1452, 262], [1521, 348], [1612, 438], [1704, 352], [1790, 460], [1876, 380]], step: 0.056, twigs: 2, droop: 0.46, full: 0.24, bare: 0.06 }),
  grass: grass('grass', near, { high: 11, gap: 26, tuft: 9 }), front: grass('front grass', front, { high: 30, gap: 14, tuft: 12 }),
}
console.log(Object.entries(woods).map(([k, v]) => `${k} ${(JSON.stringify(v).length / 1024).toFixed(0)}`).join(' KB, '), 'KB')


// ---------------------------------------------------------------- wood
const el = (tag, a, inside) => `<${tag}${Object.entries(a).map(([k, v]) => (v === undefined ? '' : ` ${k}="${typeof v === 'number' ? +v.toFixed(2) : v}"`)).join('')}${inside === undefined ? '/>' : `>${inside}</${tag}>`}`
const shape = (d, fill, more = {}) => el('path', { d, fill, ...more }), line = (d, stroke, w, more = {}) => el('path', { d, fill: 'none', stroke, 'stroke-width': w, 'stroke-linecap': 'round', 'stroke-linejoin': 'round', ...more })
/** A smooth line through points. */
const flow = (pts, digits = 1) => { const k = 10 ** digits, n = (v) => Math.round(v * k) / k; let d = `M${n(pts[0][0])} ${n(pts[0][1])}`; for (let i = 1; i < pts.length - 1; i++) d += `Q${n(pts[i][0])} ${n(pts[i][1])} ${n((pts[i][0] + pts[i + 1][0]) / 2)} ${n((pts[i][1] + pts[i + 1][1]) / 2)}`; return d + `L${n(pts.at(-1)[0])} ${n(pts.at(-1)[1])}` }
/** An edge that was sawn by hand, from one x to another: it drifts a little, and it's been knocked here and there. */
function sawn(r, x0, x1, y, { off = 0.7, every = 17, chips = 0 } = {}) {
  const n = Math.max(2, Math.round(Math.abs(x1 - x0) / every)), pts = Array.from({ length: n + 1 }, (_, i) => [mix(x0, x1, i / n), y + (i && i < n ? r.from(-off, off) : 0)])
  for (let c = 0; c < chips; c++) { const i = 1 + Math.floor(r() * (pts.length - 2)), [cx, cy] = pts[i], d = Math.sign(x1 - x0), deep = r.from(1.1, 2) * (y < 20 ? 1 : -1); pts.splice(i, 1, [cx - d * r.from(2, 3.5), cy], [cx - d * 0.6, cy + deep], [cx + d * r.from(1, 2), cy + deep * 0.8], [cx + d * r.from(2.6, 4), cy]) }
  return pts
}
/** Lines of the grain, which part round a knot. */
function grains(r, box, { lines, knot, color = '{grain}', strong = 1 }) {
  const [x0, y0, x1, y1] = box; let s = ''
  for (let i = 0; i < lines; i++) {
    const y = mix(y0, y1, (i + r.from(0.25, 0.75)) / lines), w = wander(`${box} ${i} ${lines} ${r()}`), from = r.from(0, 0.3) * (x1 - x0), to = (x1 - x0) * r.from(0.7, 1), pts = []
    for (let x = x0 + from; x <= x0 + to; x += 9) { let v = y + w(x / 46) * 1.5; if (knot) { const d = (x - knot[0]) / knot[2], side = y < knot[1] ? -1 : 1; v += side * knot[2] * 0.75 * Math.exp(-d * d) * Math.exp(-(((y - knot[1]) / (knot[2] * 2)) ** 2)) } pts.push([x, clamp(v, y0, y1)]) }
    if (pts.length > 2) s += line(flow(pts), color, r.from(0.6, 1.15), { opacity: (r.from(0.3, 0.62) * strong).toFixed(2) })
  }
  if (knot) { const [x, y, k] = knot; s += el('ellipse', { cx: x, cy: y, rx: k, ry: k * 0.62, fill: color, opacity: 0.55 * strong }) + el('ellipse', { cx: x + 0.3, cy: y, rx: k * 0.52, ry: k * 0.3, fill: '{low}', opacity: 0.8 * strong }) + el('ellipse', { cx: x, cy: y, rx: k * 1.5, ry: k * 0.95, fill: 'none', stroke: color, 'stroke-width': 0.7, opacity: 0.45 * strong }) }
  return s
}
const nail = (x, y, k = 2.2) => el('ellipse', { cx: x + 0.5, cy: y + 1.3, rx: k * 1.05, ry: k * 0.95, fill: '{low}', opacity: 0.75 }) + el('circle', { cx: x, cy: y, r: k, fill: '{nail}' }) + el('path', { d: `M${x - k * 0.62} ${y - k * 0.1}a${k * 0.7} ${k * 0.7} 0 0 1 ${k * 0.8}-${k * 0.55}`, fill: 'none', stroke: '{shine}', 'stroke-width': 0.9, 'stroke-linecap': 'round' })
/** The lower half of an outline, pushed down: how thick the plank is. */
const under = (low, by) => cut([...low, ...[...low].reverse().map(([x, y]) => [x, y + by])])

/** A board for the signpost. `left` and `right` are its ends: cut to an arrow, sawn off, notched, or worn round. */
function board(seed, { w = 214, h = 40, left = 'sawn', right = 'arrow', wood = '{wood}', painted = false, nails = [[21, 9]], knot, tall = [3, 33.5], thick = 3, chips = 1 }) {
  const r = chance(seed), [t, b] = tall, m = (t + b) / 2 + r.from(-0.8, 0.8), tip = r.from(15, 18), slant = r.from(-1.6, 1.6)
  const ends = {
    arrow: (s, x) => [[x - s * tip, t], [x - s * tip * 0.52, mix(t, m, 0.44)], [x, m - 1], [x - s * 0.4, m + 1.4], [x - s * tip * 0.5, mix(b, m, 0.46)], [x - s * (tip - 1), b]],
    sawn: (s, x) => [[x - s * (1.5 + Math.max(0, slant)), t], [x - s * (1 + Math.max(0, slant / 2)), m], [x - s * (1.5 + Math.max(0, -slant)), b]],
    notch: (s, x) => [[x - s * 1.5, t], [x - s * 8.5, m], [x - s * 2, b]],
    worn: (s, x) => [[x - s * 7, t], [x - s * 2.6, t + 4.5], [x - s * 1.2, m - 3], [x - s * 2, m + 5], [x - s * 5, b - 2.6], [x - s * 9, b]],
  }
  const R = ends[right](1, w - 1.5), L = ends[left](-1, 1.5).reverse()
  const top = sawn(r, L.at(-1)[0], R[0][0], t, { chips: chips > 1 ? 1 : 0 }), low = sawn(r, R.at(-1)[0], L[0][0], b, { chips: chips ? 1 : 0 })
  const face = [...top, ...R.slice(1), ...low.slice(1), ...L.slice(1, -1)], lows = [...R.slice(right === 'arrow' ? 2 : 1), ...low.slice(1), ...(left === 'arrow' ? L.slice(1, 4) : left === 'notch' ? [] : L.slice(1, 2))]
  const ids = `b${seed.replace(/\W/g, '')}`
  let s = shape(cut(lows.map(([x, y]) => [x + 1, y + thick + 2.4]).concat([...lows].reverse())), '{shade}') + shape(under(lows, thick), '{low}') + shape(cut(face), painted ? '{pour}' : wood)
  const inside = grains(r, [6, t + 3, w - 8, b - 2], { lines: painted ? 5 : 6, knot, color: painted ? '{paintlow}' : '{grain}', strong: painted ? 0.75 : 1 })
  // Fresh paint, put on with a wide brush along the board: it's thinner where the hairs parted, and it never quite reached the worn edges.
  const paint = painted ? Array.from({ length: 7 }, (_, i) => { const y = mix(t + 3, b - 3, (i + r.from(0.2, 0.8)) / 7), x = r.from(4, w * 0.4), l = r.from(w * 0.3, w * 0.6); return line(flow([[x, y], [x + l / 2, y + r.from(-0.8, 0.8)], [Math.min(w - 12, x + l), y + r.from(-0.8, 0.8)]]), i % 2 ? '{painthi}' : '{paintlow}', r.from(0.8, 2.2), { opacity: r.from(0.16, 0.34).toFixed(2) }) }).join('') : ''
  s += el('clipPath', { id: ids }, el('path', { d: cut(face) })) + el('g', { 'clip-path': `url(#${ids})` }, inside + paint
    + shape(cut([...low.map(([x, y]) => [x, y + 0.5]), ...[...low].reverse().map(([x, y]) => [x, y - 2.2])]), '{low}', { opacity: 0.3 })
    + (painted ? [[L.at(-1)[0] + 1, t], [L[0][0], b], [w * r.from(0.35, 0.5), b], [w - tip - r.from(8, 24), t]].map(([x, y]) => { const k = r.from(2, 4.5), d = y < 20 ? 1 : -1; return shape(cut([[x - k * 1.4, y - d], [x + k * 1.6, y - d], [x + k * 0.8, y + d * k * 0.34], [x - k * 0.2, y + d * k * 0.5], [x - k, y + d * k * 0.2]]), '{raw}', { opacity: 0.85 }) }).join('') : ''))
  // Light from above catches the top edge, and the cut ends are paler than the face.
  s += line(flow(top.map(([x, y]) => [x, y + 0.7]), 1), painted ? '{painthi}' : '{hi}', 1.2, { opacity: painted ? 0.8 : 0.75 })
  if (right === 'arrow') s += line(cut(R.slice(0, 3).map(([x, y]) => [x - 0.9, y + 0.7]), 1, false), painted ? '{painthi}' : '{raw}', 1.3, { opacity: 0.6 })
  if (left === 'arrow') s += line(cut(L.slice(3).map(([x, y]) => [x + 0.9, y + 0.7]), 1, false), painted ? '{painthi}' : '{raw}', 1.3, { opacity: 0.6 })
  if (left === 'sawn' || left === 'notch') s += line(cut(L.map(([x, y]) => [x + 0.8, y]), 1, false), '{raw}', 1.5, { opacity: 0.5 })
  if (right === 'sawn') s += line(cut(R.map(([x, y]) => [x - 0.7, y]), 1, false), '{low}', 1.3, { opacity: 0.55 })
  return { w, h, body: s + nails.map(([x, y]) => nail(x, y)).join('') }
}
const KINDS = [
  { left: 'sawn', right: 'arrow', wood: '{wood}', knot: [186, 23, 3.2] },
  { left: 'notch', right: 'arrow', wood: '{wood2}', chips: 2 },
  { left: 'arrow', right: 'sawn', wood: '{wood3}', nails: [[25, 9]], knot: [194, 14, 2.8] },
  { left: 'worn', right: 'arrow', wood: '{wood}', knot: [178, 13, 2.6], chips: 2 },
  { left: 'arrow', right: 'worn', wood: '{wood2}', nails: [[25, 9]], knot: [188, 24, 3.4] },
  { left: 'sawn', right: 'arrow', wood: '{wood3}', chips: 2 },
]
const art = {}
KINDS.forEach((k, i) => { for (const painted of [false, true]) art[`${painted ? 'paint' : 'board'}${i + 1}`] = { ...board(`board ${i}`, { ...k, painted }), slice: [0, 34, 0, 42] } })

/** Three links of chain, going up from (x, y). */
const chain = (x, y) => [0, 1, 2].map((i) => i % 2 ? el('rect', { x: x - 0.8, y: y - 5.5 - i * 4.4, width: 1.6, height: 6.4, rx: 0.8, fill: '{nail}' }) : el('ellipse', { cx: x, cy: y - 2.3 - i * 4.4, rx: 2, ry: 3.1, fill: 'none', stroke: '{nail}', 'stroke-width': 1.3 })).join('')
/** A sign on two chains, with a line routed round it. */
function sign(seed, painted) {
  const r = chance(seed), w = 112, h = 96, t = 17, b = 89, c = 4.5, pts = [[c + 1, t], ...sawn(r, 24, w - 24, t, { off: 0.5 }), [w - c - 1, t], [w - 1.5, t + c], ...[...sawn(r, 40, 68, w - 1.5, { off: 0.5, every: 12 })].map(([a, x]) => [x, a]), [w - 1.5, b - c], [w - c - 1, b], ...sawn(r, w - 24, 24, b, { off: 0.5 }), [c + 1, b], [1.5, b - c], ...[...sawn(r, 68, 40, 1.5, { off: 0.5, every: 12 })].map(([a, x]) => [x, a]), [1.5, t + c]]
  const low = [[w - 1.5, b - c], [w - c - 1, b], [w / 2, b], [c + 1, b], [1.5, b - c]], id = `s${seed.replace(/\W/g, '')}`
  const rim = cut([[c + 5, t + 5.5], [w - c - 5, t + 5.5], [w - 7, t + c + 5.5], [w - 7, b - c - 5], [w - c - 5, b - 5], [c + 5, b - 5], [7, b - c - 5], [7, t + c + 5.5]])
  return { w, h, slice: [34, 22, 26, 22], body: shape(cut([...low.map(([x, y]) => [x + 1, y + 5.4]), ...[...low].reverse()]), '{shade}') + shape(under(low, 3.2), '{low}') + shape(cut(pts), painted ? '{pour}' : '{wood2}')
    + el('clipPath', { id }, el('path', { d: cut(pts) })) + el('g', { 'clip-path': `url(#${id})` }, grains(r, [4, t + 4, w - 4, b - 3], { lines: 9, color: painted ? '{paintlow}' : '{grain}', strong: painted ? 0.6 : 0.9 }) + shape(cut([[0, b - 2.4], [w, b - 2.4], [w, b + 1], [0, b + 1]]), '{low}', { opacity: 0.3 }))
    + line(rim, painted ? '{on}' : '{raw}', 1.2, { opacity: painted ? 0.45 : 0.55 }) + line(cut([[c + 2, t + 0.7], [w - c - 2, t + 0.7]], 1, false), painted ? '{painthi}' : '{hi}', 1.3, { opacity: 0.8 })
    + [13, w - 13].map((x) => chain(x, t - 1.4) + el('circle', { cx: x, cy: t + 2.6, r: 2, fill: '{nail}' }) + el('circle', { cx: x, cy: t + 2.6, r: 0.8, fill: '{low}' })).join('') }
}
art.sign = sign('sign', false); art.signon = sign('sign', true)
// The plank with the name on it, and the one behind Settings.
art.plank = { ...board('name plank', { w: 236, h: 54, left: 'worn', right: 'worn', wood: '{wood2}', tall: [3, 46], thick: 3.6, nails: [[11, 24.5], [225, 24.5]], chips: 1 }), slice: [0, 24, 0, 24] }

/** Squared timber, weathered: one face in the light, one turned away, and cracks along it. */
function post() {
  const r = chance('post'), w = 30, h = 240; let s = el('rect', { width: w, height: h, fill: '{post}' }) + el('rect', { width: 6, height: h, fill: '{low}', opacity: 0.55 }) + el('rect', { x: w - 4, width: 4, height: h, fill: '{posthi}', opacity: 0.75 })
  for (let i = 0; i < 9; i++) { const x = r.from(7, w - 5), lo = wander(`p${i}`), p = []; for (let y = -6; y <= h + 6; y += 20) p.push([x + lo((y % h) / 50) * 1.1, y]); s += line(flow(p), '{grain}', r.from(0.6, 1.2), { opacity: r.from(0.3, 0.6).toFixed(2) }) }
  for (const [x, y, l] of [[13, 40, 46], [20, 138, 62], [10, 186, 30]]) s += shape(cut([[x, y], [x + 1.3, y + l * 0.4], [x + 0.4, y + l], [x - 0.9, y + l * 0.55]]), '{low}', { opacity: 0.9 })
  return { w, h, slice: null, body: s + el('ellipse', { cx: 17, cy: 112, rx: 3.6, ry: 5, fill: '{grain}', opacity: 0.6 }) + el('ellipse', { cx: 17, cy: 112, rx: 1.7, ry: 2.6, fill: '{low}', opacity: 0.8 }) }
}
art.post = post()
/** Five turns of rope round the post, with its end tucked under. */
function rope() {
  const w = 40, h = 26; let s = ''
  for (let i = 0; i < 3; i++) { const y = 2.4 + i * 6.6; s += el('rect', { x: 2, y: y + 1.4, width: w - 4, height: 6, rx: 3, fill: '{shade}' }) + el('rect', { x: 2, y, width: w - 4, height: 6, rx: 3, fill: '{rope}' }); for (let x = 4; x < w - 3; x += 5.2) s += line(`M${x} ${y + 5.3}l3-4.600`, '{ropelow}', 1, { opacity: 0.75 }); s += line(`M4.500 ${y + 0.9}H${w - 5}`, '{ropehi}', 0.8, { opacity: 0.55 }) }
  return { w, h, slice: null, body: s + line('M29 20.500c3 1 4.500 2.500 5 4.600', '{rope}', 2.8) + line('M30 20.800l1-1M32.500 22.500l1.300-1', '{ropelow}', 0.9) }
}
art.rope = rope()

/** Planed boards for the page: smooth, and only the edges show that somebody made them. */
function panel(seed, { nails = false, face = '{face}', edge = '{faceline}', side = '{faceside}', thick = 3, off = 0.55, n = 96, c = 26, round = 3 }) {
  const r = chance(seed), m = 3, e = n - 4 - thick
  // Every side starts and ends where the corners are, so that it can be repeated.
  const a = sawn(r, c, n - c, m, { off, every: 11 }), b = sawn(r, m + c - 3, e - c + 4, n - m, { off, every: 11 }), d = sawn(r, n - c, c, e, { off, every: 11 }), g = sawn(r, e - c + 4, m + c - 3, m, { off, every: 11 })
  const pts = [[m + round, m], ...a, [n - m - round, m], [n - m, m + round], ...b.map(([x, y]) => [y, x]), [n - m, e - round], [n - m - round, e], ...d, [m + round, e], [m, e - round], ...g.map(([x, y]) => [y, x]), [m, m + round]]
  const low = [[n - m, e - round], [n - m - round, e], ...d, [m + round, e], [m, e - round]]
  return { w: n, h: n, slice: [c, c, c, c], body: shape(under(low, thick), side) + shape(cut(pts), face) + line(cut(pts), edge, 1.1) + line(cut([[m + round, m + 1.1], ...a.map(([x, y]) => [x, y + 1.1]), [n - m - round, m + 1.1]], 1, false), '{facehi}', 1, { opacity: 0.9 })
    + (nails ? [[10.5, 10.5], [n - 10.5, 10.5], [10.5, e - 7.5], [n - 10.5, e - 7.5]].map(([x, y]) => nail(x, y, 1.9)).join('') : '') }
}
art.card = panel('card', { n: 200 }); art.nailed = panel('nailed', { n: 200, nails: true }); art.thin = panel('thin', { n: 120, thick: 1.6, off: 0.4 }); art.pop = panel('pop', { n: 200, thick: 4, face: '{pop}', edge: '{popline}' })
/** A sheet of paper: a little wavy, torn off along the bottom, and held by two tacks. */
function paper() {
  const r = chance('paper'), w = 110, h = 74, a = sawn(r, 24, w - 24, 4, { off: 0.4, every: 10 }), tear = []
  for (let x = w - 3; x > 3; x -= r.from(3, 6)) tear.push([x, h - 7 + (x > 20 && x < w - 20 ? r.from(-1.3, 1.3) : 0)])
  const pts = [[3, 4.4], ...a, [w - 3, 3.6], [w - 2.6, h / 2], ...tear, [2.6, h / 2]]
  return { w, h, slice: [20, 20, 20, 20], body: shape(cut(pts.map(([x, y]) => [x + 1, y + 2.6])), '{shade}') + shape(cut(pts), '{paper}') + line(cut([...tear.map(([x, y]) => [x, y - 0.6])], 1, false), '{paperlow}', 1.1) + [8.5, w - 8.5].map((x) => nail(x, 8.2, 1.8)).join('') }
}
art.paper = paper()
// Long quiet grain for the faces, so pale that it's only there when you look for it.
{ const r = chance('faces'), w = 560, h = 240; let s = ''; for (let i = 0; i < 15; i++) { const y = (i + r.from(0.2, 0.8)) * (h / 15), lo = wander(`f${i}`), p = []; for (let x = 0; x <= w; x += 28) p.push([x, y + lo((x % w) / 110) * 4 * Math.sin((Math.PI * x) / w)]); s += line(flow(p), '{facegrain}', r.from(0.7, 1.6), { opacity: r.from(0.4, 1).toFixed(2) }) } art.grain = { w, h, slice: null, body: s } }

/** A ring with flats, as an axe leaves it. */
const ring = (r, x, y, rx, ry, n, off) => Array.from({ length: n }, (_, i) => { const a = ((i + r.from(-0.2, 0.2)) / n) * Math.PI * 2, k = 1 + r.from(-off, off); return [x + Math.cos(a) * rx * k, y + Math.sin(a) * ry * k] })
/** Sawn straight across a branch: bark, pale wood, the years in it, and a crack that opened as it dried. */
function slice(seed, size, { bark = 3.2, years = 4, rim = '{bark}' } = {}) {
  const r = chance(seed), m = size / 2, R = m - 2.2; let s = shape(cut(ring(r, m + 0.5, m + 2, R, R, 18, 0.02)), '{shade}') + shape(cut(ring(r, m, m, R, R, 20, 0.025)), rim) + shape(cut(ring(r, m, m - 0.3, R - bark, R - bark, 18, 0.02)), '{pale}')
  for (let k = 1; k < years; k++) { const q = ((R - bark) * k) / years; s += line(cut(ring(r, m + 0.8, m - 0.4, q, q, 14, 0.05)), '{year}', 0.9, { opacity: 0.55 }) }
  return { w: size, h: size, slice: null, body: s + shape(cut([[m + 0.8, m - 0.2], [m + (R - bark) * 0.6, m + (R - bark) * 0.44], [m + (R - bark) * 0.97, m + (R - bark) * 0.56], [m + (R - bark) * 0.56, m + (R - bark) * 0.56]]), '{year}', { opacity: 0.6 }) + line(`M${m - R * 0.6} ${m - R * 0.68}a${R * 0.92} ${R * 0.92} 0 0 1 ${R * 0.9}-${R * 0.24}`, '{palehi}', 1.2, { opacity: 0.8 }) }
}
art.slice = slice('slice', 48)
// The peg of a switch, and the bead on a cord.
art.peg = slice('peg', 40, { bark: 2, years: 3, rim: '{year}' }); art.pegon = { ...art.peg, body: slice('peg', 40, { bark: 2.6, years: 3, rim: '{on}' }).body }
{ const m = 22, r = chance('bead'); let s = el('circle', { cx: m + 0.5, cy: m + 2.2, r: 17, fill: '{shade}' }) + el('circle', { cx: m, cy: m, r: 17, fill: '{pale}' }) + shape(`M5 22a17 17 0 0 0 34 0c-2 8-9 12.500-17 12.500S7 30 5 22z`, '{year}', { opacity: 0.55 }); for (const k of [-9, -3.5, 2, 7.5]) s += line(flow([[6.5 + Math.abs(k) * 0.5, m + k], [m, m + k * 1.15 + r.from(-0.8, 0.8)], [37.5 - Math.abs(k) * 0.5, m + k]]), '{year}', 1, { opacity: 0.5 }); art.bead = { w: 44, h: 44, slice: null, body: s + el('ellipse', { cx: 7.2, cy: m, rx: 2, ry: 4, fill: '{low}', opacity: 0.7 }) + el('ellipse', { cx: 36.8, cy: m, rx: 2, ry: 4, fill: '{low}', opacity: 0.7 }) + line('M12.500 12.500c3-3.600 7-5 10.500-5', '{palehi}', 2.4, { opacity: 0.85 }) } }

/** The park's own sign: a log across the top for things to stand on, and a board of three planks below it with a line routed round. */
function park() {
  const r = chance('park'), w = 320, h = 240, x0 = 15, x1 = w - 15, t = 20, b = h - 9, c = 46
  const a = sawn(r, c, w - c, t, { off: 0.4 }), d = sawn(r, w - c, c, b, { off: 0.8 }), low = [[x1 + 0.6, b - 8], [x1 - 1, b], ...d, [x0 + 1, b], [x0 - 0.6, b - 8]]
  const face = [[x0, t], ...a, [x1, t], [x1 + 0.8, 90], [x1 - 0.5, 91.5], [x1 + 0.4, 150], [x1 - 0.8, 151.500], ...low, [x0 + 0.8, 151.500], [x0 - 0.6, 150], [x0 + 0.5, 91.5], [x0 - 0.8, 90]]
  const top = [[2, 5], ...sawn(r, c, w - c, 3, { off: 0.6 }), [w - 2, 4.500]], bot = [[w - 2, 20], ...sawn(r, w - c, c, 21.500, { off: 0.6 }), [2, 20.5]]
  let s = shape(cut([...low.map(([x, y]) => [x + 1, y + 7]), ...[...low].reverse()]), '{shade}') + shape(under(low, 4.5), '{low}') + shape(cut(face), '{wood2}')
  s += el('clipPath', { id: 'pk' }, el('path', { d: cut(face) })) + el('g', { 'clip-path': 'url(#pk)' }, grains(r, [x0 + 2, t + 8, x1 - 2, b - 4], { lines: 17, strong: 0.72 }) + [[90.8, 0], [150.8, 1]].map(([y]) => line(`M0 ${y}H${w}`, '{low}', 1.7, { opacity: 0.8 }) + line(`M0 ${y + 1.5}H${w}`, '{hi}', 0.8, { opacity: 0.4 })).join('') + shape(`M0 ${t}H${w}V${t + 9}H0z`, '{low}', { opacity: 0.5 }))
  s += line(cut([[x0 + 14, t + 17], [x1 - 14, t + 17], [x1 - 9, t + 22], [x1 - 9, b - 14], [x1 - 14, b - 9], [x0 + 14, b - 9], [x0 + 9, b - 14], [x0 + 9, t + 22]]), '{raw}', 1.5, { opacity: 0.6 })
  for (const x of [x0 + 20, x1 - 20]) s += nail(x, t + 25.500, 2.4) + nail(x, b - 18, 2.4)
  s += shape(cut([...top, ...bot]), '{bark}') + el('clipPath', { id: 'lg' }, el('path', { d: cut([...top, ...bot]) })) + el('g', { 'clip-path': 'url(#lg)' }, shape(`M0 15H${w}V24H0z`, '{low}', { opacity: 0.5 }) + Array.from({ length: 26 }, () => { const x = r.from(4, w - 30), y = r.from(6, 18); return line(flow([[x, y], [x + r.from(8, 14), y + r.from(-1, 1)], [x + r.from(18, 30), y + r.from(-0.8, 0.8)]]), r() < 0.5 ? '{low}' : '{barkhi}', r.from(0.8, 1.6), { opacity: 0.6 }) }).join('')) + line(cut(top.map(([x, y]) => [x, y + 1]), 1, false), '{barkhi}', 1.3, { opacity: 0.9 })
  for (const x of [5.500, w - 5.500]) s += el('ellipse', { cx: x, cy: 12.500, rx: 4.600, ry: 9.400, fill: '{pale}', stroke: '{bark}', 'stroke-width': 1.6 }) + el('ellipse', { cx: x, cy: 12.500, rx: 2.300, ry: 5, fill: 'none', stroke: '{year}', 'stroke-width': 0.9 })
  return { w, h, slice: [50, c, 30, c], body: s }
}
art.park = park()

// ---------------------------------------------------------------- the roof, the stones and the sky
/** Split shingles, each its own width, in rows that overlap from the ridge down. */
function roof() {
  const r = chance('roof'), w = 256, rows = [[34, 50], [21, 38], [9, 25]], list = [], edge = (y) => 25 - ((y - 9) / 41) * 25
  for (const [n, [t, b]] of rows.entries()) for (let x = edge(b); x < w - edge(b) - 2;) { const wide = Math.min(r.from(12, 20), w - edge(b) - x), l = Math.max(x, edge(t)), q = Math.min(x + wide - 1, w - edge(t)), e = b + r.from(-1.800, 1.500); if (w - edge(b) - x - wide < 5) { list.push({ d: cut([[l, t], [w - edge(t), t], [w - edge(b), e], [x, e + r.from(-0.8, 0.8)]]), c: n % 2 ? 2 : 3 }); break } list.push({ d: cut([[l, t], [q, t], [x + wide - 1, e + r.from(-1, 1)], [x + wide * 0.5, e + r.from(0, 1.2)], [x, e + r.from(-1, 1)]]), c: 1 + Math.floor(r() * 4) }); x += wide }
  return { w, h: 54, list, moss: [[38, 47, 15], [150, 34.5, 12], [196, 48, 17], [84, 22.5, 9]].map(([x, y, k]) => cut([[x - k, y + 1], [x - k * 0.7, y - 2.5], [x - k * 0.2, y - 1.5], [x + k * 0.2, y - 3.4], [x + k * 0.8, y - 2], [x + k, y + 1], [x + k * 0.5, y + 2.4], [x - k * 0.4, y + 2]])) }
}
/** Stones round the fire. Each has a face that's lit, and the ring is closed in front. */
function stones(seed, at) { const r = chance(seed); return at.map(([x, y, k]) => { const p = ring(r, x, y, k * 1.25, k * 0.9, 7, 0.1), top = p.filter(([, py]) => py < y + k * 0.1).sort((a, b) => a[0] - b[0]); return { d: cut(p), top: cut([...top, [x + k * 0.75, y - k * 0.08], [x + k * 0.1, y + k * 0.16], [x - k * 0.7, y - k * 0.02]]) } }) }
const fire = { back: stones('back stones', [[34, 139, 9], [53, 132.500, 8], [76, 130, 8.500], [99, 131.500, 8], [120, 137.500, 9]]), front: stones('front stones', [[26, 150, 10], [45, 157, 10.500], [68, 160.500, 10.500], [92, 160, 10], [115, 155.500, 10.500], [132, 147.500, 9]]) }
const stars = (() => { const r = chance('stars'); return [0, 1, 2].map((n) => { let d = ''; for (let i = 0; i < [64, 34, 12][n]; i++) { const x = Math.round(r.from(0, 1600)), y = Math.round(420 * r() ** 1.35); d += `M${x} ${y}h.01` } return d }) })()

// ---------------------------------------------------------------- the name
/** A letter's strokes as whittled sticks: a few flats where it bends, both ends cut at a slant, and light on the side that faces up. */
function stick(r, pts, w, face) {
  const p = pts.map(([x, y]) => [x + r.from(-2, 2), y + r.from(-2, 2)]), n = p.length, unit = (a, b) => { const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; return [(b[0] - a[0]) / l, (b[1] - a[1]) / l] }
  const slants = [r.from(-0.2, 0.2) * w, r.from(-0.2, 0.2) * w], edge = (s) => p.map((q, i) => {
    const a = i ? unit(p[i - 1], q) : unit(q, p[1]), b = i < n - 1 ? unit(q, p[i + 1]) : a, m = [-(a[1] + b[1]), a[0] + b[0]], k = (w / 2) * Math.min(1.45, 2 / Math.max(0.7, m[0] ** 2 + m[1] ** 2)), cut = i === 0 ? slants[0] : i === n - 1 ? slants[1] : 0
    return [q[0] + m[0] * k * s + a[0] * cut * s, q[1] + m[1] * k * s + a[1] * cut * s]
  })
  const l = edge(1), t = edge(-1); face.all.push([...l, ...[...t].reverse()])
  for (let i = 0; i < n - 1; i++) for (const e of [l, t]) { const o = [(e[i][0] + e[i + 1][0]) / 2 - (p[i][0] + p[i + 1][0]) / 2, (e[i][1] + e[i + 1][1]) / 2 - (p[i][1] + p[i + 1][1]) / 2], d = Math.hypot(...o) || 1, up = -(o[0] * 0.6 + o[1] * 0.8) / d; (up > 0.15 ? face.light : up < -0.15 ? face.dark : []).push([p[i], p[i + 1], e[i + 1], e[i]]) }
}
const LETTERS = {
  e: [162, [[32, 98], [146, 90], [136, 50], [104, 26], [66, 27], [35, 56], [25, 98], [37, 138], [70, 160], [108, 159], [144, 136]]],
  c: [152, [[142, 48], [106, 25], [66, 27], [35, 56], [25, 98], [37, 138], [70, 160], [108, 159], [144, 136]]],
  a: [166, [[138, 52], [104, 26], [66, 28], [35, 58], [25, 98], [37, 138], [68, 160], [104, 154], [138, 124]], [[141, 14], [143, 177]]],
  n: [164, [[27, 14], [28, 177]], [[28, 74], [58, 34], [98, 25], [131, 48], [138, 92], [139, 177]]],
  t: [124, [[52, -44], [52, 128], [72, 158], [112, 154]], [[6, 30], [112, 22]]],
}
function named() {
  const r = chance('whittled'), y0 = 156, face = { all: [], light: [], dark: [] }; let x = 302
  for (const c of 'ecant') { const [wide, ...parts] = LETTERS[c]; for (const part of parts) stick(r, part.map(([a, b]) => [x + a, y0 + b]), 37, face); x += wide + 9 }
  const d = (list) => list.map((q) => cut(q, 0)).join(''), paint = (f) => `<path fill="currentColor" d="${d(f.all)}"/><path fill="#fff" opacity=".3" d="${d(f.light)}"/><path fill="#000" opacity=".2" d="${d(f.dark)}"/>`
  const out = [[20, 68], [156, 62], [224, 86], [270, 134], [286, 198], [268, 262], [220, 310], [152, 334], [22, 337]], hole = [[61, 108], [147, 102], [196, 120], [229, 156], [240, 199], [226, 244], [190, 278], [144, 294], [62, 296]], mid = out.map((p, i) => [(p[0] + hole[i][0]) / 2, (p[1] + hole[i][1]) / 2]), frame = { light: [], dark: [] }
  out.forEach((p, i) => { const j = (i + 1) % out.length, q = [(p[0] + out[j][0]) / 2 - 150, (p[1] + out[j][1]) / 2 - 199], up = -(q[0] * 0.6 + q[1] * 0.8); (up > 0 ? frame.light : frame.dark).push([p, out[j], mid[j], mid[i]]); (up > 0 ? frame.dark : frame.light).push([mid[i], mid[j], hole[j], hole[i]]) })
  const bail = { all: [], light: [], dark: [] }; stick(r, [[82, 70], [90, 36], [116, 14], [156, 11], [184, 32], [196, 72]], 19, bail)
  const sky = (() => { const g = chance('tile'), list = [[34, 352, 300], [96, 372, 214], [470, 348, 318], [410, 370, 226], [150, 384, 138], [358, 384, 146], [-6, 360, 250], [520, 362, 260]].map(([a, b, h]) => spruce(g, a, b, h, h * 0.2, { step: 0.075, twigs: 1, full: 0.28, digits: 0 }).d); return list })()
  return { box: [308, 344], wide: x - 4, inside: cut([[56, 103], [148, 97], [199, 116], [233, 153], [245, 199], [230, 247], [193, 282], [146, 299], [57, 301]], 0), wave: { high: 9, long: 210 },
    back: `<radialGradient id="{id}lamp"><stop stop-color="var(--pour)" stop-opacity=".5"/><stop offset=".55" stop-color="var(--pour)" stop-opacity=".18"/><stop offset="1" stop-color="var(--pour)" stop-opacity="0"/></radialGradient><circle cx="150" cy="210" r="205" fill="url(#{id}lamp)"/><path fill="#1c110a" opacity=".55" d="${cut(hole, 0)}"/>`,
    front: `${paint(bail)}<path fill="currentColor" fill-rule="evenodd" d="${cut(out, 0)}${cut(hole, 0)}"/><path fill="#fff" opacity=".3" d="${d(frame.light)}"/><path fill="#000" opacity=".2" d="${d(frame.dark)}"/><path fill="none" stroke="#fff" stroke-width="13" stroke-linecap="round" opacity=".45" d="M86 252V158"/>`,
    letters: paint(face),
    tile: `<linearGradient id="{id}sky" x2="0" y2="1"><stop stop-color="#0c1820"/><stop offset=".55" stop-color="#1d3a41"/><stop offset=".8" stop-color="#4d4133"/></linearGradient><radialGradient id="{id}fire" cx=".5" cy=".86" r=".62"><stop stop-color="#ffb15c"/><stop offset=".35" stop-color="#f07f32" stop-opacity=".62"/><stop offset="1" stop-color="#e0602a" stop-opacity="0"/></radialGradient><rect width="512" height="512" fill="url(#{id}sky)"/><path stroke="#e6ecf2" stroke-width="5" stroke-linecap="round" d="M70 66h.1M168 42h.1M300 74h.1M398 40h.1M452 104h.1M232 112h.1"/><path fill="#16303a" d="M0 330L90 286 180 318 280 270 380 312 512 276V512H0z"/><path fill="#10232a" d="${sky.slice(4, 6).join('')}"/><path fill="#0b191e" d="${sky.filter((_, i) => i < 4 || i > 5).join('')}"/><path fill="#0a1512" d="M0 372C130 352 380 352 512 372V512H0z"/><rect width="512" height="512" fill="url(#{id}fire)"/>` }
}
writeFileSync('src/look/worlds/campfire.logo.ts', `import type { LogoArt } from '../logo'
// Letters whittled from sticks. The D is a lantern with its handle up, and its light is the liquid. Drawn by scripts/worlds/campfire.mjs.
export default ${JSON.stringify(named())} satisfies LogoArt
`)

const out = { W, H, woods, art, roof: roof(), fire, stars }
writeFileSync('src/look/worlds/campfire.json', JSON.stringify(out))
console.log('art', Object.keys(art).length, (JSON.stringify(art).length / 1024).toFixed(0), 'KB, all', (JSON.stringify(out).length / 1024).toFixed(0), 'KB')
