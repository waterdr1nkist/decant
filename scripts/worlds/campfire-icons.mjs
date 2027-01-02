// Cuts every icon into wood for Campfire, the way it's done with a knife: each line is a groove made from two sides, so it has a wall in the shade and a wall
// in the light. Curves come out in flats, corners are where two cuts cross, and both ends run out to a point. The shapes are Lucide's.
// Run it after adding an icon: node scripts/worlds/campfire-icons.mjs
import { readFileSync, writeFileSync } from 'node:fs'
import { chance, length, pack, strokes, thin, trace } from './pen.mjs'
const names = [...readFileSync('src/look/icons.ts', 'utf8').matchAll(/(\w+) as _\w+/g)].map((m) => m[1])
const kebab = (n) => n.replace(/([a-z])([A-Z])/g, '$1-$2').replace(/([A-Z])([A-Z][a-z])/g, '$1-$2').replace(/([a-zA-Z])(\d)/g, '$1-$2').toLowerCase()
/** Everything in an icon as paths. The same as in icons.mjs, which draws the other hands as soon as it's asked for anything. */
function lines(name) {
  const at = 'node_modules/@lucide/svelte/dist/icons/', to = /from ["']\.\/([\w-]+)\.svelte["']/.exec(readFileSync(`${at}${kebab(name)}.js`, 'utf8'))
  const m = /__iconData = (\{[^\n]*\});/.exec(to ? readFileSync(`${at}${to[1]}.svelte`, 'utf8') : '')
  if (!m) throw new Error(`no drawing for ${name}`)
  return JSON.parse(m[1]).node.map(([tag, a]) => {
    const n = (k) => +(a[k] ?? 0)
    if (tag === 'path') return a.d.replace(/^m\s*(-?\d*\.?\d+)[\s,]*(-?\d*\.?\d+)\s*(?=(.?))/, (_, x, y, next) => `M${x} ${y}${/[\d.-]/.test(next) ? 'l' : ''}`)
    if (tag === 'circle') return `M${n('cx') - n('r')} ${n('cy')}a${n('r')} ${n('r')} 0 1 1 ${2 * n('r')} 0a${n('r')} ${n('r')} 0 1 1 ${-2 * n('r')} 0z`
    if (tag === 'ellipse') return `M${n('cx') - n('rx')} ${n('cy')}a${n('rx')} ${n('ry')} 0 1 1 ${2 * n('rx')} 0a${n('rx')} ${n('ry')} 0 1 1 ${-2 * n('rx')} 0z`
    if (tag === 'line') return `M${n('x1')} ${n('y1')}L${n('x2')} ${n('y2')}`
    if (tag === 'polyline' || tag === 'polygon') return `M${a.points.trim().replace(/\s+/g, 'L').replace(/,/g, ' ')}${tag === 'polygon' ? 'z' : ''}`
    if (tag === 'rect') {
      const x = n('x'), y = n('y'), w = n('width'), h = n('height'), r = Math.min(+(a.rx ?? a.ry ?? 0), w / 2, h / 2)
      return r ? `M${x + r} ${y}h${w - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${h - 2 * r}a${r} ${r} 0 0 1-${r} ${r}h-${w - 2 * r}a${r} ${r} 0 0 1-${r}-${r}v-${h - 2 * r}a${r} ${r} 0 0 1 ${r}-${r}z` : `M${x} ${y}h${w}v${h}h-${w}z`
    }
    throw new Error(`${name} has a ${tag}`)
  })
}

const WIDE = 2.75, K = 20, poly = (pts) => `M${pack(pts[0], K)}l${pts.slice(1).map((p, i) => pack([p[0] - pts[i][0], p[1] - pts[i][1]], K)).join('l')}z`
/** To the nearest twentieth, so that the steps between points add up. */
const snap = (pts) => pts.map(([x, y]) => [Math.round(x * K) / K, Math.round(y * K) / K])
/** The side a wall faces decides how light it is: the light comes from the top left, and falls on the wall across from it. */
const lit = (u, v) => u * 0.6 + v * 0.8

/** A chip: what's left by a dot, two short cuts that meet. */
function chip([x, y], r, face) {
  const at = [[x - r.from(1.7, 1.95), y + r.from(-0.2, 0.2)], [x + r.from(-0.2, 0.2), y - r.from(1.7, 1.95)], [x + r.from(1.7, 1.95), y + r.from(-0.2, 0.2)], [x + r.from(-0.2, 0.2), y + r.from(1.7, 1.95)]]
  face.all.push(at); face.dark.push([[x, y], at[0], at[1]]); face.light.push([[x, y], at[2], at[3]])
}
function groove(stroke, r, face, tight) {
  const long = length(stroke.pts)
  if (long < 0.5) return chip(stroke.pts[0], r, face)
  // Flats: fewer points than the curve has, each a little off. A straight cut stays straight, but leans.
  let pts = thin(stroke.pts, 0.34)
  if (stroke.closed) {
    // A ring that thin() opened at one point only has that point and the one across from it to go by, so its flats are set out evenly instead.
    const ring = stroke.pts.slice(0, -1), n = Math.max(6, Math.min(12, Math.round(long / 4.4))), from = r.from(0, 1)
    pts = Array.from({ length: n }, (_, i) => ring[Math.floor((((i + from + r.from(-0.13, 0.13)) / n + 1) % 1) * ring.length)])
  }
  const lean = Math.min(0.2, long * 0.02)
  pts = pts.map(([x, y]) => [x + r.from(-lean, lean), y + r.from(-lean, lean)])
  const n = pts.length, at = (i) => pts[(i + n) % n], wide = (WIDE - (tight ? 0.25 : 0)) / 2
  // The two edges. Where flats meet, the edge turns with them.
  const side = (s) => pts.map((p, i) => {
    const a = stroke.closed || i ? at(i - 1) : p, b = stroke.closed || i < n - 1 ? at(i + 1) : p
    const unit = (q, w) => { const l = Math.hypot(w[0] - q[0], w[1] - q[1]); return l ? [-(w[1] - q[1]) / l, (w[0] - q[0]) / l] : null }
    const u = unit(a, p) ?? unit(p, b), v = unit(p, b) ?? u, m = [u[0] + v[0], u[1] + v[1]], k = Math.min(1.5, 2 / Math.max(0.6, m[0] * m[0] + m[1] * m[1]))
    const w = wide * (stroke.closed ? r.from(0.9, 1.08) : r.from(0.94, 1.08))
    return [p[0] + m[0] * k * w * s, p[1] + m[1] * k * w * s]
  })
  let l = side(1), t = side(-1), mid = pts
  if (stroke.closed) {
    face.ring.push([l, t])
    for (let i = 0; i < n; i++) { const j = (i + 1) % n; wall(mid[i], mid[j], l[j], l[i], face); wall(mid[i], mid[j], t[j], t[i], face) }
    return
  }
  // Both ends run out to a point, a little past where the line stops. The shoulders are where the blade reaches its full depth.
  const end = (p, q, run) => { const d = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1, dx = (p[0] - q[0]) / d, dy = (p[1] - q[1]) / d; return [[p[0] + dx * run, p[1] + dy * run], [dx, dy]] }
  const run = Math.min(1.45, 0.6 + long * 0.16), back = Math.min(0.35, long * 0.08)
  const [tip, a] = end(mid[0], mid[1], run * r.from(0.85, 1.1)), [tail, b] = end(mid[n - 1], mid[n - 2], run * r.from(0.85, 1.1))
  const draw = (p, d) => [p[0] - d[0] * back, p[1] - d[1] * back]
  l = [draw(l[0], a), ...l.slice(1, -1), draw(l[n - 1], b)]; t = [draw(t[0], a), ...t.slice(1, -1), draw(t[n - 1], b)]
  mid = [draw(mid[0], a), ...mid.slice(1, -1), draw(mid[n - 1], b)]
  face.all.push([tip, ...l, tail, ...[...t].reverse()])
  for (let i = 0; i < n - 1; i++) { wall(mid[i], mid[i + 1], l[i + 1], l[i], face); wall(mid[i], mid[i + 1], t[i + 1], t[i], face) }
  for (const [e, c, s] of [[tip, mid[0], [l[0], t[0]]], [tail, mid[n - 1], [l[n - 1], t[n - 1]]]]) for (const q of s) wall(e, c, q, null, face)
}
function wall(a, b, c, d, face) {
  const m = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], o = d ? [(c[0] + d[0]) / 2, (c[1] + d[1]) / 2] : c, l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1
  let u = -(b[1] - a[1]) / l, v = (b[0] - a[0]) / l
  if ((o[0] - m[0]) * u + (o[1] - m[1]) * v < 0) { u = -u; v = -v }
  const how = lit(u, v)
  if (how > 0.2) face.light.push(d ? [a, b, c, d] : [a, b, c]); else if (how < -0.2) face.dark.push(d ? [a, b, c, d] : [a, b, c])
}
function carve(name, ds) {
  const r = chance(`${name} knife`), face = { all: [], ring: [], dark: [], light: [] }
  const all = ds.flatMap((d) => trace(d, 0.4)).flatMap((s) => strokes(s, 0.6)), tight = all.length > 9
  for (const s of all) groove(s, r, face, tight)
  const area = (p) => p.reduce((t, a, i) => { const b = p[(i + 1) % p.length]; return t + a[0] * b[1] - b[0] * a[1] }, 0)
  // Every piece goes round the same way, so they join where they overlap. The inside of a ring goes round the other way, so it stays open.
  const same = (p) => (area(p) < 0 ? [...p].reverse() : p), d = (list) => list.map((p) => poly(snap(p))).join('')
  const rings = face.ring.flatMap(([a, b]) => { const [out, hole] = Math.abs(area(a)) > Math.abs(area(b)) ? [a, b] : [b, a]; return [same(out), same(hole).reverse()] })
  return `<path fill="currentColor" d="${d([...face.all.map(same), ...rings])}"/><path fill="#000" opacity=".3" d="${d(face.dark.map(same))}"/><path fill="#fff" opacity=".34" d="${d(face.light.map(same))}"/>`
}
const out = JSON.stringify({ box: 24, draw: Object.fromEntries(names.map((n) => [n, carve(n, lines(n))])) })
writeFileSync('src/look/worlds/icons/carved.json', out)
console.log('carved', names.length, 'icons', (out.length / 1024).toFixed(0), 'KB')
