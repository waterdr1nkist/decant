// Draws E-Ink: an e-reader's pictures, dots, icons and letters. A reader shows a picture in very few greys and lets dots make up the rest, so that's how these are made:
// things on a table are lit and shaded as a photograph would be, and then every speck of it is decided on by itself, ink or paper. Nothing here is a picture from somewhere else.
// The pictures go into eink.art.css as masks, one for the ink and one for the liquid, so they take on any colour. The icons go into icons/ink.json, and the logo into eink.logo.ts.
// Run it with the names of some pictures to draw only those again.
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { deflateSync } from 'node:zlib'
import { trace } from './pen.mjs'

const only = process.argv.slice(2)
const clamp = (v, a = 0, b = 1) => Math.max(a, Math.min(b, v))

// ---------------------------------------------------------------- a studio: turned things and boxes on a table, by a window on the left

const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], unit = (a) => { const l = Math.hypot(...a); return [a[0] / l, a[1] / l, a[2] / l] }
/** An outline with soft corners: each point is x, y and how far round it starts to bend. */
function soft(points) {
  const out = []
  points.forEach(([x, y, q = 0], i) => {
    const a = points[i - 1], b = points[i + 1]
    if (!q || !a || !b) return out.push([x, y])
    const la = Math.hypot(a[0] - x, a[1] - y), lb = Math.hypot(b[0] - x, b[1] - y), t = Math.min(q, la / 2, lb / 2), p = [x + ((a[0] - x) / la) * t, y + ((a[1] - y) / la) * t], r = [x + ((b[0] - x) / lb) * t, y + ((b[1] - y) / lb) * t]
    for (let k = 0; k <= 10; k++) { const s = k / 10, m = 1 - s; out.push([m * m * p[0] + 2 * m * s * x + s * s * r[0], m * m * p[1] + 2 * m * s * y + s * s * r[1]]) }
  })
  return out
}
// How far it is to an outline is worked out once, on a grid, and looked up after that.
const CELL = 0.012, PAD = 0.3
function table(poly) {
  const R = Math.max(...poly.map((p) => p[0])), Y0 = Math.min(...poly.map((p) => p[1])), Y1 = Math.max(...poly.map((p) => p[1])), y0 = Y0 - PAD
  const w = Math.ceil((R + PAD) / CELL) + 2, h = Math.ceil((Y1 - Y0 + 2 * PAD) / CELL) + 2, d = new Float32Array(w * h)
  for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) {
    const x = i * CELL, y = y0 + j * CELL
    let best = 1e9, inside = false
    for (let k = 0, m = poly.length - 1; k < poly.length; m = k++) {
      const [ax, ay] = poly[m], [bx, by] = poly[k], ex = bx - ax, ey = by - ay
      // The line it's turned about isn't a side of it.
      if (ax > 1e-6 || bx > 1e-6) { const t = clamp(((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey || 1)); best = Math.min(best, (x - ax - ex * t) ** 2 + (y - ay - ey * t) ** 2) }
      if (ay > y !== by > y && x < (ex * (y - ay)) / ey + ax) inside = !inside
    }
    d[j * w + i] = Math.sqrt(best) * (inside ? -1 : 1)
  }
  return { d, w, h, y0, R, Y0, Y1 }
}
function reach(t, r, y) {
  const fx = r / CELL, fy = (y - t.y0) / CELL, cx = clamp(fx, 0, t.w - 1.001), cy = clamp(fy, 0, t.h - 1.001), i = cx | 0, j = cy | 0, u = cx - i, v = cy - j, o = j * t.w + i, d = t.d
  return (d[o] * (1 - u) + d[o + 1] * u) * (1 - v) + (d[o + t.w] * (1 - u) + d[o + t.w + 1] * u) * v + Math.hypot(fx - cx, fy - cy) * CELL
}
/** How something is turned: about x, then y, then z, in degrees. */
function tip(ax, ay, az) {
  const r = Math.PI / 180, [cx, sx, cy, sy, cz, sz] = [ax, ay, az].flatMap((a) => [Math.cos(a * r), Math.sin(a * r)])
  return [cz * cy, sz * cy, -sy, cz * sy * sx - sz * cx, sz * sy * sx + cz * cx, cy * sx, cz * sy * cx + sz * sx, sz * sy * cx - cz * sx, cy * cx]
}
// What can be put on the table. `tone` is how light it is, a number or what it is at some spot of it. `gloss` is how it shines.
const turned = (points, x, z, more = {}) => { const t = table(soft(points)); return { far: (q) => reach(t, Math.hypot(q[0], q[2]), q[1]), size: [t.R, t.Y0, t.Y1], x, y: 0, z, ...more } }
const block = (w, h, d, x, y, z, more = {}) => {
  const q = more.round ?? 0.012, [a, b, c] = [w / 2 - q, h / 2 - q, d / 2 - q]
  return { far: (p) => { const u = Math.abs(p[0]) - a, v = Math.abs(p[1]) - b, s = Math.abs(p[2]) - c; return Math.hypot(Math.max(u, 0), Math.max(v, 0), Math.max(s, 0)) + Math.min(Math.max(u, v, s), 0) - q }, size: [Math.hypot(w, d) / 2, -h / 2, h / 2], x, y: y + h / 2, z, ...more }
}
/** Anything else: `far` is how far it is to it, and `size` how wide it is round its middle, and from where to where it goes. */
const made = (far, size, x, y, z, more = {}) => ({ far, size, x, y, z, ...more })
/** A rod from one end to the other. */
const rod = (p, a, b, r) => { const ab = sub(b, a), ap = sub(p, a), t = clamp(dot(ap, ab) / dot(ab, ab)); return Math.hypot(ap[0] - ab[0] * t, ap[1] - ab[1] * t, ap[2] - ab[2] * t) - r }

const PITCH = (11 * Math.PI) / 180, FAR = 9, BACK = -1.55, SUN = unit([-0.62, 0.78, 0.5])
/** Looks at the table from a little above, and says for every speck how light it is by day and by night, how much of it is liquid, and whose it is. */
function photograph(things, { w, h, scale, x0 = 0, y0 = 0.62, fine = 2 }) {
  const cp = Math.cos(PITCH), sp = Math.sin(PITCH), eye = [x0, y0 + sp * FAR, cp * FAR]
  things.forEach((o, i) => {
    o.n = i + 1
    const mid = (o.size[1] + o.size[2]) / 2, m = o.m
    // Each in a ball, so that most of them can be passed over.
    o.ball = Math.hypot(o.size[0], (o.size[2] - o.size[1]) / 2) + 0.02
    o.at = m ? [o.x + m[3] * mid, o.y + m[4] * mid, o.z + m[5] * mid] : [o.x, o.y + mid, o.z]
  })
  const own = (o, p) => { const x = p[0] - o.x, y = p[1] - o.y, z = p[2] - o.z, m = o.m; return m ? [m[0] * x + m[1] * y + m[2] * z, m[3] * x + m[4] * y + m[5] * z, m[6] * x + m[7] * y + m[8] * z] : [x, y, z] }
  const far = (o, p) => o.far(own(o, p)), on = (p, d, t) => [p[0] + d[0] * t, p[1] + d[1] * t, p[2] + d[2] * t]
  const span = (o, p, d, more = 0) => { const q = sub(p, o.at), b = dot(q, d), k = b * b - dot(q, q) + (o.ball + more) ** 2; if (k < 0) return null; const s = Math.sqrt(k); return s - b < 0 ? null : [Math.max(0, -b - s), s - b] }
  function meet(p, d, list) {
    let best = 30, who = null
    for (const o of list) {
      const s = span(o, p, d)
      if (!s || s[0] > best) continue
      for (let i = 0, t = s[0]; i < 110 && t < s[1] && t < best; i++) { const k = far(o, on(p, d, t)); if (k < 0.0012) { best = t; who = o; break } t += Math.max(0.0015, k * 0.92) }
    }
    return who && { t: best, o: who }
  }
  const facing = (o, p) => { const e = 0.004, f = (x, y, z) => far(o, [p[0] + x, p[1] + y, p[2] + z]); return unit([f(e, 0, 0) - f(-e, 0, 0), f(0, e, 0) - f(0, -e, 0), f(0, 0, e) - f(0, 0, -e)]) }
  /** How much of the window can be seen from here. A shadow is softer the further it falls, and glass lets most of it through. */
  function lit(p, n) {
    const at = on(p, n, 0.01)
    let k = 1
    for (const o of things) {
      if (o.inside) continue
      const s = span(o, at, SUN, 0.35)
      if (!s) continue
      let m = 1
      for (let i = 0, t = Math.max(0.01, s[0]); i < 48 && t < s[1]; i++) { const f = far(o, on(at, SUN, t)); m = Math.min(m, 0.5 + (0.5 * f) / (0.13 * t + 0.004)); if (m <= 0) break; t += clamp(Math.abs(f) * 0.8, 0.012, 0.1) }
      m = Math.max(0, m)
      k *= 1 - (1 - m * m * (3 - 2 * m)) * (o.glass ? 0.42 : 1)
    }
    return k
  }
  /** How open it is here. Corners and narrow gaps are dark. */
  function open(p, n) {
    let a = 0, much = 1
    for (let i = 1; i <= 5; i++) {
      const s = 0.025 * i * i + 0.01, q = on(p, n, s)
      let d = Math.max(0, q[1])
      for (const o of things) if (Math.hypot(...sub(q, o.at)) - o.ball < d) d = Math.min(d, Math.max(0, far(o, q)))
      a += Math.max(0, s - d) * much; much *= 0.62
    }
    return Math.max(0, 1 - a * 2.6)
  }
  const shine = (n, d, sharp) => { const k = dot(n, SUN) * 2; return Math.max(0, -dot([n[0] * k - SUN[0], n[1] * k - SUN[1], n[2] * k - SUN[2]], d)) ** sharp }
  function see(p, d, list, deep = 0) {
    const hit = meet(p, d, list), t = d[1] < 0 ? -p[1] / d[1] : 1e9
    if (!hit || t < hit.t) {
      const q = on(p, d, t)
      if (t > 40 || q[2] < BACK) return { day: 1, night: 0, pour: 0, id: 0, t: 1e9 }
      const s = lit(q, [0, 1, 0]), a = open(q, [0, 1, 0])
      return { day: (0.5 + 0.5 * s) * (0.3 + 0.7 * a), night: 0.03 + 0.5 * s * a, pour: 0, id: -1, t, z: q[2] }
    }
    const { o } = hit, q = on(p, d, hit.t), n = facing(o, q), s = lit(q, n), a = open(q, n), face = Math.max(0, -dot(n, d)), rim = (1 - face) ** 2.4
    if (o.glass && deep < 3) {
      // Straight on through, to what's in it and what's behind it. Its sides are seen edge on, so they're dark.
      const rest = see(on(q, d, 0.02), d, things.filter((x) => x !== o), deep + 1), glint = Math.min(1, (shine(n, d, 60) + 0.5 * shine(n, d, 14)) * s), side = Math.max(0, 1 - face * 1.9)
      return { ...rest, day: Math.min(1, rest.day * (1 - 0.62 * rim - 0.5 * side * side) * 0.97 + glint * 0.9), night: Math.min(1, rest.night * 0.85 + 0.55 * rim * (0.67 - 0.33 * n[0]) + glint * 1.1), pour: rest.pour * (1 - glint), id: o.n, t: hit.t, n, clear: true }
    }
    if (o.liquid) {
      // Light goes into it on one side and comes out on the other, so that's where it's brightest. The top of it is a mirror.
      const top = n[1] > 0.9, glow = 0.44 + 0.36 * n[0] - 0.32 * rim
      return { day: top ? 0.74 : Math.max(0.08, glow), night: top ? 0.62 : Math.max(0.12, glow * 0.95), pour: 1, id: o.n, t: hit.t, n }
    }
    const tone = typeof o.tone === 'function' ? o.tone(own(o, q), n) : o.tone ?? 0.85, glint = (o.gloss ?? 0) * shine(n, d, o.sharp ?? 26) * s, lam = Math.max(0, dot(n, SUN)), wrap = Math.max(0, (dot(n, SUN) + 0.35) / 1.35)
    return {
      day: Math.min(1, tone * (0.3 * a + 0.05 * a * (1 + n[1]) + 0.74 * wrap * s * (0.4 + 0.6 * a)) + glint),
      night: Math.min(1, tone * (0.05 * a + 0.95 * lam * s * (0.5 + 0.5 * a)) + glint + 0.28 * rim * Math.max(0, -n[0]) * tone), pour: 0, id: o.n, t: hit.t, n,
    }
  }
  const N = w * h, pic = { w, h, day: new Float32Array(N), night: new Float32Array(N), pour: new Float32Array(N), id: new Int16Array(N), lid: new Float32Array(N), t: new Float32Array(N), z: new Float32Array(N), clear: new Uint8Array(N) }
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const i = y * w + x
    for (let k = 0; k < fine * fine; k++) {
      const u = (x + ((k % fine) + 0.5) / fine - w / 2) / scale, v = (h / 2 - y - (((k / fine) | 0) + 0.5) / fine) / scale, s = see(eye, unit([u, -sp * FAR + cp * v, -cp * FAR - sp * v]), things), part = 1 / (fine * fine)
      pic.day[i] += s.day * part; pic.night[i] += s.night * part; pic.pour[i] += s.pour * part
      if (!k) { pic.id[i] = s.id; pic.t[i] = s.t; pic.lid[i] = s.n ? dot(s.n, SUN) : 0; pic.z[i] = s.z ?? 0; pic.clear[i] = s.clear ? 1 : 0 }
    }
  }
  return pic
}

// ---------------------------------------------------------------- dots

/** In what order the specks of a square turn from paper to ink, so that at every stage they keep out of each other's way: void and cluster. */
function scatter(n, seed = 5) {
  const N = n * n, G = [], on = new Uint8Array(N), near = new Float64Array(N), rank = new Int32Array(N), first = Math.floor(N / 10)
  for (let y = -6; y <= 6; y++) for (let x = -6; x <= 6; x++) G.push([x, y, Math.exp(-(x * x + y * y) / 4.5)])
  const put = (i, s) => { on[i] = s > 0 ? 1 : 0; for (const [x, y, g] of G) near[((((i / n) | 0) + y + n) % n) * n + (((i % n) + x + n) % n)] += s * g }
  const pick = (want) => { let best = -1, e = Infinity; for (let i = 0; i < N; i++) if (on[i] === want) { const v = want ? -near[i] : near[i]; if (v < e) { e = v; best = i } } return best }
  const dice = () => (seed = (seed * 16807) % 2147483647) / 2147483647
  for (let c = 0; c < first;) { const i = (dice() * N) | 0; if (!on[i]) { put(i, 1); c++ } }
  for (;;) { const c = pick(1); put(c, -1); const v = pick(0); put(v, 1); if (c === v) break }
  const [keep, was] = [on.slice(), near.slice()]
  for (let r = first - 1; r >= 0; r--) { const c = pick(1); put(c, -1); rank[c] = r }
  on.set(keep); near.set(was)
  for (let r = first; r < N; r++) { const v = pick(0); put(v, 1); rank[v] = r }
  return rank
}
const SIDE = 64, RANK = scatter(SIDE), blue = (x, y) => (RANK[(y & 63) * SIDE + (x & 63)] + 0.5) / (SIDE * SIDE)

const CRC = Uint32Array.from({ length: 256 }, (_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0 })
const crc = (b) => { let c = 0xffffffff; for (const x of b) c = CRC[(c ^ x) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0 }
const chunk = (name, data) => { const b = Buffer.alloc(12 + data.length); b.writeUInt32BE(data.length); b.write(name, 4, 'latin1'); Buffer.from(data).copy(b, 8); b.writeUInt32BE(crc(b.subarray(4, 8 + data.length)), 8 + data.length); return b }
/** A picture that's black where it's anything at all, `alpha` of it. `at` says which one a speck has. */
function png(w, h, alpha, at) {
  const bits = alpha.length <= 2 ? 1 : 2, row = Math.ceil((w * bits) / 8), raw = Buffer.alloc((row + 1) * h), head = Buffer.alloc(13)
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) raw[y * (row + 1) + 1 + ((x * bits) >> 3)] |= at(x, y) << (8 - bits - ((x * bits) & 7))
  head.writeUInt32BE(w, 0); head.writeUInt32BE(h, 4); head[8] = bits; head[9] = 3
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('PLTE', alpha.flatMap(() => [0, 0, 0])), chunk('tRNS', alpha), chunk('IDAT', deflateSync(raw, { level: 9 })), chunk('IEND', [])])
}

const ROWS = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5]
/** From a photograph to specks. By day it's ink on paper, by night it's light on ink. Each comes as what's ink and what's liquid. */
function engrave(pic, { wide = true, above = false } = {}) {
  const { w, h } = pic, at = (x, y) => y * w + x
  // In a small picture scattered specks look like dirt. There they're in rows, and the light is harder.
  const turn = wide ? blue : (x, y) => (ROWS[(y & 3) * 4 + (x & 3)] + 0.5) / 16, hard = (v) => (wide ? v : clamp(0.5 + (v - 0.5) * 1.75))
  // The table goes over into the paper before the picture ends, so it has no edge anywhere.
  const fade = (x, y) => (wide ? clamp((1 - Math.abs((x + 0.5) / w - 0.5) * 2) * 2.6) * clamp((h - y) / (h * 0.16)) : 1)
  const whose = (i) => (pic.id[i] > 0 ? pic.id[i] : 0)
  // A line round everything, so that pale things stand out from the paper. Only on the nearer of two, and one speck thick.
  const round = (x, y) => { const i = at(x, y), me = whose(i); return me > 0 && [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([a, b]) => { const X = x + a, Y = y + b; if (X < 0 || Y < 0 || X >= w || Y >= h) return false; const j = at(X, Y); return whose(j) !== me && pic.t[j] > pic.t[i] + 0.001 }) }
  // Where the table ends behind it all. It's a rule, as on the rest of the page.
  const rule = (x, y) => { const i = at(x, y); return wide && y > 0 && pic.id[i] === -1 && pic.id[at(x, y - 1)] === 0 && fade(x, 0) > blue(x, y) }
  const day = (x, y) => { const i = at(x, y), v = pic.id[i] === -1 ? (wide ? 1 - (1 - pic.day[i]) * fade(x, y) : Math.min(1, pic.day[i] * 1.25)) : pic.day[i]; return hard(clamp(1.06 - 1.1 * v ** 0.85)) }
  const night = (x, y) => { const i = at(x, y); return hard(clamp((pic.id[i] === -1 ? pic.night[i] * fade(x, y) * (wide ? 0.85 : 0.6) : pic.night[i]) ** 0.85 * 1.04)) }
  return {
    ink: (x, y) => { const i = at(x, y); if (round(x, y) || rule(x, y)) return 1; const p = pic.pour[i]; return day(x, y) - p * 0.42 > turn(x, y) ? 1 : 0 },
    // The specks between the ink ones, so the two never lie on top of each other.
    pour: (x, y) => { const i = at(x, y), p = pic.pour[i]; return p > 0.3 && !round(x, y) && day(x, y) - p * 0.42 <= turn(x, y) && day(x, y) + 0.12 > turn(x, y) ? 1 : 0 },
    ink2: (x, y) => { const i = at(x, y); if (round(x, y) && (pic.clear[i] || pic.lid[i] > -0.05)) return 1; return pic.pour[i] < 0.3 && night(x, y) > turn(x, y) ? 1 : 0 },
    pour2: (x, y) => { const i = at(x, y); return pic.pour[i] >= 0.3 && !(round(x, y) && pic.clear[i]) && night(x, y) + 0.1 > turn(x, y) ? 1 : 0 },
  }
}

// ---------------------------------------------------------------- what's on the table

/** A bottle: how wide, how high, how wide its neck, and where its shoulders start. */
const bottle = (R, H, neck, s, lip = 0.1) => [[0, 0], [R, 0, 0.08], [R, H * (1 - s), 0.24], [neck, H * (1 - s * 0.42), 0.14], [neck, H - lip, 0.015], [neck + 0.045, H - lip, 0.02], [neck + 0.045, H, 0.02], [0, H]]
/** What's in it, up to a height. */
function filling(R, H, neck, s, level, wall = 0.045) {
  const in_ = R - wall, low = H * (1 - s), high = H * (1 - s * 0.42), top = H * level
  if (top <= low) return [[0, wall], [in_, wall, 0.07], [in_, top, 0.004], [0, top]]
  const k = clamp((top - low) / (high - low)), at = in_ + (neck - wall - in_) * k
  return [[0, wall], [in_, wall, 0.07], [in_, low, 0.2], [at, top, 0.004], [0, top]]
}
const full = (R, H, neck, s, level, x, z, more = {}) => [turned(bottle(R, H, neck, s), x, z, { glass: true, ...more }), turned(filling(R, H, neck, s, level), x, z, { liquid: true, inside: true })]
const plain = (R, H, neck, s, x, z, tone, more = {}) => turned(bottle(R, H, neck, s), x, z, { tone, ...more })
const disc = (p, r, half) => { const a = Math.hypot(p[0], p[1]) - r, b = Math.abs(p[2]) - half; return Math.hypot(Math.max(a, 0), Math.max(b, 0)) + Math.min(Math.max(a, b), 0) }
/** A reel for film, facing us: two plates with holes in them, and the film between. */
const reel = (R, x, y, z, m, more = {}) => made((p) => {
  const thick = 0.075, plate = Math.abs(Math.abs(p[2]) - thick) - 0.012, a = Math.hypot(p[0], p[1])
  let hole = Math.hypot(p[0], p[1]) - R * 0.09
  for (let i = 0; i < 5; i++) { const t = (i / 5) * Math.PI * 2 + 0.3; hole = Math.min(hole, Math.hypot(p[0] - Math.cos(t) * R * 0.56, p[1] - Math.sin(t) * R * 0.56) - R * 0.235) }
  const side = Math.max(a - R, plate, -hole) - 0.006, film = Math.max(a - R * 0.9, Math.abs(p[2]) - thick + 0.02)
  return Math.min(side, film)
}, [R * 1.02, -R, R], x, y, z, { m, tone: (p) => (Math.abs(p[2]) > 0.06 ? 0.92 : 0.2), gloss: 0.25, ...more })
const can = (R, h, x, y, z, tone) => turned([[0, 0], [R, 0, 0.01], [R, h * 0.46, 0.005], [R + 0.018, h * 0.46, 0.005], [R + 0.018, h, 0.03], [R * 0.72, h, 0.01], [R * 0.7, h - 0.012, 0.01], [0, h - 0.012]], x, z, { y, tone, gloss: 0.3 })

/** A paper label round a bottle, with `what` printed on it: 1 is ink, at so many radians from the front and so high. */
const label = (R, y0, y1, x, z, what, more = {}) => turned([[R - 0.01, y0], [R + 0.008, y0], [R + 0.008, y1], [R - 0.01, y1]], x, z, { tone: (p) => (what(Math.atan2(p[0], p[2]), p[1]) ? 0.12 : 0.97), ...more })
/** Lines of print that can't be read: how high the first is, how far apart they are, and how long each is. */
const print = (top, step, long) => (a, y) => { const k = (top - y) / step, i = Math.floor(k); return i >= 0 && i < long.length && k - i < 0.42 && Math.abs(a) < long[i] }
const pips = (n, y, R) => (a, h) => Array.from({ length: n }, (_, i) => Math.hypot(a * R - (i - (n - 1) / 2) * 0.115, h - y)).some((d) => d < 0.036)
/** A book lying down, its pages towards us. */
const book = (w, h, d, x, y, z, turn, cover) => block(w, h, d, x, y, z, { m: tip(0, turn, 0), round: 0.008, tone: (p) => (Math.abs(p[1]) > h / 2 - 0.02 || p[0] < 0.03 - w / 2 ? cover : Math.abs(((p[1] * 60) % 1) + 1) % 1 > 0.75 ? 0.55 : 0.98) })
const SCENES = {
  // The same liquid in different shapes.
  convert: { at: { y0: 0.7 }, things: () => [
    plain(0.3, 1.5, 0.1, 0.42, -1.05, -0.25, 0.97), ...full(0.34, 1.02, 0.15, 0.36, 0.5, -0.42, 0.1), plain(0.27, 1.3, 0.11, 0.5, 0.2, -0.28, 0.3, { gloss: 0.55 }), ...full(0.36, 0.72, 0.26, 0.16, 0.66, 0.72, 0.12), plain(0.2, 0.95, 0.07, 0.46, 1.22, -0.2, 0.72),
  ] },
  // A lot of it, and the little that will do.
  compress: { at: { y0: 0.7 }, things: () => [
    ...full(0.62, 1.42, 0.17, 0.5, 0.56, -0.72, -0.1),
    turned([[0, 0.01], [0.43, 0.01], [0.45, 0.05, 0.01], [0.075, 0.44, 0.06], [0.05, 0.78, 0.01], [0, 0.78]], 0.36, 0.05, { tone: 0.62, gloss: 0.7, sharp: 18 }),
    ...full(0.17, 0.52, 0.075, 0.34, 0.6, 1.1, 0.16), turned([[0, 0.5], [0.09, 0.5, 0.01], [0.1, 0.62, 0.02], [0, 0.62]], 1.1, 0.16, { tone: 0.55 }),
  ] },
  // Something comes down from above, drop by drop.
  download: { at: { y0: 0.76 }, above: true, things: () => [
    made((p) => Math.min(rod(p, [0, 1.3, 0], [0, 2.4, 0], 0.06), Math.hypot(Math.max(Math.hypot(p[0], p[2]) - 0.085, 0), Math.max(Math.abs(p[1] - 1.33) - 0.1, 0)) - 0.025, rod(p, [0, 1.1, 0], [0, 1.3, 0], 0.045), Math.hypot(Math.max(Math.hypot(p[0], p[2]) - 0.05, 0), Math.max(Math.abs(p[1] - 1.1) - 0.02, 0)) - 0.015, rod(p, [0, 1.34, 0], [0.3, 1.34, 0], 0.024), rod(p, [0.3, 1.2, 0], [0.3, 1.48, 0], 0.028), Math.hypot(p[0] - 0.3, p[1] - 1.2, p[2]) - 0.042, Math.hypot(p[0] - 0.3, p[1] - 1.48, p[2]) - 0.042), [0.4, 1.0, 2.5], 0, 0, 0, { tone: 0.55, gloss: 0.9, sharp: 20 }),
    turned([[0, 0.8], [0.034, 0.815, 0.02], [0.034, 0.85, 0.03], [0.004, 0.93], [0, 0.94]], 0, 0, { liquid: true }),
    ...full(0.37, 0.72, 0.29, 0.14, 0.5, 0, 0.05), plain(0.2, 1.12, 0.075, 0.46, -0.78, -0.25, 0.95), plain(0.16, 0.62, 0.06, 0.42, -1.16, 0.1, 0.3, { gloss: 0.5 }), plain(0.27, 0.86, 0.12, 0.4, 0.84, -0.2, 0.42, { gloss: 0.5 }), can(0.17, 0.2, 1.3, 0, 0.14, 0.85),
  ] },
  // A reel, its cans, and the end of the film.
  video: { at: { y0: 0.66 }, things: () => [
    reel(0.64, -0.62, 0.64, -0.12, tip(-4, -16, 0)),
    made((p) => { const f = Math.sin(p[0] * 4.6) * 0.13, k = Math.cos(p[0] * 4.6) * 0.6, a = Math.abs(p[2] - f) / Math.hypot(1, k) - 0.006; return Math.max(a, Math.abs(p[1] - 0.085) - 0.085, Math.abs(p[0]) - 0.78) * 0.85 }, [0.85, 0, 0.18], 0.16, 0, 0.5, { tone: (p) => { const s = p[0] * 9, e = Math.abs(p[1] - 0.085); return e > 0.056 ? (((s * 2.4) % 1) + 1) % 1 > 0.5 ? 0.95 : 0.1 : (((s % 1) + 1) % 1) > 0.14 ? 0.8 : 0.1 } }),
    can(0.42, 0.17, 0.58, 0, -0.25, 0.9), can(0.42, 0.17, 0.62, 0.17, -0.27, 0.35), can(0.36, 0.15, 0.56, 0.34, -0.24, 0.85), ...full(0.17, 0.8, 0.07, 0.42, 0.5, 1.3, -0.05),
  ] },
  // Blown across or struck, a bottle has a note, and what's in it says which.
  sound: { at: { y0: 0.66 }, things: () => [
    ...[0.2, 0.36, 0.52, 0.6, 0.46, 0.3, 0.16].flatMap((l, i) => full(0.145, 1.06, 0.062, 0.4, l, (i - 3) * 0.37, -0.1)),
    made((p) => Math.min(rod(p, [-0.62, 0, 0], [0.5, 0, 0], 0.013), Math.hypot(p[0] + 0.62, p[1], p[2]) - 0.062), [0.72, -0.07, 0.07], 0.16, 0.055, 0.42, { m: tip(0, 9, 1.5), tone: 0.45, gloss: 0.3 }),
  ] },
  photo: { at: { y0: 0.62 }, things: () => [
    block(1.06, 0.62, 0.34, -0.36, 0, -0.06, { round: 0.06, tone: (p) => (p[1] > 0.15 ? 0.95 : p[1] > 0.13 ? 0.1 : 0.2 + 0.12 * (Math.sin(p[0] * 190) * Math.sin(p[1] * 190) > 0 ? 1 : 0)), gloss: 0.15 }),
    block(0.3, 0.13, 0.24, -0.36, 0.6, -0.06, { round: 0.03, tone: (p) => (p[2] > 0.1 && Math.abs(p[0]) < 0.085 && Math.abs(p[1]) < 0.035 ? 0.08 : 0.95) }),
    turned([[0, 0.6], [0.06, 0.6], [0.06, 0.69, 0.01], [0, 0.69]], -0.74, -0.06, { tone: 0.8, gloss: 0.3 }), turned([[0, 0.6], [0.075, 0.6], [0.075, 0.66, 0.01], [0, 0.66]], -0.02, -0.06, { tone: 0.7, gloss: 0.3 }),
    made((p) => { const r = Math.hypot(p[0], p[1]), b = (R, z0, z1) => Math.max(r - R, z0 - p[2], p[2] - z1); return Math.max(Math.min(b(0.27, 0, 0.1), b(0.235, 0.1, 0.24), b(0.255, 0.24, 0.3)) - 0.006, -b(0.19, 0.2, 0.4)) }, [0.3, -0.3, 0.3], -0.36, 0.3, 0.1, { tone: (p) => (Math.hypot(p[0], p[1]) < 0.2 ? 0.06 : p[2] > 0.1 && p[2] < 0.24 ? (Math.sin(Math.atan2(p[1], p[0]) * 44) > 0 ? 0.12 : 0.5) : 0.9), gloss: 0.5 }),
    made((p) => Math.hypot(p[0], p[1], p[2] + 0.16) - 0.245, [0.25, -0.25, 0.25], -0.36, 0.3, 0.12, { tone: 0.05, gloss: 1.4, sharp: 30 }),
    plain(0.22, 1.12, 0.085, 0.4, 0.56, -0.2, 0.26, { gloss: 0.55 }), label(0.22, 0.18, 0.5, 0.56, -0.2, print(0.44, 0.07, [0.5, 0.75, 0.62, 0.7])), ...full(0.27, 0.56, 0.2, 0.18, 0.6, 1.08, 0.08),
  ] },
  // Two of the same. One says everything about itself, and the other nothing.
  clean: { at: { y0: 0.68 }, things: () => [
    ...full(0.3, 1.24, 0.11, 0.42, 0.55, -0.78, -0.05), label(0.3, 0.16, 0.6, -0.78, -0.05, print(0.53, 0.08, [0.45, 0.8, 0.66, 0.8, 0.3])),
    made((p) => Math.min(Math.max(Math.abs(p[0]) - 0.1, Math.abs(p[1]) - 0.15, Math.abs(p[2]) - 0.006, 0.02 - Math.hypot(p[0], p[1] - 0.12)), 9), [0.12, -0.16, 0.16], -0.5, 0.8, 0.14, { m: tip(0, 14, 8), tone: (p) => (Math.abs(p[0]) < 0.07 && p[1] < 0.06 && Math.abs((((p[1] + 1) * 22) % 1) - 0.5) < 0.2 ? 0.1 : 0.97) }),
    made((p) => Math.abs(Math.hypot(p[0], p[2]) - 0.125) + Math.abs(p[1]) * 0.6 - 0.008, [0.15, -0.03, 0.03], -0.78, 0.98, -0.05, { tone: 0.2 }),
    ...full(0.3, 1.24, 0.11, 0.42, 0.55, 0.74, -0.05),
    made((p) => Math.max(Math.abs(p[0]) - 0.27, Math.abs(p[2]) - 0.19, Math.abs(p[1] - 0.012 - 0.09 * Math.max(0, Math.abs(p[0]) - 0.1) ** 1.5) - 0.006) * 0.8, [0.34, 0, 0.1], 0.02, 0, 0.36, { m: tip(0, 12, 0), tone: (p) => (Math.abs((((p[2] + 1) * 13) % 1) - 0.5) < 0.17 && Math.abs(p[0]) < 0.19 && Math.abs(p[2]) < 0.14 ? 0.15 : 0.98) }),
  ] },
  // One, two, three.
  rename: { at: { y0: 0.6 }, things: () => [-0.92, 0, 0.92].flatMap((x, i) => [...full(0.34, [0.92, 1.12, 0.92][i], 0.19, 0.3, [0.46, 0.56, 0.38][i], x, [0.08, -0.12, 0.08][i]), label(0.34, 0.2, 0.44, x, [0.08, -0.12, 0.08][i], pips(i + 1, 0.32, 0.34)), turned([[0, [0.9, 1.1, 0.9][i]], [0.2, [0.9, 1.1, 0.9][i], 0.01], [0.22, [1.03, 1.23, 1.03][i], 0.02], [0, [1.03, 1.23, 1.03][i]]], x, [0.08, -0.12, 0.08][i], { tone: 0.6 })]) },
  // Time, and what there was of everything.
  history: { at: { y0: 0.66 }, things: () => [
    turned([[0, 0], [0.33, 0, 0.02], [0.33, 0.09, 0.02], [0, 0.09]], 0, 0, { tone: 0.5, gloss: 0.3 }), turned([[0, 1.19], [0.33, 1.19, 0.02], [0.33, 1.28, 0.02], [0, 1.28]], 0, 0, { tone: 0.5, gloss: 0.3 }),
    made((p) => Math.min(...[0.5, 2.6, 4.7].map((t) => rod(p, [Math.cos(t) * 0.285, 0.05, Math.sin(t) * 0.285], [Math.cos(t) * 0.285, 1.24, Math.sin(t) * 0.285], 0.022))), [0.32, 0, 1.3], 0, 0, 0, { tone: 0.5, gloss: 0.3 }),
    turned([[0, 0.09], [0.16, 0.09, 0.05], [0.235, 0.2, 0.1], [0.2, 0.42, 0.14], [0.03, 0.64, 0.06], [0.2, 0.86, 0.14], [0.235, 1.08, 0.1], [0.16, 1.19, 0.05], [0, 1.19]], 0, 0, { glass: true }),
    turned([[0, 0.11], [0.15, 0.11, 0.04], [0.205, 0.2, 0.05], [0.19, 0.27], [0, 0.42]], 0, 0, { liquid: true, inside: true }), turned([[0, 0.67], [0.03, 0.69], [0.165, 0.86, 0.06], [0.185, 0.93], [0, 0.88]], 0, 0, { liquid: true, inside: true }), made((p) => Math.hypot(p[0], p[2], Math.max(0, Math.abs(p[1] - 0.54) - 0.13)) - 0.007, [0.02, 0.38, 0.7], 0, 0, 0, { liquid: true, inside: true }),
    ...full(0.24, 1.08, 0.09, 0.44, 0.56, -1.12, -0.12), ...full(0.25, 0.62, 0.17, 0.2, 0.5, -0.62, 0.16), ...full(0.22, 0.86, 0.085, 0.4, 0.3, 0.64, -0.06), ...full(0.25, 0.6, 0.18, 0.2, 0.14, 1.16, 0.08),
  ] },
  // What books are made with.
  pdf: { at: { y0: 0.66 }, things: () => [
    book(1.24, 0.2, 0.86, -0.5, 0, -0.1, 3, 0.16), book(1.08, 0.15, 0.76, -0.47, 0.2, -0.1, -7, 0.72), book(1.0, 0.24, 0.7, -0.54, 0.35, -0.1, 5, 0.34),
    ...full(0.27, 0.42, 0.12, 0.3, 0.52, 0.62, 0.16),
    made((p) => { const t = clamp((p[1] - 0.05) / 1.25), c = 0.16 * t * t, w = t > 0.2 ? 0.105 * Math.sin(Math.PI * ((t - 0.2) / 0.8) ** 0.8) ** 0.6 : 0, x = p[0] - c; return Math.min(Math.max(Math.abs(x + w * 0.25) - w, Math.abs(p[2]) - 0.006, p[1] - 1.3, 0.3 - p[1]) * 0.6, Math.hypot(x, p[2], Math.max(0, p[1] - 1.28, 0.05 - p[1])) - 0.012) }, [0.32, 0, 1.35], 0.62, 0.05, 0.16, { m: tip(0, 10, -17), tone: (p) => { const t = clamp((p[1] - 0.05) / 1.25), x = p[0] - 0.16 * t * t; return Math.abs(x) < 0.014 ? 0.35 : Math.abs((((p[1] - Math.abs(x) * 1.1 + 2) * 26) % 1) - 0.5) < 0.16 ? 0.6 : 1 } }),
    plain(0.17, 0.78, 0.07, 0.44, 1.18, -0.22, 0.93),
  ] },
}
const PLATES = {
  clips: { at: { y0: 0.5, scale: 46 }, things: () => [reel(0.52, -0.52, 0.53, 0, tip(-4, -14, 0)), can(0.44, 0.19, 0.62, 0, -0.05, 0.92), can(0.44, 0.19, 0.66, 0.19, -0.07, 0.3), can(0.38, 0.17, 0.6, 0.38, -0.05, 0.9)] },
  record: { at: { y0: 0.52, scale: 46 }, things: () => [
    block(0.86, 0.5, 0.32, 0.05, 0.02, 0, { round: 0.04, tone: (p) => (p[0] > 0.08 && p[0] < 0.3 && Math.abs(p[1]) < 0.13 ? 0.95 : 0.14), gloss: 0.3 }), reel(0.27, -0.16, 0.8, 0, tip(0, -6, 0)), reel(0.27, 0.38, 0.8, 0, tip(0, -6, 0)),
    made((p) => Math.min(Math.max(Math.hypot(p[1], p[2]) - 0.15, Math.abs(p[0] + 0.1) - 0.12), Math.max(Math.hypot(p[1], p[2]) - 0.15 - Math.max(0, -p[0] - 0.22) * 0.55, Math.abs(p[0] + 0.33) - 0.12)) - 0.008, [0.5, -0.25, 0.25], -0.4, 0.28, 0, { tone: 0.85, gloss: 0.3 }),
  ] },
}

// ---------------------------------------------------------------- the files

// Each comes large and small, because specks can't be made smaller afterwards. The small one is for low windows.
const SIZES = [['', 600, 236, 126], ['-s', 330, 130, 69.300]], PLATE = [124, 54], home = 'src/look/worlds/', CSS = home + 'eink.art.css'
const was = existsSync(CSS) ? readFileSync(CSS, 'utf8') : '', lines = []
const uri = (b) => 'url(data:image/png;base64,' + b.toString('base64') + ')'
for (const [name, s] of Object.entries({ ...SCENES, ...PLATES })) {
  const wide = name in SCENES, on = wide ? (name === 'convert' ? ':is(.scene.convert, .splash)' : '.scene.' + name) : ":is(nav, main) [data-tool='" + name + "']", head = ":root[data-look='eink'] " + on + ' {'
  const old = was.split('\n').find((l) => l.startsWith(head))
  if (only.length && !only.includes(name) && old) { lines.push(old); continue }
  const all = (wide ? SIZES : [['', ...PLATE, 126]]).flatMap(([size, w, h, scale]) => {
    const e = engrave(photograph(s.things(), { w, h, scale, fine: wide ? 2 : 4, ...s.at }), { wide, above: s.above })
    return [['day', 'ink'], ['day-p', 'pour'], ['night', 'ink2'], ['night-p', 'pour2']].filter(([k]) => wide || !k.endsWith('-p')).map(([k, e_]) => { const b = png(w, h, [0, 255], e[e_]); if (process.env.SHOW) writeFileSync(process.env.SHOW + '/' + name + size + '-' + e_ + '.png', b); return '--' + k + size + ':' + uri(b) })
  })
  lines.push(head + all.join(';') + '}')
  console.log(name, lines.at(-1).length)
}
writeFileSync(CSS, '/* Made by scripts/worlds/eink.mjs. Pictures as masks: what of them is ink and what is liquid (-p), by day and by night, large and small (-s). */\n' + lines.join('\n') + '\n')
// In what order the specks of a square fill, for everything on the page that would be a tint or a shadow elsewhere. Eink.svelte makes its dots from this.
writeFileSync(home + 'eink.json', JSON.stringify({ order: Buffer.from(Uint8Array.from(RANK, (r) => (r * 256) / RANK.length)).toString('base64') }) + '\n')

// ---------------------------------------------------------------- icons

// A reader's icons are little pictures of ink or nothing. These are 48 specks across, drawn from Lucide's shapes with a square nib. What has something in it is solid, with that
// cut out of it. What's empty is grey, and grey is every other speck.
if (!only.length || only.includes('icons')) {
  const names = [...readFileSync('src/look/icons.ts', 'utf8').matchAll(/(\w+) as _\w+/g)].map((m) => m[1]), G = 48
  const kebab = (n) => n.replace(/([a-z])([A-Z])/g, '$1-$2').replace(/([A-Z])([A-Z][a-z])/g, '$1-$2').replace(/([a-zA-Z])(\d)/g, '$1-$2').toLowerCase()
  const LINES = /^(Scissors|Link|Workflow|RotateC|RefreshC|Languages|Palette|Crop)/, SOLID = /^(Play|Pause|Square$|Skip|Step|Star|Sun|Moon|Volume|Zap|Flag|Bookmark|Heart|Pin|Rewind|FastForward|MousePointer|Droplet|Circle$)/
  /** Everything in an icon, as points along it. */
  const parts = (name) => {
    const at = 'node_modules/@lucide/svelte/dist/icons/', to = /from ["']\.\/([\w-]+)\.svelte["']/.exec(readFileSync(at + kebab(name) + '.js', 'utf8')), m = /__iconData = (\{[^\n]*\});/.exec(readFileSync(at + to[1] + '.svelte', 'utf8'))
    return JSON.parse(m[1]).node.flatMap(([tag, a]) => {
      const n = (k) => +(a[k] ?? 0), ring = (x, y, rx, ry) => ['M', x - rx, ' ', y, 'a', rx, ' ', ry, ' 0 1 1 ', 2 * rx, ' 0a', rx, ' ', ry, ' 0 1 1 ', -2 * rx, ' 0z'].join('')
      if (tag === 'path') return trace(a.d, 0.2)
      if (tag === 'circle') return trace(ring(n('cx'), n('cy'), n('r'), n('r')), 0.2)
      if (tag === 'ellipse') return trace(ring(n('cx'), n('cy'), n('rx'), n('ry')), 0.2)
      if (tag === 'line') return trace('M' + n('x1') + ' ' + n('y1') + 'L' + n('x2') + ' ' + n('y2'), 0.2)
      if (tag === 'polyline' || tag === 'polygon') return trace('M' + a.points.trim().replace(/\s+/g, 'L').replace(/,/g, ' ') + (tag === 'polygon' ? 'z' : ''), 0.2)
      const x = n('x'), y = n('y'), w = n('width'), h = n('height'), r = Math.min(+(a.rx ?? a.ry ?? 0), w / 2, h / 2), c = 'a' + r + ' ' + r + ' 0 0 1 '
      return trace(r ? 'M' + (x + r) + ' ' + y + 'h' + (w - 2 * r) + c + r + ' ' + r + 'v' + (h - 2 * r) + c + -r + ' ' + r + 'h' + (2 * r - w) + c + -r + ' ' + -r + 'v' + (2 * r - h) + c + r + ' ' + -r + 'z' : 'M' + x + ' ' + y + 'h' + w + 'v' + h + 'h' + -w + 'z', 0.2)
    }).map((p) => {
      const pts = p.pts.slice(), a = pts[0], b = pts.at(-1), gap = Math.hypot(a[0] - b[0], a[1] - b[1]), closed = pts.length > 8 && (p.closed || gap < 1)
      if (closed) for (let k = 0.2; k < gap; k += 0.2) pts.push([b[0] + ((a[0] - b[0]) * k) / gap, b[1] + ((a[1] - b[1]) * k) / gap])
      let area = 0
      pts.forEach((q, i) => { const r = pts[(i + 1) % pts.length]; area += (q[0] * r[1] - r[0] * q[1]) / 2 })
      return { pts, closed: closed && Math.abs(area) > 6, area: Math.abs(area), dot: pts.length < 4 }
    })
  }
  const within = (p, x, y) => { let c = false; for (let i = 0, j = p.pts.length - 1; i < p.pts.length; j = i++) { const [ax, ay] = p.pts[i], [bx, by] = p.pts[j]; if (ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax) c = !c } return c }
  /** How much of one lies well inside another. */
  const share = (o, p) => o.pts.filter(([x, y]) => within(p, x, y) && p.pts.every(([a, b]) => Math.hypot(a - x, b - y) > 0.95)).length / o.pts.length
  const specks = (f) => Uint8Array.from({ length: G * G }, (_, i) => +f(((i % G) + 0.5) / 2, (((i / G) | 0) + 0.5) / 2))
  const nib = (p, r, off = 0) => specks((x, y) => p.pts.some(([a, b]) => { const u = Math.abs(a + off - x), v = Math.abs(b + off - y); return u < r && v < r && u ** 4 + v ** 4 < r ** 4 }))
  /** Round every patch of ink, a side at a time. Specks that only touch at a corner stay apart. */
  const outline = (on) => {
    const at = (x, y) => x >= 0 && y >= 0 && x < G && y < G && on[y * G + x], next = new Map(), add = (x, y, d) => { const k = y * 64 + x; next.has(k) ? next.get(k).push(d) : next.set(k, [d]) }
    for (let y = 0; y < G; y++) for (let x = 0; x < G; x++) if (at(x, y)) { if (!at(x, y - 1)) add(x, y, 0); if (!at(x + 1, y)) add(x + 1, y, 1); if (!at(x, y + 1)) add(x + 1, y + 1, 2); if (!at(x - 1, y)) add(x, y + 1, 3) }
    let d = ''
    for (const [k, list] of next) while (list.length) {
      let x = k % 64, y = (k / 64) | 0, go = list.pop(), long = 0
      d += 'M' + x + ' ' + y
      for (;;) {
        x += [1, 0, -1, 0][go]; y += [0, 1, 0, -1][go]; long++
        const ways = next.get(y * 64 + x), end = y * 64 + x === k, to = end ? -1 : [1, 0, 3].map((t) => (go + t) % 4).find((t) => ways.includes(t))
        // The last side is the one that closing it draws.
        if (end) break
        ways.splice(ways.indexOf(to), 1)
        if (to !== go) { d += 'hv'[go % 2] + (go > 1 ? -long : long); go = to; long = 0 }
      }
      d += 'z'
    }
    return d
  }
  const draw = {}
  for (const name of names) {
    const all = parts(name), on = new Uint8Array(G * G), paint = (b, v = 1) => b.forEach((k, i) => k && (on[i] = v)), shapes = LINES.test(name) ? [] : all.filter((p) => p.closed), outer = shapes.filter((p) => !shapes.some((q) => q !== p && q.area > p.area && share(p, q) > 0.5)), gone = new Set(outer)
    for (const p of outer.sort((a, b) => b.area - a.area)) {
      const inside = all.filter((o) => o !== p && share(o, p) > 0.5), body = specks((x, y) => within(p, x - 0.25, y - 0.25)), grey = !inside.length && p.area > 40 && !SOLID.test(name)
      // What's in front of something has a little room round it.
      paint(nib(p, 2.1, 0.25), 0); paint(body, 0)
      paint(grey ? body.map((k, i) => k && (((i % G) >> 1) + ((i / G) >> 1)) % 2) : body); paint(nib(p, 1.3, 0.25))
      for (const o of inside) { gone.add(o); paint(nib(o, o.dot ? 1.3 : 1.05, o.dot ? 0.25 : 0), 0) }
    }
    for (const o of all) if (!gone.has(o)) { const cut = outer.some((p) => { const s = share(o, p); return s > 0.12 }); if (cut) paint(nib(o, 2.3, 0.25), 0); paint(nib(o, o.dot ? 1.6 : 1.3, 0.25)) }
    draw[name] = '<path fill="currentColor" transform="scale(.5)" d="' + outline(on) + '"/>'
  }
  const text = JSON.stringify({ box: 24, draw })
  writeFileSync(home + 'icons/ink.json', text)
  console.log(names.length, 'icons', (text.length / 1024).toFixed(0), 'KB')
}
