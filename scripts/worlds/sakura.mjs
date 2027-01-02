// Draws the scenery of Sakura: a branch in blossom, a mountain and hills in mist, and the strokes its buttons are painted with.
// node scripts/worlds/sakura.mjs writes src/look/worlds/sakura.json. Colours aren't in here: they're in sakura.css, one set for each mode.
import { writeFileSync } from 'node:fs'
import { bend, chance, length, ribbon, smooth, space, sway, thin, trace, wander } from './pen.mjs'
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

// ---- the mountain and the hills, 1600 x 420, standing on the bottom edge
const rough = (x0, x1, y, seed, step = 7) => { const w = wander(seed), v = wander(seed + 'b'), out = []; for (let x = x0; x <= x1; x += step) out.push([x, y(x) + w(x / 60) * 5 + v(x / 17) * 1.6]); return out }
const slope = (x) => { const d = Math.abs(x - 520), e = d < 46 ? 0 : d - 46; return 34 + 380 * (1 - Math.exp(-e / 330)) * 1.02 + (d < 46 ? 0 : 0) }
const ridge = rough(-20, 1620, slope, 'fuji')
const mountain = `M-20 440L${ridge.map((p) => p.map(n1).join(' ')).join('L')}L1620 440z`
// Snow runs down in tongues.
const cap = ridge.filter(([x]) => x > 385 && x < 655), teeth = []
for (let x = 655, i = 0; x > 385; x -= r.from(11, 21), i++) { const d = Math.abs(x - 520) / 135; teeth.push([x, slope(x) + (i % 2 ? r.from(26, 58) * (1 - d * 0.75) : r.from(5, 15) * (1 - d * 0.5))]) }
const snow = `M${cap.map((p) => p.map(n1).join(' ')).join('L')}L${teeth.map((p) => p.map(n1).join(' ')).join('L')}z`
const hill = (base, high, seed, k) => `M-20 440L${rough(-20, 1620, (x) => base - high * (0.5 + 0.5 * Math.sin(x / k + seed.length)) - high * 0.4 * Math.sin(x / (k * 0.43) + 1), seed, 9).map((p) => p.map(n1).join(' ')).join('L')}L1620 440z`

// ---- what the main button is painted with: one stroke of a wide brush, dry towards the end. 200 x 40, stretched to fit.
function stroke(seed) {
  const s = chance(seed), top = wander(seed + 't'), low = wander(seed + 'l'), T = [], B = []
  for (let x = 5; x <= 192; x += 3) { const end = Math.min(1, (x - 2) / 7), out = Math.min(1, (200 - x) / 16); T.push([x, 3.4 - top(x / 13) * 1.7 + (1 - end ** 0.5) * 9 + (1 - out ** 0.6) * 4]); B.push([x, 36.800 + low(x / 11) * 1.7 - (1 - end ** 0.5) * 8 - (1 - out ** 0.6) * 5]) }
  // The bristles leave the paper at different moments.
  const tips = []
  for (let y = 7; y < 34; y += s.from(1.7, 3.4)) tips.push([s.from(190, 199.500), y], [s.from(182, 190), y + s.from(0.6, 1.3)])
  const body = smooth(thin(T, 0.12), false, 1) + 'L' + tips.map((p) => p.map(n1).join(' ')).join('L') + 'L' + thin(B, 0.12).reverse().map((p) => p.map(n1).join(' ')).join('L') + 'C1 31 1 9 5 7z'
  // And a few dry streaks where the paper shows.
  const dry = Array.from({ length: 7 }, () => { const x = s.from(128, 176), y = s.from(7, 33), l = s.from(14, 44); return `M${n1(x)} ${n1(y)}l${n1(Math.min(l, 198 - x))} ${n1(s.from(-0.7, 0.7))}l-${n1(Math.min(l, 198 - x) * 0.7)} ${n1(s.from(0.5, 1))}z` }).join('')
  return body + dry
}

/** A circle in one breath: heavy where the brush lands, and every hair of it runs dry at a moment of its own. -100 to 100 each way. */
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
  return out.join('')
}
const PETAL = 'M0-.14C-.3-.26-.52-.62-.3-.93-.22-1.02-.12-1-.05-.93L0-.84.05-.93C.12-1 .22-1.02.3-.93.52-.62.3-.26 0-.14z'
const url = (box, body, more = '') => `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns='http://www.w3.org/2000/svg' viewBox='${box}'${more}>${body}</svg>`).replace(/%20/g, ' ').replace(/%3D/g, '=').replace(/%3A/g, ':').replace(/%2F/g, '/').replace(/%27/g, "'").replace(/%2C/g, ',')}")`
// A strip of cloth, 100 x 100 and stretched: a little wider at the hem, which hangs in a slow wave.
const cloth = 'M3 0H97C98 30 99 62 100 95 92 100 84 97.500 74 96.500S54 99.500 42 99 22 95.500 12 97.500 3 99 0 96C1 62 2 30 3 0z'
const art = {
  stroke: url('0 0 200 40', `<path d='${stroke('button 2')}'/>`, " preserveAspectRatio='none'"),
  enso: url('-100 -100 200 200', `<path d='${enso('breath 3')}'/>`),
  ring: url('-100 -100 200 200', `<path d='${enso('small', { hairs: 5, wide: 17, turn: 338, dry: 40 })}'/>`),
  blossom: url('-1.04 -1.04 2.08 2.08', `<g fill-rule='evenodd'>${[0, 72, 144, 216, 288].map((a) => `<path transform='rotate(${a})' d='${PETAL}'/>`).join('')}<circle r='.2'/></g>`),
  petal: url('-.55 -1.05 1.1 1', `<path d='${PETAL}'/>`),
  cloth: url('0 0 100 100', `<path d='${cloth}'/>`, " preserveAspectRatio='none'"),
}
writeFileSync('src/look/worlds/sakura.art.css', `/* Drawn by scripts/worlds/sakura.mjs. */\n:root[data-look='sakura'] {\n${Object.entries(art).map(([k, v]) => `  --${k}: ${v};`).join('\n')}\n}\n`)
const out = { box: [680, 400], petal: PETAL, wood, flowers: flowers.sort((a, b) => b.back - a.back), buds, leaves, mountain, snow, hills: [hill(352, 34, 'far', 150), hill(398, 26, 'nearer', 96)] }
writeFileSync('src/look/worlds/sakura.json', JSON.stringify(out))
console.log(wood.length, 'limbs', flowers.length, 'flowers', (JSON.stringify(out).length / 1024).toFixed(1), 'KB')
