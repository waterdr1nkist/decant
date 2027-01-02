// Draws what Northern Lights is made of: the hills and the spruces under snow, a cabin with its light on, the bank of snow
// with the blocks of ice in it, and the small things made of ice and snow on the page. Writes src/look/worlds/polar.json and polar.art.css.
// Run it with: node scripts/worlds/polar.mjs
// The icons, the logo and the sounds have scripts of their own beside this one, and the frost is grown by polar.frost.ts when the style is put on.
import { writeFileSync } from 'node:fs'
import { chance, smooth, straight } from './pen.mjs'

const TAU = Math.PI * 2
/** Closed shapes with straight sides, one after another in one path. */
const sides = (shapes, digits = 1) => shapes.filter((s) => s.length > 2).map((s) => straight(s, true, digits)).join('')
const mix = (a, b, k) => [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
/** A line broken into shorter ones that stray from it, less and less: how rock breaks. */
function jagged(a, b, r, rough, least) {
  const l = Math.hypot(b[0] - a[0], b[1] - a[1])
  if (l < least) return [a, b]
  const m = mix(a, b, r.from(0.36, 0.64)), off = r.from(-rough, rough) * l, mid = [m[0] - ((b[1] - a[1]) / l) * off, m[1] + ((b[0] - a[0]) / l) * off]
  return [...jagged(a, mid, r, rough, least), ...jagged(mid, b, r, rough, least).slice(1)]
}

// ---------------------------------------------------------------- hills

/** One mountain: steep at the top and easing out below. It has a side that's lit and one in the shade, and they meet along a spine that zigzags down.
    The low sun stands between two of them, so those to the right of it are `turned` and lit from the left. */
function mountain([x, y], west, east, floor, seed, { ribs = 2, streaks = 5, turned = false } = {}) {
  const r = chance(seed), high = floor - y, [left, right] = turned ? [east, west] : [west, east], cut = (shapes) => sides(turned ? shapes.map((s) => s.map(([a, b]) => [2 * x - a, b])) : shapes)
  const slope = (way, half) => { const out = [[x, y]]; for (let t = 0, n = 0; t < 1; n++) { t = Math.min(1, t + r.from(0.045, 0.12)); out.push([x + way * half * t, t < 1 ? floor - high * (1 - t) ** 1.3 + (n % 2 ? 1 : -0.7) * r.from(0.004, 0.032) * high : floor]) } return out }
  const l = slope(-1, left), q = slope(1, right), spine = [[x, y]], lean = r.from(-0.3, 0.02) * left, n = Math.max(4, Math.round(high / 30))
  for (let k = 1; k <= n; k++) { const t = k / n; spine.push([x + lean * t + (k < n ? (k % 2 ? 1 : -1) * r.from(0.03, 0.085) * high * (0.35 + t) : 0), y + high * t]) }
  const at = (pts, t) => pts[Math.min(pts.length - 1, Math.round(t * (pts.length - 1)))]
  const rock = [], gleam = []
  // Ribs stand out from each side: a wide face of the other light, with a sharp top.
  for (let k = 0; k < ribs; k++) {
    const t = (k + 0.5 + r.from(-0.16, 0.16)) / (ribs + 0.5) * 0.7, a = at(q, t), down = (floor - a[1]), w = right * r.from(0.1, 0.17)
    rock.push([a, [a[0] + w * 0.2, a[1] + down * 0.3], [a[0] - w * 0.15, a[1] + down * 0.52], [a[0] + w * 0.5, a[1] + down * 0.98], [a[0] + w * 1.5, a[1] + down * 0.98], [a[0] + w * 0.78, a[1] + down * 0.42]])
    const c = at(l, t * 0.9), dc = floor - c[1], v = left * r.from(0.1, 0.16)
    gleam.push([c, [c[0] + v * 0.5, c[1] + dc * 0.26], [c[0] + v * 0.2, c[1] + dc * 0.5], [c[0] + v * 0.62, c[1] + dc * 0.84], [c[0] - v * 0.3, c[1] + dc * 0.62], [c[0] - v * 0.34, c[1] + dc * 0.3]])
  }
  // Gullies are slivers, where the snow has slid away or stayed behind.
  for (let k = 0; k < streaks; k++) {
    const t = 0.05 + (k / streaks) * 0.42, a = at(q, t), long = high * r.from(0.1, 0.22), e = r.from(0.02, 0.5)
    rock.push([[a[0] - 3, a[1] + 4], [a[0] + long * e * 0.6 + 4, a[1] + long * 0.55], [a[0] + long * e * 0.8, a[1] + long], [a[0] + long * e * 0.2 - 3, a[1] + long * 0.5]])
  }
  return { all: cut([[...l.slice().reverse(), ...q.slice(1)]]), lit: cut([[...q, ...spine.slice(1).reverse()]]), rock: cut(rock), gleam: cut(gleam) }
}

// ---------------------------------------------------------------- spruces

/** One spruce, standing on 0, 0. Every tier is a drooping skirt of needles with snow lying on it, and the side away from the light is bluer. */
function spruce(seed, high, wide, tiers) {
  const r = chance(seed), dark = [], snow = [], shade = []
  dark.push([[-wide * 0.045, 2], [-wide * 0.035, -high * 0.14], [wide * 0.035, -high * 0.14], [wide * 0.045, 2]])
  for (let i = tiers - 1; i >= 0; i--) {
    const k = (i + 1) / tiers, top = -high + high * 0.93 * (i / tiers) ** 1.12, step = (high * 0.93) / tiers, w = (wide / 2) * (0.13 + 0.87 * k ** 0.86), deep = step * (0.92 + 0.55 * k), lw = w * r.from(0.88, 1.08), rw = w * r.from(0.88, 1.08), droop = step * (0.3 + 0.34 * k)
    const teeth = Math.max(2, Math.round(2 + k * 3)), low = []
    // Along the bottom from the right tip to the left: notches between the tips of the branches.
    for (let t = 0; t <= teeth; t++) { const x = rw + (-lw - rw) * (t / teeth), out = Math.abs(x) / w; low.push([x * (t && t < teeth ? r.from(0.92, 1.04) : 1), top + deep + droop * out ** 1.5 + r.from(-0.06, 0.06) * step]); if (t < teeth) { const n = rw + (-lw - rw) * ((t + r.from(0.4, 0.6)) / teeth); low.push([n, top + deep * r.from(0.74, 0.84) + droop * 0.5 * (Math.abs(n) / w)]) } }
    const peak = [r.from(-0.02, 0.02) * w, i ? top - step * 0.16 : -high]
    dark.push([peak, ...low])
    // The snow stops short of the tips, and what hangs under it stays dark.
    const lie = (side, reach, k2) => { const sw = side > 0 ? rw : lw, edge = []; for (let t = 0; t <= 3; t++) { const x = side * sw * reach * (1 - t / 3), y = top + deep * (0.86 - 0.16 * (t % 2)) * k2 + droop * 0.92 * (Math.abs(x) / w) ** 1.4; edge.push([x + (t && t < 3 ? r.from(-0.05, 0.05) * sw : 0), y]) } return edge }
    snow.push([peak, ...lie(1, 0.9, 0.84), ...lie(-1, 0.9, 0.84).reverse().slice(1)])
    shade.push([peak, [0, top + deep * 0.66], ...lie(-1, 0.9, 0.84).reverse().slice(1)])
  }
  return { dark: sides(dark), snow: sides(snow), shade: sides(shade) }
}
/** A far-off row of them: no more than dark points with a little white on. */
function wood(from, to, ground, seed, [lo, hi], gap) {
  const r = chance(seed), dark = [], snow = []
  for (let x = from; x < to; x += gap * r.from(0.5, 1.5)) {
    const h = r.from(lo, hi), w = h * r.from(0.2, 0.28), y = ground(x), n = 3, left = [], right = []
    for (let i = 1; i <= n; i++) { const k = i / n; left.push([x - w * k, y - h * (1 - k) * 0.96], [x - w * k * 0.56, y - h * (1 - k) * 0.96 - h * 0.03]); right.push([x + w * k, y - h * (1 - k) * 0.96], [x + w * k * 0.56, y - h * (1 - k) * 0.96 - h * 0.03]) }
    dark.push([[x, y - h * 1.05], ...right, [x + w * 0.3, y + 3], [x - w * 0.3, y + 3], ...left.reverse()])
    if (r() < 0.8) snow.push([[x, y - h * 1.05], [x + w * 0.34, y - h * 0.66], [x + w * 0.1, y - h * 0.72], [x - w * 0.1, y - h * 0.66]], [[x + w * 0.1, y - h * 0.62], [x + w * 0.68, y - h * 0.33], [x + w * 0.24, y - h * 0.4]])
  }
  return { dark: sides(dark), snow: sides(snow) }
}

// ---------------------------------------------------------------- a cabin

/** Seen from the corner, with one window lit. 0, 0 is the near corner of its floor. */
const cabin = {
  gable: 'M0 1L0-17-14-31-28-16-28 0z', wall: 'M0 1V-17L38-16V0z', logs: 'M0-13L38-12.300M0-8.600L38-8M0-4.300L38-3.800M-28-12L0-12.800M-28-7.800L0-8.500M-28-3.800L0-4.200',
  door: 'M-18 .5v-11l8-.3v11.600z', pane: 'M12-13h13v8.400h-13z', cross: 'M18.500-13v8.400M12-8.800h13', stack: 'M20-27v-17h8v19z',
  roof: 'M-15-36L24-36.500 27-35 46-15 44-10 35-10.500 30-11.500 22-10.300 12-11.300 5-10.200-1-12-13-29-27-12.500-32-13-33-17z', under: 'M44-10l-9-.5-5-1-8 1.200-10-1-7 1.100L-1-12l-2.500-4 9.500-.8 12 .4 14-.6 12 1.600z', hat: 'M18.500-43.500l1-4 4.500-1.500 5 1 .7 4.200z', light: 'M9 3L28 3 44 17-4 17z',
}

// ---------------------------------------------------------------- the whole view, 1600 wide with the snow at the bottom

const W = 1600, FLOOR = 330
const field = (x) => FLOOR + 6 * Math.sin(x / 190) + 5 * Math.sin(x / 83 + 1) - 16 * Math.exp(-(((x - 1180) / 150) ** 2))
const near = (x) => 392 + 12 * Math.sin(x / 260 + 2) + 5 * Math.sin(x / 91)
const along = (f, step = 20) => Array.from({ length: Math.ceil(W / step) + 1 }, (_, i) => [i * step, f(i * step)])
const view = {
  // Painted from the back to the front: the far ones in haze, then the two that the view is about, then the ones at their feet.
  far: [[70, 176, 190, 210], [330, 150, 220, 190], [610, 128, 210, 230], [830, 168, 170, 180], [1010, 120, 210, 220], [1530, 140, 230, 200]].map(([x, y, l, r], i) => mountain([x, y], l, r, FLOOR + 6, `far ${i}`, { ribs: 0, streaks: 2, turned: x > 1200 })),
  hills: [[1322, 22, 330, 300], [196, 84, 270, 300], [760, 150, 230, 200], [1060, 176, 190, 210], [470, 196, 190, 190], [1560, 190, 200, 180], [-10, 214, 150, 180]].map(([x, y, l, r], i) => mountain([x, y], l, r, FLOOR + 10, `hill ${i}`, { ribs: i < 2 ? 3 : 1, streaks: i < 2 ? 6 : 3, turned: x > 1200 })),
  field: smooth([...along(field), [W, 460], [0, 460]].map((p, i, a) => (i > a.length - 3 ? p : p)), false, 1) + `L${W} 470L0 470z`,
  slope: smooth(along(near), false, 1) + `L${W} 620L0 620z`,
  woods: wood(-10, 1610, (x) => field(x) + 4, 'woods', [16, 38], 15),
  edge: wood(-10, 520, (x) => near(x) + 5, 'edge left', [34, 74], 32),
  brink: wood(1260, 1610, (x) => near(x) + 5, 'edge right', [34, 78], 30),
}

// ---------------------------------------------------------------- ice
// These are pictures with {names} where their colours go: see ink.ts. Everything cut from ice has the light from the top left.

const R = (v) => Math.round(v * 10) / 10
const pts = (p) => p.map(([x, y]) => `${R(x)},${R(y)}`).join(' ')
const poly = (p, fill, alpha = 1, more = '') => `<polygon points="${pts(p)}" fill="${fill}"${alpha < 1 ? ` fill-opacity="${R(alpha * 10) / 10}"` : ''}${more}/>`
const line = (p, stroke, width, alpha = 1, more = '') => `<polyline points="${pts(p)}" fill="none" stroke="${stroke}" stroke-width="${width}"${alpha < 1 ? ` stroke-opacity="${R(alpha * 10) / 10}"` : ''}${more}/>`
const middle = (p) => [p.reduce((t, q) => t + q[0], 0) / p.length, p.reduce((t, q) => t + q[1], 0) / p.length]
/** The outline round a set of points. */
function hull(points) {
  const p = points.slice().sort((a, b) => a[0] - b[0] || a[1] - b[1]), turn = (o, a, b) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
  const half = (list) => { const h = []; for (const q of list) { while (h.length > 1 && turn(h.at(-2), h.at(-1), q) <= 0) h.pop(); h.push(q) } return h.slice(0, -1) }
  return [...half(p), ...half(p.reverse())]
}
/** A crack deep in the ice: a line that breaks as it goes, a branch or two, and the plane it opened, which only catches a little light. */
function crack(seed, from, to, { width = 0.7, alpha = 0.6, branches = 1, plane = 0.13 } = {}) {
  const r = chance(seed), main = jagged(from, to, r, 0.16, 7), l = Math.hypot(to[0] - from[0], to[1] - from[1]), side = r.sign(), n = [-(to[1] - from[1]) / l * side, (to[0] - from[0]) / l * side], out = []
  out.push(poly([...main, ...main.slice(1, -1).reverse().map((p, i, q) => { const k = Math.sin(((i + 1) / (q.length + 1)) * Math.PI) * l * 0.15; return [p[0] + n[0] * k, p[1] + n[1] * k] })], '{edge}', plane))
  out.push(line(main, '{edge}', width, alpha))
  for (let i = 0; i < branches; i++) { const p = main[Math.round((main.length - 1) * r.from(0.3, 0.75))], e = l * r.from(0.22, 0.4), a = Math.atan2(to[1] - from[1], to[0] - from[0]) + side * r.from(0.5, 1); out.push(line(jagged(p, [p[0] + Math.cos(a) * e, p[1] + Math.sin(a) * e], r, 0.18, 5), '{edge}', R(width * 0.75), alpha * 0.8)) }
  return out.join('')
}
/** Snow that has settled on something, from a to b: thick in the middle, broken off at the ends, with a fold where it hangs over the edge. */
function heap(seed, a, b, high, { lap = 0.5, step = 7 } = {}) {
  const r = chance(seed), n = Math.max(4, Math.round(Math.hypot(b[0] - a[0], b[1] - a[1]) / step)), top = [], low = [], fold = []
  for (let i = 0; i <= n; i++) {
    const t = i / n, p = mix(a, b, t), full = Math.sin(Math.PI * Math.min(1, Math.max(0, 0.11 + t * 0.78))) ** 0.55
    top.push([p[0], p[1] - high * full * r.from(0.86, 1.05)])
    low.push([p[0] + (i && i < n ? r.from(-1.5, 1.5) : 0), p[1] + high * lap * (i && i < n ? (i % 2 ? r.from(0.55, 1) : r.from(0.05, 0.4)) : -0.1)])
    fold.push([p[0], p[1] - high * 0.1 * full + high * lap * 0.16])
  }
  return poly([...top, ...low.slice().reverse()], '{cap}') + poly([...fold, ...low.slice().reverse()], '{under}') + line(top, '{crest}', 0.9, 0.95)
}
/** The snow round the foot of something that stands in it, in front of where it goes in. With a lantern behind it, it's lit and thawing. */
function bury(seed, from, to, ground, high, warm) {
  const r = chance(seed), top = [], k = Math.max(6, Math.round((to - from) / 8))
  for (let i = 0; i <= k; i++) { const t = i / k; top.push([from - 3 + (to - from + 6) * t, ground - high * (0.36 + 0.64 * Math.abs(t * 2 - 1) ** 1.7) * r.from(0.84, 1.12)]) }
  const x0 = top[0][0], x1 = top.at(-1)[0]
  return poly([...top, [x1 - 1, ground + 3], [x1 - 9, ground + 6], [x0 + 9, ground + 6], [x0 + 1, ground + 3]], warm ? '{thaw}' : '{snow}') + line(top, warm ? '{lit}' : '{crest}', warm ? 1.1 : 0.8, warm ? 0.95 : 0.7)
}
const FLAME = (x, y, k = 1) => `<path transform="translate(${R(x)} ${R(y)}) scale(${k})" d="M0 1C-3.200 1-3.800-2.400-2.200-4.600-1.200-6-.4-7.400 0-10.500 .8-7.600 2.200-6.200 2.800-4.400 3.700-1.800 2.800 1 0 1z" fill="#fffdf2" fill-opacity=".96"/>`

/** A block of clear ice. `front` is its face, clockwise from the top left, and `back` how far off its other end is. What's behind shows through it.
    Given back twice: as it stands in the cold, and with a lantern lit inside. */
function block(seed, w, h, front, back, { cracks = [], foot = 7, taper = 0.95 } = {}) {
  const c = middle(front), rear = front.map(([x, y]) => [c[0] + (x - c[0]) * taper + back[0], c[1] + (y - c[1]) * taper + back[1]]), n = front.length
  const faces = front.map((p, i) => { const q = front[(i + 1) % n], out = [q[1] - p[1], p[0] - q[0]], l = Math.hypot(...out); return { at: [p, q, rear[(i + 1) % n], rear[i]], seen: (out[0] * back[0] + out[1] * back[1]) / l, up: -out[1] / l, left: -out[0] / l } })
  const all = hull([...front, ...rear]), ys = front.map((p) => p[1]), xs = front.map((p) => p[0]), top = Math.min(...ys), floor = Math.max(...ys)
  const draw = (warm) => {
    const r = chance(seed), d = []
    d.push(warm
      ? `<defs><radialGradient id="a" gradientUnits="userSpaceOnUse" cx="${R(c[0])}" cy="${R(floor - 9)}" r="${R((floor - top) * 0.98)}"><stop stop-color="{lit}"/><stop offset=".4" stop-color="{glow}"/><stop offset=".66" stop-color="{glow}"/><stop offset="1.1" stop-color="{ember}"/></radialGradient><linearGradient id="b" x1="0" y1="0" x2="1" y2=".3"><stop stop-color="{lit}"/><stop offset="1" stop-color="{glow}"/></linearGradient></defs>`
      : '<defs><linearGradient id="a" x1="0" y1="0" x2=".35" y2="1"><stop stop-color="{edge}" stop-opacity=".34"/><stop offset=".42" stop-color="{ice}" stop-opacity=".16"/><stop offset="1" stop-color="{deep}" stop-opacity=".46"/></linearGradient><linearGradient id="b" x1="0" y1="0" x2="1" y2=".3"><stop stop-color="{edge}" stop-opacity=".95"/><stop offset="1" stop-color="{ice}" stop-opacity=".8"/></linearGradient></defs>')
    d.push(warm ? poly(all, 'url(#a)') : poly(all, '{ice}', 0.5))
    // The sides that are turned away are only seen through the front.
    for (const f of faces) if (f.seen <= 0) d.push(warm ? poly(f.at, f.left > 0.4 ? '{lit}' : '{ember}', f.left > 0.4 ? 0.34 : 0.4) : poly(f.at, f.left > 0.4 ? '{edge}' : '{deep}', f.left > 0.4 ? 0.16 : 0.28))
    d.push(line([...rear, rear[0]], warm ? '{lit}' : '{edge}', 0.7, warm ? 0.6 : 0.3)); for (const f of faces) if (f.seen <= 0) d.push(line([f.at[0], f.at[3]], warm ? '{lit}' : '{edge}', 0.7, warm ? 0.6 : 0.3))
    if (!warm) d.push(poly(front, 'url(#a)'))
    for (const [i, k] of cracks.entries()) d.push(crack(`${seed} crack ${i}`, k[0], k[1], warm ? { ...k[2], alpha: 0.8, plane: 0.2 } : k[2]).replaceAll('{edge}', warm ? '{lit}' : '{edge}'))
    // Air that froze on its way up, in fine threads.
    const [x0, x1, y1] = [Math.min(...xs) + 7, Math.max(...xs) - 7, floor - foot - 2]
    for (let i = 0; i < 9; i++) { const x = r.from(x0, x1), y = y1 - r() ** 1.6 * 20, l = r.from(0.8, 3.4); d.push(`<path d="M${R(x)} ${R(y)}v-${R(l)}" stroke="${warm ? '{lit}' : '{edge}'}" stroke-width="${R(r.from(0.6, 1.1))}" stroke-opacity="${warm ? 0.7 : 0.4}" stroke-linecap="round"/>`) }
    if (warm) d.push(FLAME(c[0], floor - 2.5, 1.15))
    for (const f of faces) if (f.seen > 0) d.push(f.up > 0.5 ? poly(f.at, 'url(#b)') : warm ? poly(f.at, f.left < 0 ? '{ember}' : '{glow}', 0.85) : poly(f.at, f.left < 0 ? '{deep}' : '{ice}', 0.72))
    // Cut edges: bright along the top and the left, and a fine dark one where the light leaves.
    for (const f of faces) { const lit = f.up > 0.35 || f.left > 0.35; d.push(line([f.at[0], f.at[1]], warm ? (lit ? '#fff' : '{lit}') : lit ? '{edge}' : '{deep}', lit ? 1.5 : 1, lit ? 0.95 : warm ? 0.5 : 0.55, ' stroke-linecap="round"')) }
    d.push(line([...all, all[0]], warm ? '{lit}' : '{edge}', 0.8, warm ? 0.8 : 0.55))
    return d.join('')
  }
  const tops = faces.filter((f) => f.seen > 0 && f.up > 0.5).flatMap((f) => [mix(f.at[0], f.at[3], 0.4), mix(f.at[1], f.at[2], 0.4)])
  return { w, h, ground: floor, c: [(Math.min(...xs) + Math.max(...xs)) / 2, (top + floor - foot) / 2 + 1], cold: draw(false), warm: draw(true), ...Object.fromEntries([['foot', false], ['thaw', true]].map(([k, warm]) => [k, bury(`${seed} foot`, Math.min(...all.map((p) => p[0])), Math.max(...all.map((p) => p[0])), floor, foot, warm)])), from: tops.reduce((a, c) => (c[0] < a[0] ? c : a)), to: tops.reduce((a, c) => (c[0] > a[0] ? c : a)) }
}
const blocks = {
  sturdy: block('sturdy', 56, 68, [[6, 15], [45, 14], [48, 18], [47, 62], [7, 62], [4, 58]], [5, -8], { cracks: [[[10, 20], [24, 46], { branches: 2 }]] }),
  tall: block('tall', 56, 68, [[10, 11], [43, 8], [47, 11], [46, 62], [9, 62]], [-4, -7], { cracks: [[[44, 18], [31, 48], { alpha: 0.5 }]] }),
  chipped: block('chipped', 56, 68, [[5, 18], [35, 17], [48, 25], [48, 62], [6, 62]], [4, -8], { cracks: [[[38, 22], [20, 40], { branches: 2, alpha: 0.55 }]] }),
  leaning: block('leaning', 56, 68, [[7, 12], [43, 15], [49, 62], [5, 62]], [5, -7], { cracks: [[[9, 52], [28, 24], { alpha: 0.5 }]] }),
  squat: block('squat', 56, 68, [[7, 22], [12, 18], [47, 19], [50, 62], [5, 62]], [-5, -8], { cracks: [[[14, 20], [36, 46], { alpha: 0.5, branches: 2 }]] }),
  split: block('split', 56, 68, [[8, 14], [46, 12], [49, 62], [6, 62], [5, 30]], [-4, -8], { cracks: [[[30, 12], [24, 58], { alpha: 0.7, plane: 0.2, branches: 2 }]] }),
  cut: block('cut', 56, 68, [[6, 24], [16, 15], [46, 16], [47, 62], [7, 62]], [5, -7], { cracks: [[[45, 50], [24, 28], { alpha: 0.5 }]] }),
}

// ---------------------------------------------------------------- an igloo and a lantern

/** Rings of blocks that get smaller towards the top, seen a little from above. Light finds its way out between them. */
function igloo(warm) {
  const r = chance('igloo'), cx = 43, ground = 63, wide = 34, high = 47, d = [], rings = [0, 0.235, 0.47, 0.7, 0.9], tip = 0.34
  const at = (e, a) => [cx + wide * Math.cos(e) * Math.sin(a), ground - 4 - high * Math.sin(e) + Math.cos(e) * Math.cos(a) * 5]
  const outline = []; for (let i = 0; i <= 18; i++) { const e = (i / 18) * Math.PI; outline.push([cx - wide * Math.cos(e), ground - 1 - (high + 1) * Math.sin(e)]) }
  d.push(poly(outline, warm ? '{glow}' : '{groove}'))
  rings.slice(0, -1).forEach((e0, i) => {
    const e1 = rings[i + 1], n = [9, 8, 6, 5][i], turn = i % 2 ? 0.5 : 0, E = (v) => v * Math.PI / 2
    for (let k = -1; k <= n; k++) {
      const gap = 0.034, a0 = -Math.PI / 2 + ((k + turn) / n) * Math.PI + gap, a1 = -Math.PI / 2 + ((k + 1 + turn) / n) * Math.PI - gap, c0 = Math.max(-Math.PI / 2, a0), c1 = Math.min(Math.PI / 2, a1)
      if (c1 - c0 < 0.07) continue
      const am = (c0 + c1) / 2, y0 = e0 + 0.016, y1 = e1 - 0.016, face = [at(E(y0), c0), at(E(y1), c0), at(E(y1), am), at(E(y1), c1), at(E(y0), c1), at(E(y0), am)]
      // The light comes from the left and above, and each block is a flat of its own.
      const lit = -Math.sin(am) * 0.5 + e0 * 0.62 + r.from(-0.1, 0.1)
      d.push(poly(face, lit > 0.34 ? '{cap}' : lit > -0.02 ? '{wall}' : '{under}'))
    }
  })
  const crown = []; for (let i = 0; i <= 10; i++) { const a = -Math.PI / 2 + (i / 10) * Math.PI; crown.push(at(0.905 * Math.PI / 2, a)) } d.push(poly([...crown, [cx, ground - 5 - high]], '{cap}'))
  // The way in: an arch of its own, standing out in front.
  const arch = (w, h, x = 38) => { const p = [[x - w / 2, ground + 2]]; for (let i = 0; i <= 8; i++) { const a = Math.PI - (i / 8) * Math.PI; p.push([x + Math.cos(a) * w / 2, ground - h + w * 0.46 - Math.sin(a) * w * 0.46]) } p.push([x + w / 2, ground + 2]); return p }
  const outer = arch(41, 39), inner = arch(30, 32)
  d.push(poly(arch(41, 39, 42), '{under}'), poly(outer, '{wall}'))
  for (let i = 1; i < outer.length - 2; i++) { const q = [outer[i], outer[i + 1], inner[i + 1], inner[i]]; if (i % 2) d.push(poly(q, i < 5 ? '{cap}' : '{under}', i < 5 ? 1 : 0.6)) }
  d.push(line(outer.slice(1, -1), '{crest}', 0.9, 0.9))
  for (let i = 1; i < outer.length - 1; i++) d.push(line([outer[i], inner[i]], '{groove}', 0.8, 0.6))
  d.push(warm ? `<defs><radialGradient id="a" gradientUnits="userSpaceOnUse" cx="38" cy="58" r="36"><stop stop-color="{lit}"/><stop offset=".42" stop-color="{glow}"/><stop offset="1" stop-color="{glow}"/></radialGradient></defs>` + poly(inner, 'url(#a)') : poly(inner, '{door}') + poly(inner.map(([x, y]) => [38 + (x - 38) * 0.72, ground + 2 + (y - ground - 2) * 0.72]), '{glow}', 0.16))
  d.push(line(inner.slice(1, -1), warm ? '{lit}' : '{groove}', 0.9, 0.9))
  // A lamp in the window.
  d.push(poly([[62.5, 41], [68, 42.5], [68.6, 49.5], [63, 48.6]], '{groove}'), poly([[63.3, 42], [67.3, 43.2], [67.800, 48.6], [63.8, 47.800]], warm ? '{lit}' : '{glow}'), line([[65.4, 42.4], [65.9, 48.4]], '{groove}', 0.8))
  return d.join('')
}
/** A lantern of ice: eight sides, a thick rim at the bottom and the top, and a hat of snow with a handle through it. */
function lantern(warm) {
  const d = [], [x0, x1, x2, x3] = [9, 19, 45, 55], [t, b] = [20, 58], dip = 3.4, side = (xa, xb, ya, yb, da, db) => [[xa, ya + da], [xb, ya + db], [xb, yb + db], [xa, yb + da]]
  const pane = warm ? 'url(#a)' : '{ice}'
  d.push(warm ? `<defs><radialGradient id="a" gradientUnits="userSpaceOnUse" cx="32" cy="53" r="42"><stop stop-color="{lit}"/><stop offset=".36" stop-color="{glow}"/><stop offset=".84" stop-color="{glow}"/><stop offset="1" stop-color="{ember}"/></radialGradient></defs>` : `<defs><radialGradient id="a" gradientUnits="userSpaceOnUse" cx="32" cy="60" r="30"><stop stop-color="{glow}" stop-opacity=".62"/><stop offset=".5" stop-color="{glow}" stop-opacity=".22"/><stop offset="1" stop-color="{glow}" stop-opacity="0"/></radialGradient><linearGradient id="b" x1="0" y1="0" x2=".3" y2="1"><stop stop-color="{edge}" stop-opacity=".34"/><stop offset=".5" stop-color="{ice}" stop-opacity=".12"/><stop offset="1" stop-color="{deep}" stop-opacity=".5"/></linearGradient></defs>`)
  const body = [[x0, t], [x1, t + dip], [x2, t + dip], [x3, t], [x3, b], [x2, b + dip], [x1, b + dip], [x0, b]]
  d.push(poly(body, pane, warm ? 1 : 0.55))
  // The far sides, through the near ones.
  for (const x of [22, 42]) d.push(line([[x, t - 2], [x, b - 3]], warm ? '{lit}' : '{edge}', 0.7, warm ? 0.55 : 0.28)); d.push(line([[x0, b], [22, b - 3], [42, b - 3], [x3, b]], warm ? '{lit}' : '{edge}', 0.7, warm ? 0.5 : 0.3))
  if (!warm) d.push(poly(body, 'url(#b)'), poly(body, 'url(#a)'))
  d.push(poly(side(x0, x1, t, b, 0, dip), warm ? '{lit}' : '{edge}', warm ? 0.3 : 0.2), poly(side(x2, x3, t, b, dip, 0), warm ? '{ember}' : '{deep}', warm ? 0.5 : 0.5))
  d.push(crack('lantern', [43, 28], [35, 47], { alpha: warm ? 0.8 : 0.5 }).replaceAll('{edge}', warm ? '{lit}' : '{edge}'), crack('lantern 2', [11, 50], [17, 32], { alpha: 0.5, branches: 0 }).replaceAll('{edge}', warm ? '{lit}' : '{edge}'))
  d.push(FLAME(32, b + 1, warm ? 1.3 : 0.9).replace('#fffdf2', warm ? '#fffdf2' : '{lit}'))
  d.push(line([[x1, t + dip], [x1, b + dip]], warm ? '#fff' : '{edge}', 1.3, 0.9), line([[x0, t], [x0, b]], warm ? '#fff' : '{edge}', 1.2, 0.85), line([[x2, t + dip], [x2, b + dip]], warm ? '{lit}' : '{edge}', 0.9, 0.55), line([[x3, t], [x3, b]], '{deep}', 0.9, 0.6))
  const rim = (y, k, out) => { const e = 3; d.push(poly([[x0 - out, y], [x1 - 1, y + dip], [x2 + 1, y + dip], [x3 + out, y], [x3 + out, y + k], [x2 + 1, y + dip + k], [x1 - 1, y + dip + k], [x0 - out, y + k]], warm ? '{glow}' : '{ice}'), poly([[x1 - 1, y + dip], [x2 + 1, y + dip], [x2 + 1, y + dip + k], [x1 - 1, y + dip + k]], '{edge}', warm ? 0.34 : 0.3), poly([[x2 + 1, y + dip], [x3 + out, y], [x3 + out, y + k], [x2 + 1, y + dip + k]], '{deep}', 0.45), line([[x0 - out, y], [x1 - 1, y + dip], [x2 + 1, y + dip], [x3 + out, y]], '{edge}', 1.1, 0.95)) }
  rim(b - 1, 5, 2); rim(t - 4, 5, 2)
  d.push(poly([[x0 - 2, t - 4], [x1 - 1, t - 4 + dip], [x2 + 1, t - 4 + dip], [x3 + 2, t - 4], [44, t - 8], [20, t - 8]], '{edge}', 0.7))
  d.push('<path d="M17 15C17-1 47-1 47 15" fill="none" stroke="{metal}" stroke-width="1.6"/>')
  return d.join('')
}

// ---------------------------------------------------------------- the bank

/** Snow carved by the wind: a line of low drifts with sharp crests, and a flat below each that turns away from the light. It joins up with itself. */
function bank(seed, wide, base, high, steps, tall, { lit = '{rise}', dim = '{fall}' } = {}) {
  const r = chance(seed), p = []
  let x = 0
  const gaps = Array.from({ length: steps }, () => r.from(0.55, 1.5)), all = gaps.reduce((a, b) => a + b, 0)
  gaps.forEach((g, i) => { p.push([x, base - (i % 2 ? r.from(0.62, 1) : r.from(0, 0.34)) * high]); x += (g / all) * wide })
  const q = [...p, [wide, p[0][1]]], d = [poly([...q, [wide, tall], [0, tall]], '{snow}')]
  q.slice(0, -1).forEach((a, i) => {
    const b = q[i + 1], up = b[1] < a[1], l = b[0] - a[0], drop = Math.abs(b[1] - a[1])
    // The near side of each drift is a long thin flat, lit on its way up and shaded on its way down.
    d.push(poly(up ? [a, b, [b[0] + l * 0.16, b[1] + drop * 1.1 + 7], [a[0] + l * 0.38, a[1] + 5]] : [a, b, [a[0] + l * 0.72, b[1] + 6], [a[0] + l * 0.18, a[1] + drop * 1.25 + 8]], up ? lit : dim, up ? 0.75 : 0.85))
  })
  for (let i = 0; i < steps * 1.3; i++) { const X = r.from(20, wide - 90), Y = base + 12 + r() ** 1.3 * (tall - base - 20), l = r.from(26, 84); d.push(poly([[X, Y], [X + l * 0.34, Y - r.from(1, 2.4)], [X + l, Y + r.from(-0.6, 1)], [X + l * 0.5, Y + r.from(1.4, 3)]], r() < 0.5 ? lit : dim, 0.5)) }
  d.push(line(q, '{crest}', 1.1, 0.8))
  return d.join('')
}

// ---------------------------------------------------------------- small things

/** Frost that has crept in from the edges of something, as a frame cut in nine. */
function rime(w, h, deep, seed) {
  const r = chance(seed), d = [], needle = (x, y, a, l, t) => { const nx = -Math.sin(a) * t / 2, ny = Math.cos(a) * t / 2; d.push(`M${R(x + nx)} ${R(y + ny)}L${R(x + Math.cos(a) * l)} ${R(y + Math.sin(a) * l)} ${R(x - nx)} ${R(y - ny)}z`) }
  const side = (n, at, a) => { for (let i = 0; i < n; i++) { const [x, y] = at((i + r()) / n), l = deep * (0.25 + 0.75 * r() ** 1.5), b = a + r.from(-0.5, 0.5); needle(x, y, b, l, r.from(0.7, 1.5)); if (l > deep * 0.5) for (const o of [1, -1]) needle(x + Math.cos(b) * l * 0.35, y + Math.sin(b) * l * 0.35, b + o * Math.PI / 3, l * r.from(0.24, 0.42), 0.6) } }
  side(w * 0.62, (t) => [t * w, 0], Math.PI / 2); side(w * 0.62, (t) => [t * w, h], -Math.PI / 2); side(h * 0.62, (t) => [0, t * h], 0); side(h * 0.62, (t) => [w, t * h], Math.PI)
  return `<path d="${d.join('')}" fill="{rime}"/>`
}
/** A curling stone from above, with its handle. */
const stone = (grip) => `<circle cx="18" cy="18" r="17" fill="{stone}"/><circle cx="18" cy="18" r="16.300" fill="none" stroke="#0004" stroke-width="1.4"/><path d="M5 12A14.300 14.300 0 0 1 18 3.700" fill="none" stroke="#fff" stroke-opacity=".75" stroke-width="1.8" stroke-linecap="round"/><circle cx="18" cy="18" r="10" fill="${grip}"/><circle cx="18" cy="18" r="10" fill="none" stroke="#0003" stroke-width="1"/><path d="M15 9.500h6l1.400 2v13l-1.400 2h-6l-1.400-2v-13z" fill="#fff" fill-opacity=".88"/><path d="M18 9.500h3l1.400 2v13l-1.400 2h-3z" fill="#0002"/>`
/** A lantern small enough to hold on to: the knob of a slider. */
const lamp = '<defs><radialGradient id="a" cx=".5" cy=".7" r=".7"><stop stop-color="{lit}"/><stop offset=".55" stop-color="{glow}"/><stop offset="1" stop-color="{ember}"/></radialGradient></defs><path d="M13 9C13 1 27 1 27 9" fill="none" stroke="{metal}" stroke-width="2"/><path d="M7 14l4-3h18l4 3v28l-4 4H11l-4-4z" fill="url(#a)"/><path d="M7 14l7 3v28l-3 1-4-4z" fill="#fff" fill-opacity=".34"/><path d="M33 14l-7 3v28l3 1 4-4z" fill="{ember}" fill-opacity=".5"/><path d="M7 14l7 3h12l7-3v28l-4 4H11l-4-4z" fill="none" stroke="#fff" stroke-opacity=".8" stroke-width="1.3"/><path d="M4 13l5-7 8-3 9 1 7 4 3 5-6 3-5-1-4 3-6-2-5 1z" fill="{cap}"/><path d="M4 13l6-1 9 1 9-2 8 2-6 3-5-1-4 3-6-2-5 1z" fill="{under}"/>'
/** What falls: small six-sided flakes, no two the same size. */
function flakes(seed, size, n, [lo, hi]) { const r = chance(seed), d = []; for (let i = 0; i < n; i++) { const x = r.from(4, size - 4), y = r.from(4, size - 4), q = r.from(lo, hi), t = r() * 2; d.push(Array.from({ length: 6 }, (_, k) => [x + Math.cos(t + k * TAU / 6) * q, y + Math.sin(t + k * TAU / 6) * q])) } return `<path d="${sides(d)}" fill="{flake}"/>` }
/** Snow driven by the wind: long thin needles that lie almost along it, with a little dust between. */
function blown(seed, w, h, n, lean, [lo, hi]) { const r = chance(seed), d = []; for (let i = 0; i < n; i++) { const l = r.from(lo, hi), x = r.from(0, w - l), y = r.from(6, h - 6), k = Math.min(y + l * lean, h - 2); d.push(poly([[x, y], [x + l * 0.3, mix([0, y], [0, k], 0.3)[1] - r.from(0.5, 1.3)], [x + l, k], [x + l * 0.4, mix([0, y], [0, k], 0.4)[1] + r.from(0.3, 0.9)]], '{flake}', r.from(0.25, 0.85))) } return d.join('') }
/** Light caught by ice in the air. */
function glints(seed, w, h, n) { const r = chance(seed), d = []; for (let i = 0; i < n; i++) { const x = r.from(14, w - 14), y = r.from(14, h - 14), q = r.from(3, 11), k = q * 0.13; d.push(poly([[x, y - q], [x + k, y - k], [x + q, y], [x + k, y + k], [x, y + q], [x - k, y + k], [x - q, y], [x - k, y - k]], i % 3 ? '{edge}' : '{lit}', r.from(0.5, 1))) } return d.join('') }

const colours = { edge: '--p-edge', ice: '--p-ice', deep: '--p-deep', snow: '--p-snow', rise: '--p-rise', fall: '--p-fall', crest: '--p-crest', cap: '--p-cap', under: '--p-under', wall: '--p-wall', groove: '--p-groove', door: '--p-door', metal: '--p-metal', lit: '--p-lit', glow: '--p-glow', ember: '--p-ember', thaw: '--p-thaw', drift: '--p-drift', drift2: '--p-drift-2', rime: '--p-rime', vein: '--p-vein', flake: '--p-flake', stone: '--p-stone', grip: '--p-grip' }
const pictures = {}, put = (name, w, h, body, slice = null) => (pictures[name] = { w, h, slice, body })
const em = (v) => `calc(${+(v / 14).toFixed(3)} * var(--u))`, LIE = 17
/** Where everything that belongs to one block goes, in the unit that polar.css draws the whole dock in. */
const place = (name, b, [from, to]) => { const y = (from[1] + to[1]) / 2; put(`${name}-cap`, b.w, 24, `<g transform="translate(0 ${R(LIE - y)})">${heap(`${name} cap`, from, to, b.thick ?? 8.5)}</g>`); return `--b:var(--i-${name});--l:var(--i-${name}-lit);--c:var(--i-${name}-cap);--f:var(--i-${name}-foot);--m:var(--i-${name}-thaw);--w:${em(b.w)};--h:${em(b.h)};--t:${em(62 - b.ground)};--cy:${em(y - LIE)};--ix:${em(b.c[0] - b.w / 2)};--iy:${em(b.c[1])}` }
const where = {}
for (const [name, b] of Object.entries(blocks)) { put(name, b.w, b.h, b.cold); put(`${name}-lit`, b.w, b.h, b.warm); put(`${name}-foot`, b.w, b.h, b.foot); put(`${name}-thaw`, b.w, b.h, b.thaw); where[name] = place(name, b, [b.from, b.to]) }
put('igloo', 80, 70, igloo(false)); put('igloo-lit', 80, 70, igloo(true)); for (const [k, warm] of [['foot', false], ['thaw', true]]) { put(`igloo-${k}`, 80, 70, bury('igloo foot', 8, 77, 64, 6, warm)); put(`lantern-${k}`, 64, 70, bury('lantern foot', 6, 58, 64, 6, warm)) } where.igloo = place('igloo', { w: 80, h: 70, ground: 64, c: [38, 47], thick: 7 }, [[27, 20], [61, 19]])
put('lantern', 64, 70, lantern(false)); put('lantern-lit', 64, 70, lantern(true)); where.lantern = place('lantern', { w: 64, h: 70, ground: 64, c: [32, 39], thick: 9 }, [[10, 16], [54, 16]])
put('bank', 1200, 130, bank('front', 1200, 20, 15, 18, 130)); put('bank-2', 1400, 60, bank('behind', 1400, 20, 17, 16, 60, { lit: '{drift2}', dim: '{drift2}' }).replaceAll('{snow}', '{drift}').replace('stroke-opacity="0.8"', 'stroke-opacity="0.35"'))
put('ledge', 420, 16, heap('ledge', [-14, 9], [434, 9], 7, { step: 15 }))
put('rime', 64, 48, rime(64, 48, 14, 'rime'), [14, 14, 14, 14])
put('stone', 36, 36, stone('{grip}')); put('stone-on', 36, 36, stone('{glow}')); put('lamp', 40, 48, lamp)
put('veins', 300, 150, [[[296, 6], [150, 62], { branches: 3 }], [[262, 0], [226, 96], { branches: 2 }], [[300, 74], [238, 128], { branches: 1 }]].map(([a, b, o], i) => crack(`vein ${i}`, a, b, { width: 0.9, alpha: 0.8, plane: 0.1, ...o })).join('').replaceAll('{edge}', '{vein}'))
put('flakes-1', 320, 320, flakes('near', 320, 7, [1.6, 2.6])); put('flakes-2', 260, 260, flakes('mid', 260, 10, [1, 1.7])); put('flakes-3', 200, 200, flakes('far', 200, 12, [0.6, 1]))
put('storm', 420, 300, blown('storm', 420, 300, 24, 0.34, [14, 52])); put('wisp', 900, 130, blown('wisp', 900, 130, 42, 0.03, [60, 360])); put('glints', 420, 260, glints('glints', 420, 260, 26))

const TOOLS = { convert: 'sturdy', download: 'tall', compress: 'squat', clean: 'chipped', video: 'split', sound: 'leaning', photo: 'cut', pdf: 'tall', rename: 'squat', history: 'chipped', clips: 'igloo', record: 'lantern' }
writeFileSync('src/look/worlds/polar.art.css', `/* Written by scripts/worlds/polar.mjs: which block of ice each tool has, and where everything in its picture goes. */\n:root[data-look='polar'] nav .tray button{${where.leaning}}\n${Object.entries(TOOLS).map(([t, n]) => `:root[data-look='polar'] nav .tray button[data-tool='${t}']{${where[n]}}`).join('\n')}\n`)

const out = { view, cabin, pictures, colours, spruce: [spruce('one', 300, 150, 9), spruce('two', 214, 118, 7), spruce('three', 150, 86, 6)] }
writeFileSync('src/look/worlds/polar.json', JSON.stringify(out))
console.log('polar.json', (JSON.stringify(out).length / 1024).toFixed(0), 'KB')
