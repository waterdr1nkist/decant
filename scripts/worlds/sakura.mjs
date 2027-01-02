// Draws the scenery of Sakura: a branch in blossom, a mountain and a shore in the mist, and the strokes, paper and wood its controls are made of.
// node scripts/worlds/sakura.mjs writes src/look/worlds/sakura.json and sakura.art.css. Colours aren't in here: they're in sakura.css, one set for each time of day.
import { writeFileSync } from 'node:fs'
import { chance, length, pen, ribbon, smooth, sway, thin, trace, wander } from './pen.mjs'
import { paper } from './sakura-brush.mjs'
const r = chance('sakura 4'), n1 = (v) => Math.round(v * 10) / 10
const curve = (pts, even = 2) => trace(pts.reduce((d, [x, y], i) => { // a smooth line through every point
  if (!i) return `M${x} ${y}`
  const p = (k) => pts[Math.max(0, Math.min(pts.length - 1, k))], [a, b, c, e] = [p(i - 2), p(i - 1), p(i), p(i + 1)]
  return d + `C${b[0] + (c[0] - a[0]) / 6} ${b[1] + (c[1] - a[1]) / 6} ${c[0] - (e[0] - b[0]) / 6} ${c[1] - (e[1] - b[1]) / 6} ${c[0]} ${c[1]}`
}, ''), even)[0].pts

// ---- the branch. 680 x 400, and its thick end is off the right edge.
const spine = curve([[700, 30], [610, 66], [540, 58], [452, 104], [372, 98], [286, 150], [214, 146], [132, 186]])
const wood = [], flowers = [], buds = [], leaves = []
const limb = (pts, from, to, seed, knots = 0.3) => {
  const w = wander(seed), k = wander(seed + 'k'), long = length(pts)
  return smooth(thin(ribbon(sway(pts, (at, t) => w(at / 26) * 2.6 * (1 - t * 0.5)), (t) => (from + (to - from) * t ** 0.8) * (1 + knots * k((t * long) / 17))), 0.25), true, 1)
}
wood.push(limb(spine, 15, 2.4, 'spine'))
const at = (pts, t) => { const i = Math.min(pts.length - 2, Math.max(1, Math.round(t * (pts.length - 1)))); return { p: pts[i], a: Math.atan2(pts[i + 1][1] - pts[i - 1][1], pts[i + 1][0] - pts[i - 1][0]) } }
function twig(from, angle, long, thick, depth) {
  const turn = r.from(-0.5, 0.5), a2 = angle + turn, mid = [from[0] + Math.cos(angle) * long * 0.5, from[1] + Math.sin(angle) * long * 0.5]
  const end = [mid[0] + Math.cos(a2) * long * 0.5, mid[1] + Math.sin(a2) * long * 0.5]
  const pts = curve([from, mid, end], 1.5)
  wood.push(limb(pts, thick, 0.8, `t${wood.length}`, 0.22))
  if (depth) for (const t of [r.from(0.35, 0.5), r.from(0.6, 0.8)]) { const { p, a } = at(pts, t); twig(p, a + r.sign() * r.from(0.5, 0.95), long * r.from(0.35, 0.6), thick * 0.55, depth - 1) }
  return { pts, end, a: a2 }
}
/** A cluster hangs together: the ones behind first, and darker. */
function cluster(x, y, count, size) {
  for (let i = 0; i < count; i++) {
    const a = (i * 2.4 + r.from(-0.5, 0.5)), d = i ? r.from(0.85, 1.45) * size : 0
    flowers.push({ x: n1(x + Math.cos(a) * d), y: n1(y + Math.sin(a) * d * 0.85), r: n1(size * r.from(0.72, 1.08)), a: Math.round(r.from(0, 72)), s: n1(r.from(0.58, 1) * 10) / 10, t: Math.round(r.from(0, 180)), back: count > 2 && i >= count * 0.5 })
  }
}
for (const [t, side] of [[0.1, 1], [0.2, -1], [0.29, 1], [0.38, -1], [0.47, 1], [0.55, -1], [0.64, 1], [0.73, -1], [0.8, 1], [0.88, -1], [0.95, 1]]) {
  const { p, a } = at(spine, t), long = r.from(54, 104) * (1.1 - t * 0.5)
  const w = twig(p, a + side * r.from(0.45, 0.95), long, 5.2 * (1.15 - t * 0.7), t < 0.6 ? 1 : 0)
  cluster(w.end[0], w.end[1], Math.round(r.from(3, 5)), r.from(14, 18.5))
  const m = at(w.pts, r.from(0.45, 0.65)); if (r() < 0.75) cluster(m.p[0], m.p[1], Math.round(r.from(1, 3)), r.from(12, 15.5))
  if (r() < 0.7) { const e = at(w.pts, 0.85); buds.push({ x: n1(e.p[0] + r.from(-16, 16)), y: n1(e.p[1] + r.from(8, 22)), a: Math.round(r.from(150, 210)), r: n1(r.from(4, 5.6)) }) }
}
cluster(126, 188, 5, 17); cluster(262, 148, 3, 16); cluster(420, 102, 4, 18); cluster(566, 58, 5, 19); cluster(640, 56, 3, 18); cluster(330, 122, 2, 15)
for (const [x, y, a] of [[116, 206, 200], [98, 180, 250], [236, 176, 190], [352, 132, 170]]) buds.push({ x, y, a, r: 5 })
for (let i = 0; i < 9; i++) { const { p, a } = at(spine, r.from(0.15, 0.95)); leaves.push({ x: n1(p[0]), y: n1(p[1]), a: Math.round((a * 180) / Math.PI + r.sign() * r.from(40, 100)), r: n1(r.from(9, 15)) }) }

// ---- the mountain, 1600 x 420, standing on the bottom edge. Its top is well to the left, so that what a page says in the middle has the sky behind it.
const TOP = 300, rough = (x0, x1, y, seed, step = 7) => { const w = wander(seed), v = wander(seed + 'b'), out = []; for (let x = x0; x <= x1; x += step) out.push([x, y(x) + w(x / 60) * 5 + v(x / 17) * 1.6]); return out }
const slope = (x) => 44 + 372 * (1 - Math.exp(-Math.max(0, Math.abs(x - TOP) - 34) / 310))
const ridge = rough(-20, 1620, slope, 'fuji'), on = (x) => ridge[Math.max(0, Math.min(ridge.length - 1, Math.round((x + 20) / 7)))]
const mountain = `M-20 440L${ridge.map((p) => p.map(n1).join(' ')).join('L')}L1620 440z`
// One stroke up and over the top, which runs dry on the long way down, and a few more where its sides fall away.
const inked = paper(-30, 0, 1400, 430, 1).stroke(ridge.filter(([x], i) => !(i % 5) && x < 1130).map(([x, y]) => [x, y + 1, x < TOP ? 3.4 + 3 * Math.min(1, (TOP - x) / 200) : 3 + 3.6 * Math.min(1, (x - TOP) / 240)]), 'ridge', { dry: 0.6, bunches: 3, gap: 1.6, soonest: 0.4 }).outline(0.25)
const sides = paper(-30, 0, 1000, 430, 1), sc = chance('sides')
for (let i = 0; i < 20; i++) { const way = i % 3 ? 1 : -1, from = TOP + way * sc.from(20, 190), long = sc.from(50, 130), a = sc.from(14, 46), steep = sc.from(0.3, 0.7), y = (x) => on(x)[1] + a + Math.abs(x - from) * steep; sides.stroke([0, 0.3, 0.65, 1].map((t, k) => { const x = from + way * long * t; return [x, y(x), [1.5, 5, 7, 4][k] * sc.from(0.7, 1.1)] }), `side ${i}`, { dry: 0.35, bunches: 3, gap: 1.4, soonest: 0.35 }) }
// Snow runs down from the top in tongues, each the way the ground falls there.
const sn = chance('snow 2'), notches = []
for (let x = TOP - 128; x <= TOP + 150; x += sn.from(13, 25)) notches.push(x)
const deep = (x) => 1 - Math.min(1, Math.abs(x - TOP - 8) / 150)
const snow = (() => {
  const low = (x, far) => [x + (x - TOP) * 0.16 * far, on(x)[1] + (10 + 62 * far) * (0.25 + 0.75 * deep(x))], top = ridge.filter(([x]) => x >= notches[0] && x <= notches.at(-1)).map(([x, y]) => [x, y + 3.2])
  let d = `M${top.map((p) => p.map(n1).join(' ')).join('L')}`
  for (let i = notches.length - 1; i > 0; i--) { const a = low(notches[i], sn.from(0.05, 0.35)), b = low(notches[i - 1], sn.from(0.05, 0.35)), x = (notches[i] + notches[i - 1]) / 2, tip = low(x + (x - TOP) * 0.05, sn.from(0.55, 1.1)); d += `L${a.map(n1).join(' ')}Q${n1(a[0] * 0.7 + tip[0] * 0.3)} ${n1(a[1] * 0.35 + tip[1] * 0.65)} ${tip.map(n1).join(' ')}Q${n1(b[0] * 0.7 + tip[0] * 0.3)} ${n1(b[1] * 0.35 + tip[1] * 0.65)} ${b.map(n1).join(' ')}` }
  return d + 'z'
})()
const hill = (base, high, seed, k) => `M-20 440L${rough(-20, 1620, (x) => base - high * (0.5 + 0.5 * Math.sin(x / k + seed.length)) - high * 0.4 * Math.sin(x / (k * 0.43) + 1), seed, 9).map((p) => p.map(n1).join(' ')).join('L')}L1620 440z`

// ---- mist, as it's painted on folding screens: bands with round ends, lying over each other like steps. Each is [x, y, width, height].
const mist = { low: [[-80, 214, 300, 17], [-80, 230, 410, 18], [30, 247, 330, 17], [110, 263, 150, 15]], foot: [[330, 318, 330, 15], [250, 332, 560, 17], [420, 348, 300, 15]], high: [[930, 116, 230, 11], [860, 126, 380, 13], [980, 138, 190, 11]] }

// ---- the shore on the right: 900 x 300, with pines on it, and a pagoda between them.
const bank = (x) => 262 - 118 / (1 + Math.exp(-(x - 560) / 74)) + 7 * Math.sin(x / 61) + 30 * Math.max(0, (x - 740) / 160) ** 2, shore = `M-20 320L${rough(40, 920, bank, 'shore', 8).map((p) => p.map(n1).join(' ')).join('L')}L920 320z`
const pad = (x, y, w, s) => { let d = `M${n1(x - w / 2)} ${n1(y)}`, left = w; while (left > 0.5) { const b = Math.min(left, s.from(0.16, 0.3) * w), h = s.from(3.5, 6.5) * (0.6 + w / 60); d += `q${n1(b / 2)}-${n1(h * 1.7)} ${n1(b)} 0`; left -= b } return d + `q${n1(-w / 2)} ${n1(w * 0.12)} ${n1(-w)} 0z` }
function pine(x, y, s, lean, seed) {
  const c = chance(seed), up = curve([[x, y + 6], [x - lean * 5 * s, y - 14 * s], [x + lean * 7 * s, y - 34 * s], [x + lean * 15 * s, y - 52 * s]], 1.5), out = [limb(up, 4.6 * s, 1.3 * s, seed, 0.2)]
  for (const [t, side, w] of [[1, 0, 30], [0.84, -1, 34], [0.72, 1, 40], [0.55, -1, 38], [0.42, 1, 30]]) { const { p } = at(up, t), px = p[0] + side * w * 0.42 * s * c.from(0.8, 1.15), py = p[1] + c.from(-2, 3) * s; out.push(pad(px, py, w * s * c.from(0.85, 1.1), c)); if (side) out.push(smooth(thin(ribbon(curve([p, [(p[0] + px) / 2, py + 3 * s], [px, py]], 1.5), (q) => (1.8 - q) * s), 0.2), true, 1)) }
  return out.join('')
}
const pines = [[508, 0.66, -1], [548, 0.92, 1], [668, 1.1, -1], [806, 1.3, -1], [858, 0.96, 1]].map(([x, s, lean], i) => pine(x, bank(x) + 2, s, lean, `pine ${i}`))
const pagoda = (() => { const x = 736, y = bank(736) + 4, roof = (w, v) => `M${x - w / 2} ${n1(v - 2.500)}Q${x - w / 2 + 7} ${n1(v - 2)} ${x - w * 0.27} ${n1(v - 9)}H${x + w * 0.27}Q${x + w / 2 - 7} ${n1(v - 2)} ${x + w / 2} ${n1(v - 2.500)}Q${x + w / 2 - 3} ${n1(v + 1.500)} ${x + w * 0.36} ${n1(v + 1)}H${x - w * 0.36}Q${x - w / 2 + 3} ${n1(v + 1.500)} ${x - w / 2} ${n1(v - 2.500)}z`; let d = '', lit = [], v = y
  for (const [w, h] of [[62, 19], [54, 17], [46, 15]]) { d += `M${x - w * 0.23} ${n1(v)}V${n1(v - h)}H${x + w * 0.23}V${n1(v)}z`; lit.push([n1(x - w * 0.13), n1(v - h + 4), 4.5, n1(h * 0.42)], [n1(x + w * 0.13 - 4.5), n1(v - h + 4), 4.5, n1(h * 0.42)]); v -= h; d += roof(w, v); v -= 7 }
  return { d: d + `M${x - 1.2} ${n1(v)}V${n1(v - 20)}H${x + 1.2}V${n1(v)}z`, lit } })()
const c2 = chance('village'), lights = Array.from({ length: 11 }, () => { const x = Math.round(c2.from(60, 470)); return [x, n1(bank(x) + c2.from(5, 20)), n1(c2.from(1.6, 2.8))] })

// ---- what's in the sky: geese going home at dusk, and a few stars, in a box of 1000 x 600
const goose = (x, y, s, lift) => `M${n1(x - 9 * s)} ${n1(y - lift * s)}Q${n1(x - 4 * s)} ${n1(y - lift * s - 2 * s)} ${n1(x)} ${n1(y)}Q${n1(x + 4 * s)} ${n1(y - lift * s - 2 * s)} ${n1(x + 9 * s)} ${n1(y - lift * s)}Q${n1(x + 4 * s)} ${n1(y - lift * s + 0.2 * s)} ${n1(x)} ${n1(y + 1.8 * s)}Q${n1(x - 4 * s)} ${n1(y - lift * s + 0.2 * s)} ${n1(x - 9 * s)} ${n1(y - lift * s)}z`
const geese = [[0, 0, 1, 4], [24, 10, 0.9, 2], [20, -11, 0.92, 5], [46, 21, 0.85, 4], [42, -20, 0.86, 1.5], [66, 30, 0.8, 3], [90, 42, 0.72, 4.5]].map(([x, y, s, l]) => goose(x, y, s, l)).join('')
const sky = chance('stars 3'), stars = Array.from({ length: 34 }, () => [Math.round(sky.from(0, 1000)), Math.round(sky() ** 1.4 * 430), n1(0.6 + sky() ** 3 * 1.3)])

// ---- what the main button is painted with: one stroke of a wide brush, dry towards the end. 200 x 40, and only its middle is stretched to fit.
const stroke = (seed, lift = 0) => paper(0, 0, 200, 40, 0.5).stroke([[7, 23 + lift, 13], [13, 20.5, 29], [26, 20, 34.5], [80, 20.4, 34], [140, 19.6, 33.4], [176, 19.8, 33], [198, 19 - lift, 31]], seed, { dry: 0.8, bunches: 9, soonest: 0.3, gap: 1.5 }).outline(0.06, 0.8)
/** A thin line, drawn from the left. */
const under = (seed) => paper(0, 0, 200, 9, 0.5).stroke([[2, 5.2, 1.6], [7, 4.6, 5], [40, 4.2, 4.4], [110, 4.8, 3.2], [160, 4.2, 3.4], [198, 3.6, 2.6]], seed, { dry: 0.72, bunches: 3, soonest: 0.3, gap: 0.8 }).outline(0.05, 0.4)

/** A circle in one breath: heavy where the brush lands, and every hair of it runs dry at a moment of its own. -100 to 100 each way, as its hairs from the outside in. */
function enso(seed, { hairs = 15, wide = 15, from = 118, turn = 330, dry = 90 } = {}) {
  const s = chance(seed), out = []
  for (let h = 0; h < hairs; h++) {
    const off = (h / (hairs - 1) - 0.5) * wide, w = wander(`${seed} ${h}`), stop = turn - s() ** 1.6 * dry, start = s.from(-3, 3), line = []
    for (let a = start; a <= stop; a += 5) {
      const t = (a + 4) / turn, rad = ((from + a) * Math.PI) / 180, lean = 1 + 0.035 * Math.sin(rad * 2 + 1)
      const spread = 0.55 + 0.45 * Math.min(1, t * 9) - 0.3 * Math.max(0, t - 0.55)
      const R = (80 - t * 5) * lean + off * spread + w(a / 50) * 0.5
      line.push([Math.cos(rad) * R, Math.sin(rad) * R * 0.97])
    }
    const long = line.length
    out.push(smooth(thin(ribbon(line, (t) => (wide / hairs) * (1.75 - 0.85 * Math.max(0, t - 0.5)) * Math.min(1, t * long / 1.5, (1 - t) * long / 5)), 0.16), true, 1))
  }
  return out
}
const PETAL = 'M0-.14C-.3-.26-.52-.62-.3-.93-.22-1.02-.12-1-.05-.93L0-.84.05-.93C.12-1 .22-1.02.3-.93.52-.62.3-.26 0-.14z'
const url = (box, body, more = '') => `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns='http://www.w3.org/2000/svg' viewBox='${box}'${more}>${body}</svg>`).replace(/%20/g, ' ').replace(/%3D/g, '=').replace(/%3A/g, ':').replace(/%2F/g, '/').replace(/%27/g, "'").replace(/%2C/g, ',')}")`
// A strip of cloth, 100 x 100 and stretched, for an engine that can't bend one: a little narrower at the hem, which hangs in a slow wave.
const cloth = 'M0 0H100C100 34 98.500 66 98 96 90 100 82 97.500 73 96.500S54 99.500 42 99 22 95.500 12 97.500 4 99 2 96C1.500 66 0 34 0 0z', breath = enso('breath 3')
const art = {
  stroke: url('0 0 200 40', `<path d='${stroke('button 2')}'/>`, " preserveAspectRatio='none'"),
  'stroke-2': url('0 0 200 40', `<path d='${stroke('button 5', 1.5)}'/>`, " preserveAspectRatio='none'"),
  brushed: url('0 0 200 9', `<path d='${under('under 4')}'/>`, " preserveAspectRatio='none'"),
  // In three parts, because the hairs of a brush don't all get there at once.
  'enso-1': url('-100 -100 200 200', `<path d='${breath.slice(5, 10).join('')}'/>`), 'enso-2': url('-100 -100 200 200', `<path d='${breath.slice(10).join('')}'/>`), 'enso-3': url('-100 -100 200 200', `<path d='${breath.slice(0, 5).join('')}'/>`),
  ring: url('-100 -100 200 200', `<path d='${enso('small', { hairs: 5, wide: 17, turn: 338, dry: 40 }).join('')}'/>`),
  blossom: url('-1.04 -1.04 2.08 2.08', `<g fill-rule='evenodd'>${[0, 72, 144, 216, 288].map((a) => `<path transform='rotate(${a})' d='${PETAL}'/>`).join('')}<circle r='.2'/></g>`),
  // A bud from above: three petals still wrapped round each other.
  bud: url('-1 -1 2 2', `<path fill-rule='evenodd' d='M0-.9C.55-.9.92-.5.9 0 .88.55.5.9 0 .9-.55.9-.9.5-.9 0-.9-.55-.5-.9 0-.9zM.06-.62C-.3-.6-.6-.32-.6.06-.5-.25-.2-.42.12-.36.42-.3.56-.06.5.24.72-.16.5-.62.06-.62zM-.42.3C-.2.62.24.68.5.42.18.5-.12.36-.2.06-.34.1-.44.18-.42.3z'/>`),
  petal: url('-.55 -1.05 1.1 1', `<path d='${PETAL}'/>`),
  cloth: url('0 0 100 100', `<path d='${cloth}'/>`, " preserveAspectRatio='none'"),
}
writeFileSync('src/look/worlds/sakura.art.css', `/* Drawn by scripts/worlds/sakura.mjs. */\n:root[data-look='sakura'] {\n${Object.entries(art).map(([k, v]) => `  --${k}: ${v};`).join('\n')}\n}\n`)

// ---- paper, wood and thin inked lines. ink.ts fills in the colours and hands them to the style sheet.
const fc = chance('fibres'), fibres = Array.from({ length: 30 }, () => { const x = fc.from(0, 260), y = fc.from(0, 260), a = fc.from(0, 6.28), l = fc.from(9, 30), b = a + fc.from(-1, 1); return `M${n1(x)} ${n1(y)}q${n1(Math.cos(a) * l * 0.5)} ${n1(Math.sin(a) * l * 0.5)} ${n1(Math.cos(a) * l * 0.5 + Math.cos(b) * l * 0.5)} ${n1(Math.sin(a) * l * 0.5 + Math.sin(b) * l * 0.5)}` }).join('')
const gc = chance('grain 2'), grain = Array.from({ length: 11 }, (_, i) => { const y = 3 + i * 5.400 + gc.from(-1.5, 1.5), a = gc.from(-3.5, 3.5), b = gc.from(-3.5, 3.5); return `<path d="M0 ${n1(y)}C60 ${n1(y + a)} 110 ${n1(y + a)} 180 ${n1(y)}S300 ${n1(y + b)} 360 ${n1(y)}" stroke-width="${n1(gc.from(0.5, 1.5))}"/>` }).join('')
const box = (w, h, i, q) => `M${i + q} ${i}H${w - i - q}Q${w - i} ${i} ${w - i} ${i + q}V${h - i - q}Q${w - i} ${h - i} ${w - i - q} ${h - i}H${i + q}Q${i} ${h - i} ${i} ${h - i - q}V${i + q}Q${i} ${i} ${i + q} ${i}z`
const line = (w, h, i, q, seed, width, colour) => `<path fill="{${colour}}" d="${pen(box(w, h, i, q), seed, { width, wobble: 0.3, vary: 0.42, reach: 15, digits: 1, off: 0.06 })}"/>`
const frames = {
  btn0: { w: 190, h: 66, slice: [12, 14, 12, 14], body: line(190, 66, 4, 5, 'b0', 1.5, 'edge') }, btn1: { w: 190, h: 66, slice: [12, 14, 12, 14], body: line(190, 66, 4, 6, 'b1', 1.5, 'edge') },
  over: { w: 190, h: 66, slice: [12, 14, 12, 14], body: line(190, 66, 4, 5, 'b0', 1.9, 'ink') },
  sheet: { w: 340, h: 240, slice: [14, 14, 14, 14], body: line(340, 240, 4, 3, 's0', 1.15, 'line') },
  // Two lines, like the lattice of a paper door.
  door: { w: 340, h: 240, slice: [16, 16, 16, 16], body: line(340, 240, 4, 3, 'd0', 1.7, 'frame') + line(340, 240, 8, 1, 'd1', 0.8, 'line') },
  fibre: { w: 260, h: 260, slice: null, body: `<path fill="none" stroke="{fibre}" stroke-width=".8" stroke-linecap="round" d="${fibres}"/>` },
  grain: { w: 360, h: 62, slice: null, body: `<g fill="none" stroke="{grain}">${grain}</g>` },
}
const out = { box: [680, 400], petal: PETAL, wood, flowers: flowers.sort((a, b) => b.back - a.back), buds, leaves, mountain, ridge: inked, sides: sides.outline(0.3), snow, hills: [hill(372, 30, 'far', 150), hill(404, 22, 'nearer', 96)], mist, shore, pines, pagoda, lights, geese, stars, frames }
writeFileSync('src/look/worlds/sakura.json', JSON.stringify(out))
console.log(wood.length, 'limbs', flowers.length, 'flowers', buds.length, 'buds', Object.entries(out).map(([k, v]) => `${k} ${(JSON.stringify(v).length / 1024).toFixed(1)}`).join(', '), 'KB; css', Object.entries(art).map(([k, v]) => `${k} ${(v.length / 1024).toFixed(1)}`).join(', '))
