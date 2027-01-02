// Draws the scenery of Ocean: kelp, coral, a school of fish, two jellyfish, and light on moving water.
// node scripts/worlds/ocean.mjs writes src/look/worlds/ocean.json and ocean.art.css. The colours are in ocean.css.
import { writeFileSync } from 'node:fs'
import { chance, length, ribbon, smooth, sway, thin, trace, wander } from './pen.mjs'
const r = chance('ocean 2'), n1 = (v) => Math.round(v * 10) / 10
const curve = (pts, even = 2) => trace(pts.reduce((d, [x, y], i) => {
  if (!i) return `M${x} ${y}`
  const p = (k) => pts[Math.max(0, Math.min(pts.length - 1, k))], [a, b, c, e] = [p(i - 2), p(i - 1), p(i), p(i + 1)]
  return d + `C${b[0] + (c[0] - a[0]) / 6} ${b[1] + (c[1] - a[1]) / 6} ${c[0] - (e[0] - b[0]) / 6} ${c[1] - (e[1] - b[1]) / 6} ${c[0]} ${c[1]}`
}, ''), even)[0].pts
const line = (pts, wide, digits = 1) => smooth(thin(ribbon(pts, wide), 0.22), true, digits)

// ---- kelp: a stem that gives way to the water, with long blades on either side. It stands on y = 0 and grows up.
function kelp(x, high, seed) {
  const w = wander(seed), s = chance(seed), pts = curve(Array.from({ length: 8 }, (_, i) => [n1(x + w(i * 0.8) * 20 * (i / 7) + Math.sin(i * 0.9 + s() * 0.3) * 8), n1((-high * i) / 7)]))
  let d = line(pts, (t) => 5.4 * (1 - t * 0.75))
  const step = 17, count = Math.floor(length(pts) / step)
  for (let i = 1; i < count; i++) {
    const at = pts[Math.min(pts.length - 2, Math.round((i / count) * (pts.length - 1)))], side = i % 2 ? 1 : -1, t = i / count
    const long = (30 + 26 * Math.sin(Math.PI * Math.min(1, t * 1.15 + 0.12))) * s.from(0.85, 1.15), up = s.from(0.5, 0.95)
    const tip = [at[0] + side * Math.cos(up) * long, at[1] - Math.sin(up) * long], mid = [at[0] + side * Math.cos(up * 0.55) * long * 0.52, at[1] - Math.sin(up * 0.55) * long * 0.42]
    d += line(curve([at, mid, tip], 1.5), (u) => 11.500 * Math.sin(Math.PI * Math.min(1, u * 0.86 + 0.1)) ** 0.9 * (1 - t * 0.35))
  }
  return d
}
// ---- coral: a fan that keeps dividing, with rounded tips
function coral(x, y, seed, { long = 44, thick = 15, deep = 5, lean = 0, open = 0.46 } = {}) {
  const s = chance(seed), out = []
  const grow = (from, angle, l, w, left) => {
    const end = [from[0] + Math.cos(angle) * l, from[1] + Math.sin(angle) * l], a2 = angle + s.from(-0.16, 0.16)
    const pts = curve([from, [from[0] + Math.cos(a2) * l * 0.5, from[1] + Math.sin(a2) * l * 0.5], end], 2)
    out.push(line(pts, (t) => w * (1 - t * 0.2) * (left ? 1 : Math.sqrt(Math.max(0, 1 - Math.max(0, t - 0.8) ** 2 * 22)) * 1.12)))
    if (!left) return
    const go = open * s.from(0.75, 1.2); grow(end, angle - go, l * s.from(0.74, 0.92), w * 0.76, left - 1); grow(end, angle + go * s.from(0.8, 1.15), l * s.from(0.7, 0.9), w * 0.76, left - 1)
  }
  grow([x, y], -Math.PI / 2 + lean, long, thick, deep)
  return out.join('')
}
// ---- a jellyfish: its bell, what trails from it, and the lines of light in it
function jelly(seed, wide = 46) {
  const s = chance(seed), k = wide / 46
  const bell = `M${n1(-46 * k)} 2C${n1(-48 * k)} ${n1(-52 * k)} ${n1(48 * k)} ${n1(-52 * k)} ${n1(46 * k)} 2C${n1(40 * k)} ${n1(9 * k)} ${n1(33 * k)} ${n1(-1 * k)} ${n1(25 * k)} ${n1(5 * k)}S${n1(9 * k)} ${n1(1 * k)} 0 ${n1(6 * k)}S${n1(-17 * k)} ${n1(-1 * k)} ${n1(-25 * k)} ${n1(5 * k)}S${n1(-40 * k)} ${n1(9 * k)} ${n1(-46 * k)} 2z`
  let arms = ''
  for (let i = 0; i < 9; i++) { const x = (i - 4) * 9.5 * k, w = wander(`${seed}${i}`), l = (i % 2 ? 62 : 96) * k * s.from(0.85, 1.25); arms += line(curve(Array.from({ length: 7 }, (_, j) => [n1(x * (1 - j * 0.03) + w(j * 0.9) * 8 * k * (j / 6) + Math.sin(j * 1.5 + i) * 3.5 * k), n1((l * j) / 6 + 3 * k)])), (t) => (Math.abs(i - 4) < 2 ? 5 : 1.9) * k * (1 - t * 0.85)) }
  return { bell, arms, ribs: [-28, -14, 0, 14, 28].map((x) => `M${n1(x * k)} ${n1(-1 * k)}Q${n1(x * 1.1 * k)} ${n1(-22 * k)} ${n1(x * 0.34 * k)} ${n1(-35 * k)}`).join('') }
}

// ---- light on the sea floor: cells of bright lines, as sunlight draws them. A tile that repeats both ways.
function caustics(W, H, count, seed) {
  const s = chance(seed), dots = []
  while (dots.length < count) { const p = [s() * W, s() * H], far = (q) => Math.hypot(Math.min(Math.abs(p[0] - q[0]), W - Math.abs(p[0] - q[0])), Math.min(Math.abs(p[1] - q[1]), H - Math.abs(p[1] - q[1]))); if (dots.every((q) => far(q) > Math.sqrt((W * H) / count) * 0.66)) dots.push(p) }
  const all = dots.flatMap(([x, y]) => [-1, 0, 1].flatMap((i) => [-1, 0, 1].map((j) => [x + i * W, y + j * H])))
  let d = ''
  for (const c of all) {
    if (c[0] < -70 || c[0] > W + 70 || c[1] < -70 || c[1] > H + 70) continue
    // The cell round this dot, cut from a large square by every neighbour.
    let cell = [[-200, -200], [200, -200], [200, 200], [-200, 200]].map(([x, y]) => [c[0] + x, c[1] + y])
    for (const o of all) { if (o === c) continue
      const mx = (c[0] + o[0]) / 2, my = (c[1] + o[1]) / 2, nx = o[0] - c[0], ny = o[1] - c[1], on = ([x, y]) => (x - mx) * nx + (y - my) * ny, next = []
      cell.forEach((a, i) => { const b = cell[(i + 1) % cell.length], u = on(a), v = on(b); if (u <= 0) next.push(a); if (u * v < 0) { const t = u / (u - v); next.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]) } })
      cell = next
      if (!cell.length) break
    }
    const close = cell.filter((p, i) => { const q = cell[(i + 1) % cell.length]; return Math.hypot(p[0] - q[0], p[1] - q[1]) > 3 })
    if (close.length < 3) continue
    d += smooth(close.flatMap((p, i) => { const q = close[(i + 1) % close.length]; return [p, [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2]] }).map(([x, y]) => { const u = Math.hypot(x - c[0], y - c[1]) || 1, k = Math.max(0.1, 1 - 2.1 / u); return [c[0] + (x - c[0]) * k, c[1] + (y - c[1]) * k] }), true, 1)
  }
  return `M0 0H${W}V${H}H0z${d}`
}
const url = (box, body, more = '') => `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns='http://www.w3.org/2000/svg' viewBox='${box}'${more}>${body}</svg>`).replace(/%20/g, ' ').replace(/%3D/g, '=').replace(/%3A/g, ':').replace(/%2F/g, '/').replace(/%27/g, "'").replace(/%2C/g, ',')}")`
// Waves are steeper at the top than at the bottom. Each tile is one wavelength, and ends the way it begins.
const wave = (w, h, steep) => { const pts = []; for (let i = -4; i <= 104; i++) { const a = (i / 100) * 2 * Math.PI; pts.push([(i / 100) * w + Math.sin(a) * steep, h / 2 - 1 + Math.cos(a) * (h / 2 - 1)]) } return `M${n1(pts[0][0])} ${h + 1}L` + pts.map((p) => p.map(n1).join(' ')).join('L') + `L${n1(pts.at(-1)[0])} ${h + 1}z` }
const art = {
  light: url('0 0 420 300', `<path fill-rule='evenodd' d='${caustics(420, 300, 21, 'sun')}'/>`, " width='420' height='300'"),
  wave: url('0 0 240 18', `<path d='${wave(240, 18, 9)}'/>`, " preserveAspectRatio='none'"),
  swell: url('0 0 330 24', `<path d='${wave(330, 24, 13)}'/>`, " preserveAspectRatio='none'"),
}
writeFileSync('src/look/worlds/ocean.art.css', `/* Drawn by scripts/worlds/ocean.mjs. */\n:root[data-look='ocean'] {\n${Object.entries(art).map(([k, v]) => `  --${k}: ${v};`).join('\n')}\n}\n`)
const out = {
  left: [kelp(36, 330, 'k1'), kelp(92, 236, 'k2'), kelp(150, 150, 'k3')], right: [kelp(56, 262, 'k4'), kelp(112, 170, 'k5')],
  coral: [coral(92, 4, 'c1', { lean: -0.06 }), coral(196, 6, 'c2', { long: 30, thick: 11, deep: 4, lean: 0.1, open: 0.55 })],
  fish: 'M0 0C9-12 29-17 47-6C55-10 62-16 71-17C67-8 67 7 71 16C62 15 55 9 47 5C29 15 9 11 0 0z', fins: 'M19-11C25-20 37-21 43-15C39-13 37-11 37-9zM23 10C25 17 31 20 36 19C34 15 34 12 35 9z', gill: 'M14-6Q18 0 14 6',
  school: [[0, 0, 1], [58, -34, 0.72], [74, 26, 0.8], [128, -8, 0.62], [150, 44, 0.55], [184, -40, 0.5], [214, 12, 0.46]], jelly: [jelly('j1', 52), jelly('j2', 30)],
}
writeFileSync('src/look/worlds/ocean.json', JSON.stringify(out))
console.log((JSON.stringify(out).length / 1024).toFixed(1), 'KB,', (Object.values(art).join('').length / 1024).toFixed(1), 'KB of masks')
