// Cuts every icon out of ice for Northern Lights. The shapes are Lucide's. Curves become a few flat faces, loose ends become needles, and each bar
// is bevelled along its length, with one side lit from the top left and the other in shade. Writes src/look/worlds/icons/frost.json.
// Run it after adding an icon: node scripts/worlds/polar.icons.mjs
import { readFileSync, writeFileSync } from 'node:fs'
import { length, pack, thin, trace } from './pen.mjs'
const names = [...readFileSync('src/look/icons.ts', 'utf8').matchAll(/(\w+) as _\w+/g)].map((m) => m[1])
const kebab = (n) => n.replace(/([a-z])([A-Z])/g, '$1-$2').replace(/([A-Z])([A-Z][a-z])/g, '$1-$2').replace(/([a-zA-Z])(\d)/g, '$1-$2').toLowerCase()
/** Everything in an icon as paths. The same as in icons.mjs, which draws the other hands whenever it's loaded. */
function lines(name) {
  // An icon that's had another name is a pointer to the new one.
  const at = 'node_modules/@lucide/svelte/dist/icons/', to = /from ["']\.\/([\w-]+)\.svelte["']/.exec(readFileSync(`${at}${kebab(name)}.js`, 'utf8'))
  const text = to ? readFileSync(`${at}${to[1]}.svelte`, 'utf8') : '', m = /__iconData = (\{[^\n]*\});/.exec(text)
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

/** How thick a bar is, how long a needle's point is, and how far it goes past where the line stopped. */
const WIDE = 2.3, POINT = 3, PAST = 0.9
const sub = (a, b) => [a[0] - b[0], a[1] - b[1]], unit = (v) => { const l = Math.hypot(...v) || 1; return [v[0] / l, v[1] / l] }, go = (p, v, k) => [p[0] + v[0] * k, p[1] + v[1] * k]
/** The corners of a line once its curves are flat. A whole circle is cut with the same number of faces all the way round, whatever its size. */
function facets({ pts, closed }) {
  if (closed) {
    const ring = pts.slice(0, -1), cx = ring.reduce((s, p) => s + p[0], 0) / ring.length, cy = ring.reduce((s, p) => s + p[1], 0) / ring.length, r = ring.map((p) => Math.hypot(p[0] - cx, p[1] - cy)), mean = r.reduce((a, b) => a + b, 0) / r.length
    if (Math.max(...r) - Math.min(...r) < mean * 0.03) {
      const n = mean < 3.4 ? 6 : mean < 6.5 ? 8 : 10, out = mean / Math.sqrt(Math.cos(Math.PI / n))
      return Array.from({ length: n }, (_, i) => { const a = ((i + 0.5) / n) * 2 * Math.PI - Math.PI / 2; return [cx + out * Math.cos(a), cy + out * Math.sin(a)] })
    }
    // Starting where a straight side does, so that it isn't bent in the middle.
    const from = Math.max(0, runs([...ring, ...ring.slice(0, 9)]).find((r) => r.straight)?.a ?? 0) % ring.length, turned = [...ring.slice(from), ...ring.slice(0, from)]
    return tidy(flat([...turned, turned[0]]).slice(0, -1), true)
  }
  return tidy(flat(pts), false)
}
/** Which stretches of a line are straight. Points where it turns sharply end one. */
function runs(pts) {
  const at = (i) => Math.atan2(pts[i + 1][1] - pts[i][1], pts[i + 1][0] - pts[i][0]), turn = (i) => { const d = Math.abs(at(i) - at(i - 1)); return Math.min(d, 2 * Math.PI - d) }, out = []
  for (let a = 0; a < pts.length - 1;) { let b = a + 1; while (b < pts.length - 1 && turn(b) < 0.01) b++; out.push({ a, b, straight: length(pts.slice(a, b + 1)) > 0.9 }); a = b }
  return out
}
/** Straight stretches are left alone. Between them, a small round corner becomes one cut, and a long curve a few. */
function flat(pts) {
  const out = [pts[0]], all = runs(pts)
  for (let i = 0; i < all.length;) {
    if (all[i].straight) { out.push(pts[all[i].b]); i++; continue }
    let j = i; while (j < all.length && !all[j].straight) j++
    const part = pts.slice(all[i].a, all[j - 1].b + 1)
    out.push(...thin(part, length(part) < 4 ? 0.64 : 0.42).slice(1)); i = j
  }
  return out
}
/** Faces too short to see would only make it look ragged. */
function tidy(pts, closed) {
  const out = []
  for (const p of pts) { const last = out.at(-1); if (last && Math.hypot(p[0] - last[0], p[1] - last[1]) < 0.7 && out.length > 1) out[out.length - 1] = p; else out.push(p) }
  if (closed && out.length > 3 && Math.hypot(out[0][0] - out.at(-1)[0], out[0][1] - out.at(-1)[1]) < 0.7) out.pop()
  return out
}
const path = (shapes) => shapes.map((s) => `M${s.map((p) => pack(p, 100)).join('L')}z`).join('')
/** One bar after another, each in two halves that meet along its middle. */
function cut(line) {
  const pts = facets(line), closed = line.closed, n = pts.length, bright = [], dark = [], sides = closed ? n : n - 1, half = WIDE / 2
  const dir = Array.from({ length: sides }, (_, i) => unit(sub(pts[(i + 1) % n], pts[i])))
  /** Where the edges of two bars meet. Very sharp corners are cut short. */
  const mitre = (i, s) => {
    const a = dir[(i - 1 + sides) % sides], b = dir[i % sides], na = [-a[1] * s, a[0] * s], nb = [-b[1] * s, b[0] * s], m = unit([na[0] + nb[0], na[1] + nb[1]]), k = half / Math.max(0.42, m[0] * na[0] + m[1] * na[1])
    return go(pts[i % n], m, k)
  }
  const lone = length(closed ? [...pts, pts[0]] : pts)
  // A dot is a small crystal.
  if (!closed && lone < 0.6) { const [x, y] = pts[0], r = 1.55; bright.push([[x - r, y], [x, y - r], [x + r, y]]); dark.push([[x + r, y], [x, y + r], [x - r, y]]); return { bright, dark } }
  for (let i = 0; i < sides; i++) {
    const a = pts[i], b = pts[(i + 1) % n], d = dir[i], from = !closed && i === 0, to = !closed && i === sides - 1, long = Math.hypot(b[0] - a[0], b[1] - a[1]), tip = Math.min(POINT, long * (from && to ? 0.42 : 0.7))
    for (const s of [1, -1]) {
      const out = [-d[1] * s, d[0] * s], face = []
      if (from) face.push(go(a, d, -PAST), go(go(a, d, tip - PAST), out, half)); else face.push(a, mitre(i, s))
      if (to) face.push(go(go(b, d, PAST - tip), out, half), go(b, d, PAST)); else face.push(mitre(i + 1, s), b)
      ;(out[0] * 0.5 + out[1] * 0.87 < 0 ? bright : dark).push(face)
    }
  }
  return { bright, dark }
}
/** A whole shape is a slab: it's tinted, and one corner of it catches the light. */
function slab(line) {
  if (!line.closed) return null
  const pts = facets(line), xs = pts.map((p) => p[0]), ys = pts.map((p) => p[1]), w = Math.max(...xs) - Math.min(...xs), h = Math.max(...ys) - Math.min(...ys)
  if (w * h < 30) return null
  // Clipped along a slant through the middle.
  const cx = (Math.max(...xs) + Math.min(...xs)) / 2, cy = (Math.max(...ys) + Math.min(...ys)) / 2, side = (p) => (p[0] - cx) * 0.75 + (p[1] - cy) * 0.66 + w * 0.06, lit = []
  pts.forEach((p, i) => { const q = pts[(i + 1) % pts.length], a = side(p), b = side(q); if (a <= 0) lit.push(p); if (a * b < 0) { const k = a / (a - b); lit.push([p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k]) } })
  return { all: pts, lit }
}
const draw = Object.fromEntries(names.map((name) => {
  const subs = lines(name).flatMap((d) => trace(d, 0.25)), bars = subs.map(cut), slabs = subs.map(slab).filter(Boolean)
  const fill = (shapes, o) => (shapes.length ? `<path fill="currentColor"${o < 1 ? ` opacity="${String(o).replace(/^0/, '')}"` : ''} d="${path(shapes)}"/>` : '')
  return [name, fill(slabs.map((s) => s.all), 0.1) + fill(slabs.map((s) => s.lit).filter((s) => s.length > 2), 0.14) + fill(bars.flatMap((b) => b.dark), 0.68) + fill(bars.flatMap((b) => b.bright), 1)]
}))
const out = JSON.stringify({ box: 24, draw })
writeFileSync('src/look/worlds/icons/frost.json', out)
console.log('frost', names.length, 'icons', (out.length / 1024).toFixed(0), 'KB')
