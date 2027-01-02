// A hand, for the drawings in src/look/worlds. It takes clean lines and goes over them again the way a brush, a pen or an engraver would.
// Everything comes from a seed, so running a script twice draws exactly the same thing.

/** Even, repeatable chance. */
export function chance(seed) {
  let a = typeof seed === 'number' ? seed : [...seed].reduce((h, c) => Math.imul(h ^ c.charCodeAt(0), 16777619), 2166136261)
  const next = () => { a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296 }
  next(); next()
  return Object.assign(next, { from: (lo, hi) => lo + next() * (hi - lo), pick: (list) => list[Math.floor(next() * list.length)], sign: () => (next() < 0.5 ? -1 : 1) })
}
/** A line that wanders between -1 and 1, about once every 1 along. */
export function wander(seed) {
  const r = chance(seed), v = Array.from({ length: 512 }, () => r() * 2 - 1)
  return (t) => { const i = Math.floor(t), f = t - i, s = f * f * (3 - 2 * f), at = (k) => v[((k % 512) + 512) % 512]; return at(i) * (1 - s) + at(i + 1) * s }
}

/** Every part of an SVG path as closely spaced points. `even` is how far apart they end up. */
export function trace(d, even = 0.5) {
  const t = d.match(/[a-zA-Z]|[-+]?(?:\d*\.\d+|\d+\.?)(?:e[-+]?\d+)?/gi) ?? []
  const subs = []
  let i = 0, x = 0, y = 0, sx = 0, sy = 0, cmd = '', now = null, px = 0, py = 0, last = ''
  const raw = []
  // Flags of an arc can be written without a gap, so numbers are read one by one.
  const src = d; let p = 0
  const skip = () => { while (p < src.length && /[\s,]/.test(src[p])) p++ }
  const num = () => { skip(); const m = /^[-+]?(?:\d*\.\d+|\d+\.?)(?:e[-+]?\d+)?/i.exec(src.slice(p)); if (!m) throw new Error(`not a number at ${p}: ${src.slice(p, p + 20)}`); p += m[0].length; return +m[0] }
  const flag = () => { skip(); return +src[p++] }
  const open = () => { now = { pts: [[x, y]], closed: false }; raw.push(now) }
  const to = (nx, ny) => { if (!now) open(); now.pts.push([nx, ny]); x = nx; y = ny }
  const cubic = (x1, y1, x2, y2, ex, ey) => {
    const ax = x, ay = y, n = Math.max(6, Math.ceil((Math.hypot(x1 - ax, y1 - ay) + Math.hypot(x2 - x1, y2 - y1) + Math.hypot(ex - x2, ey - y2)) / (even / 2)))
    for (let k = 1; k <= n; k++) { const u = k / n, v = 1 - u; to(v * v * v * ax + 3 * v * v * u * x1 + 3 * v * u * u * x2 + u * u * u * ex, v * v * v * ay + 3 * v * v * u * y1 + 3 * v * u * u * y2 + u * u * u * ey) }
    px = x2; py = y2
  }
  const arc = (rx, ry, rot, big, sweep, ex, ey) => {
    const ax = x, ay = y
    if (!rx || !ry || (ax === ex && ay === ey)) return to(ex, ey)
    const f = (rot * Math.PI) / 180, c = Math.cos(f), s = Math.sin(f), dx = (ax - ex) / 2, dy = (ay - ey) / 2, u = c * dx + s * dy, v = -s * dx + c * dy
    rx = Math.abs(rx); ry = Math.abs(ry)
    const grow = (u * u) / (rx * rx) + (v * v) / (ry * ry)
    if (grow > 1) { rx *= Math.sqrt(grow); ry *= Math.sqrt(grow) }
    const k = (big === sweep ? -1 : 1) * Math.sqrt(Math.max(0, (rx * rx * ry * ry - rx * rx * v * v - ry * ry * u * u) / (rx * rx * v * v + ry * ry * u * u)))
    const cu = (k * rx * v) / ry, cv = (-k * ry * u) / rx, cx = c * cu - s * cv + (ax + ex) / 2, cy = s * cu + c * cv + (ay + ey) / 2
    const a0 = Math.atan2((v - cv) / ry, (u - cu) / rx)
    let da = Math.atan2((-v - cv) / ry, (-u - cu) / rx) - a0
    if (sweep && da < 0) da += 2 * Math.PI; else if (!sweep && da > 0) da -= 2 * Math.PI
    const n = Math.max(4, Math.ceil((Math.abs(da) * Math.max(rx, ry)) / (even / 2)))
    for (let q = 1; q <= n; q++) { const a = a0 + (da * q) / n, e = rx * Math.cos(a), g = ry * Math.sin(a); to(c * e - s * g + cx, s * e + c * g + cy) }
    x = ex; y = ey; now.pts[now.pts.length - 1] = [ex, ey]
  }
  while (skip(), p < src.length) {
    if (/[a-zA-Z]/.test(src[p])) cmd = src[p++]; else if (cmd === 'M') cmd = 'L'; else if (cmd === 'm') cmd = 'l'
    const rel = cmd === cmd.toLowerCase(), ox = rel ? x : 0, oy = rel ? y : 0
    switch (cmd.toUpperCase()) {
      case 'M': x = num() + ox; y = num() + oy; sx = x; sy = y; open(); break
      case 'L': { const a = num() + ox, b = num() + oy; to(a, b); break }
      case 'H': to(num() + ox, y); break
      case 'V': to(x, num() + oy); break
      case 'C': { const a = num() + ox, b = num() + oy, c = num() + ox, e = num() + oy, f = num() + ox, g = num() + oy; cubic(a, b, c, e, f, g); break }
      case 'S': { const a = /[CS]/i.test(last) ? 2 * x - px : x, b = /[CS]/i.test(last) ? 2 * y - py : y, c = num() + ox, e = num() + oy, f = num() + ox, g = num() + oy; cubic(a, b, c, e, f, g); break }
      case 'Q': { const a = num() + ox, b = num() + oy, f = num() + ox, g = num() + oy, ax = x, ay = y; cubic(ax + (2 / 3) * (a - ax), ay + (2 / 3) * (b - ay), f + (2 / 3) * (a - f), g + (2 / 3) * (b - g), f, g); px = a; py = b; break }
      case 'T': { const a = /[QT]/i.test(last) ? 2 * x - px : x, b = /[QT]/i.test(last) ? 2 * y - py : y, f = num() + ox, g = num() + oy, ax = x, ay = y; cubic(ax + (2 / 3) * (a - ax), ay + (2 / 3) * (b - ay), f + (2 / 3) * (a - f), g + (2 / 3) * (b - g), f, g); px = a; py = b; break }
      case 'A': { const a = num(), b = num(), c = num(), e = flag(), f = flag(), g = num() + ox, h = num() + oy; arc(a, b, c, e, f, g, h); break }
      case 'Z': if (now) { if (Math.hypot(x - sx, y - sy) > 1e-3) to(sx, sy); now.closed = true } x = sx; y = sy; now = null; break
      default: throw new Error(`unknown command ${cmd}`)
    }
    last = cmd
  }
  for (const s of raw) { if (s.pts.length < 2 && !s.closed) s.pts.push([s.pts[0][0] + 0.01, s.pts[0][1]]); subs.push({ pts: space(s.pts, even), closed: s.closed }) }
  return subs
}
export const length = (pts) => pts.reduce((s, q, i) => (i ? s + Math.hypot(q[0] - pts[i - 1][0], q[1] - pts[i - 1][1]) : 0), 0)
/** The same line with its points evenly spaced. Sharp corners stay where they are. */
export function space(pts, even) {
  const out = [], keep = [0]
  for (let i = 1; i < pts.length - 1; i++) if (bend(pts, i) > 0.6) keep.push(i)
  keep.push(pts.length - 1)
  for (let k = 1; k < keep.length; k++) {
    const part = pts.slice(keep[k - 1], keep[k] + 1), long = length(part), n = Math.max(1, Math.round(long / even))
    let at = 0, i = 1
    for (let s = 0; s < n; s++) {
      const want = (long * s) / n
      while (i < part.length - 1 && at + Math.hypot(part[i][0] - part[i - 1][0], part[i][1] - part[i - 1][1]) < want) { at += Math.hypot(part[i][0] - part[i - 1][0], part[i][1] - part[i - 1][1]); i++ }
      const gap = Math.hypot(part[i][0] - part[i - 1][0], part[i][1] - part[i - 1][1]) || 1, f = (want - at) / gap
      out.push([part[i - 1][0] + (part[i][0] - part[i - 1][0]) * f, part[i - 1][1] + (part[i][1] - part[i - 1][1]) * f])
    }
  }
  out.push(pts.at(-1))
  return out
}
/** How sharply the line turns at a point, in radians. */
export function bend(pts, i, reach = 1) {
  const a = pts[Math.max(0, i - reach)], b = pts[i], c = pts[Math.min(pts.length - 1, i + reach)]
  const u = Math.atan2(b[1] - a[1], b[0] - a[0]), v = Math.atan2(c[1] - b[1], c[0] - b[0])
  let d = Math.abs(v - u); if (d > Math.PI) d = 2 * Math.PI - d
  return d
}
/** Lifts the pen at every sharp corner, so each side is a stroke of its own. */
export function strokes(sub, sharp = 0.75) {
  const cuts = []
  for (let i = 1; i < sub.pts.length - 1; i++) if (bend(sub.pts, i) > sharp) cuts.push(i)
  if (!cuts.length) return [{ pts: sub.pts, closed: sub.closed }]
  const at = [0, ...cuts, sub.pts.length - 1], out = at.slice(1).map((e, k) => ({ pts: sub.pts.slice(at[k], e + 1), closed: false }))
  // A closed shape can start in the middle of a side, which is one stroke, not two.
  const n = sub.pts.length, join = sub.closed && out.length > 1 && bend([sub.pts[n - 2], sub.pts[0], sub.pts[1]], 1) <= sharp
  if (join) { const first = out.shift(), end = out.pop(); out.push({ pts: [...end.pts, ...first.pts.slice(1)], closed: false }) }
  return out
}
const normal = (pts, i, closed) => {
  const n = pts.length, a = pts[i ? i - 1 : closed ? n - 2 : 0], b = pts[i < n - 1 ? i + 1 : closed ? 1 : n - 1], l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1
  return [-(b[1] - a[1]) / l, (b[0] - a[0]) / l]
}
/** Moves a line off its course by as much as `by(along)` says, sideways. */
export const sway = (pts, by, closed = false) => { let along = 0; return pts.map((q, i) => { if (i) along += Math.hypot(q[0] - pts[i - 1][0], q[1] - pts[i - 1][1]); const [u, v] = normal(pts, i, closed), k = by(along, i / (pts.length - 1)); return [q[0] + u * k, q[1] + v * k] }) }
/** Goes on a little past both ends. */
export function past(pts, before, after) {
  const go = (a, b, by) => { const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; return [b[0] + ((b[0] - a[0]) / l) * by, b[1] + ((b[1] - a[1]) / l) * by] }
  const k = Math.min(3, pts.length - 1)
  return [...(before ? [go(pts[k], pts[0], before)] : []), ...pts, ...(after ? [go(pts.at(-1 - k), pts.at(-1), after)] : [])]
}
/** The outline of a stroke that's as wide as `wide(0..1, direction)` says along the way. */
export function ribbon(pts, wide) {
  const left = [], right = [], n = pts.length
  for (let i = 0; i < n; i++) {
    const [u, v] = normal(pts, i, false), w = Math.max(0.02, wide(i / (n - 1), Math.atan2(-u, v))) / 2
    left.push([pts[i][0] + u * w, pts[i][1] + v * w]); right.push([pts[i][0] - u * w, pts[i][1] - v * w])
  }
  return [...left, ...right.reverse()]
}
/** Fewer points, nowhere further off than `off`. */
export function thin(pts, off) {
  if (pts.length < 3) return pts
  const keep = new Uint8Array(pts.length), todo = [[0, pts.length - 1]]
  keep[0] = keep[pts.length - 1] = 1
  while (todo.length) {
    const [a, b] = todo.pop(), [x, y] = pts[a], dx = pts[b][0] - x, dy = pts[b][1] - y, l = Math.hypot(dx, dy)
    let far = 0, at = 0
    for (let i = a + 1; i < b; i++) { const d = l ? Math.abs((pts[i][0] - x) * dy - (pts[i][1] - y) * dx) / l : Math.hypot(pts[i][0] - x, pts[i][1] - y); if (d > far) { far = d; at = i } }
    if (far > off) { keep[at] = 1; todo.push([a, at], [at, b]) }
  }
  return pts.filter((_, i) => keep[i])
}
const tidy = (v, k) => { const s = String(Math.round(v * k) / k); return s === '-0' ? '0' : s.replace(/^(-?)0\./, '$1.') }
/** Numbers side by side with as little between them as SVG allows. */
export const pack = (list, k) => list.map((v) => tidy(v, k)).reduce((s, v) => s + (s && !v.startsWith('-') && !(v.startsWith('.') && /\.\d*$/.test(s.split(/[ -]/).at(-1))) ? ' ' : '') + v, '')
/** Points as a smooth curve through the middle of each pair, which is short to write and never kinks. */
export function smooth(pts, closed = false, digits = 2) {
  const k = 10 ** digits, mid = (a, b) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]
  if (pts.length < 3) return `M${pack(pts[0], k)}L${pack(pts.at(-1), k)}`
  let s = '', at
  const q = (c, e) => { s += `q${pack([c[0] - at[0], c[1] - at[1], e[0] - at[0], e[1] - at[1]], k)}`; at = [at[0] + Math.round((e[0] - at[0]) * k) / k, at[1] + Math.round((e[1] - at[1]) * k) / k] }
  const start = (o) => { at = o.map((v) => Math.round(v * k) / k); s = `M${pack(at, k)}` }
  if (closed) { start(mid(pts.at(-1), pts[0])); pts.forEach((p, i) => q(p, mid(p, pts[(i + 1) % pts.length]))); return s + 'z' }
  start(pts[0]); for (let i = 1; i < pts.length - 1; i++) q(pts[i], i === pts.length - 2 ? pts.at(-1) : mid(pts[i], pts[i + 1]))
  return s
}
/** The same, with straight lines. */
export const straight = (pts, closed = false, digits = 2) => { const k = 10 ** digits; return `M${pts.map((p) => pack(p, k)).join('L')}${closed ? 'z' : ''}` }

// ---------------------------------------------------------------- three hands

/** A dip pen: never quite straight, a bit past the corners, thinner where it starts and where it leaves the page. */
export function pen(d, seed, { width = 1.55, wobble = 0.26, over = 0.45, even = 0.5, vary = 0.28, off = 0.05, digits = 2, reach = 5 } = {}) {
  const r = chance(seed)
  return trace(d, even).flatMap((s) => strokes(s)).map((s, n) => {
    const w1 = wander(`${seed} ${n} a`), w2 = wander(`${seed} ${n} b`), long = length(s.pts), calm = Math.min(1, long / 6)
    let pts = s.pts
    if (s.closed) { const from = Math.floor(r() * pts.length * 0.9), lap = Math.ceil(pts.length * r.from(0.05, 0.1)), ring = pts.slice(0, -1); pts = Array.from({ length: ring.length + lap }, (_, i) => ring[(i + from) % ring.length]) }
    pts = past(pts, s.closed ? 0 : over * r.from(0.1, 1) * calm, s.closed ? 0 : over * r.from(0.2, 1.1) * calm)
    const drift = s.closed ? r.from(0.25, 0.5) : 0
    pts = sway(pts, (at, t) => w1(at / reach) * wobble * calm + drift * (t - 0.5) * 1.1)
    const shape = ribbon(pts, (t) => width * (0.72 + vary * w2(t * long / 4) + 0.28 * Math.min(1, t * long / 1.6, (1 - t) * long / 2.2)))
    return smooth(thin(shape, off), true, digits)
  }).join('')
}
/** A soft brush full of ink: it lands heavily, is wide going down and thin going across, and ends in a point. */
export function brush(d, seed, { width = 2.5, wobble = 0.22, even = 0.5, tail = 0.35, off = 0.05, digits = 2, sharp = 1 } = {}) {
  const r = chance(seed)
  return trace(d, even).flatMap((s) => strokes(s, sharp)).map((s, n) => {
    const w1 = wander(`${seed} ${n} a`), w2 = wander(`${seed} ${n} b`), long = length(s.pts), calm = Math.min(1, long / 7)
    let pts = s.pts
    if (s.closed) { const from = Math.floor(r() * pts.length), ring = pts.slice(0, -1); pts = Array.from({ length: Math.round(ring.length * r.from(0.93, 0.98)) }, (_, i) => ring[(i + from) % ring.length]) }
    pts = sway(pts, (at) => w1(at / 7) * wobble * calm)
    const end = Math.min(3.2, long * 0.45)
    const shape = ribbon(pts, (t, a) => {
      const slant = 0.72 + 0.42 * Math.abs(Math.sin(a - 0.6)), from = t * long, to = (1 - t) * long
      return width * slant * (1 + 0.14 * w2(from / 3)) * Math.min(1, 0.55 + from / 0.9) * (1 + 0.2 * Math.max(0, 1 - from / 1.6)) * Math.min(1, tail + (1 - tail) * (to / end) ** 0.7)
    })
    return smooth(thin(shape, off), true, digits)
  }).join('')
}
/** A star with four points. */
export const star = (x, y, r, pinch = 0.2, digits = 2) => {
  const k = r * pinch, n = (v) => tidy(v, 10 ** digits), q = (cx, cy, ex, ey) => `Q${n(cx)} ${n(cy)} ${n(ex)} ${n(ey)}`
  return `M${n(x)} ${n(y - r)}${q(x + k, y - k, x + r, y)}${q(x + k, y + k, x, y + r)}${q(x - k, y + k, x - r, y)}${q(x - k, y - k, x, y - r)}z`
}
/** Where a line ends or turns sharply. */
export const joints = (d) => trace(d, 0.5).flatMap((s) => { const cut = s.pts.filter((_, i) => i && i < s.pts.length - 1 && bend(s.pts, i) > 0.75); return s.closed ? cut : [s.pts[0], ...cut, s.pts.at(-1)] })
