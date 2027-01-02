// The brush that Sakura is written and painted with. A stroke is a handful of places it passes through and how wide it's pressed there, so thick and thin are
// decided by hand, as they are on paper. Strokes are laid down on a fine grid, as ink is, and the outline of all the ink together is what's kept.
import { chance, smooth, thin, wander } from './pen.mjs'

/** A smooth line through every place, with the width there as the third number. */
export function line(stops, even = 2.5) {
  const at = (k) => stops[Math.max(0, Math.min(stops.length - 1, k))], pts = []
  for (let i = 0; i < stops.length - 1; i++) {
    const [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)], n = Math.max(4, Math.ceil(Math.hypot(c[0] - b[0], c[1] - b[1]) / 1.2))
    // Spaced by the root of the distance, so that stops close together never make a loop.
    const gap = (p, q) => Math.max(1e-3, Math.hypot(q[0] - p[0], q[1] - p[1]) ** 0.5), t1 = gap(a, b), t2 = t1 + gap(b, c), t3 = t2 + gap(c, d)
    for (let k = i ? 1 : 0; k <= n; k++) { const t = t1 + ((t2 - t1) * k) / n, mix = (p, q, u, v) => p.map((x, j) => (x * (v - t) + q[j] * (t - u)) / (v - u)), A2 = mix(b, c, t1, t2); pts.push(mix(mix(mix(a, b, 0, t1), A2, 0, t2), mix(A2, mix(c, d, t2, t3), t1, t3), t1, t2)) }
  }
  const len = [0]; for (let i = 1; i < pts.length; i++) len.push(len[i - 1] + Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]))
  const long = len.at(-1), n = Math.ceil(long / even), out = []
  for (let k = 0, i = 1; k <= n; k++) { const want = (long * k) / n; while (i < len.length - 1 && len[i] < want) i++; const f = Math.max(0, Math.min(1, (want - len[i - 1]) / (len[i] - len[i - 1] || 1))); out.push(pts[i - 1].map((v, j) => v + (pts[i][j] - v) * f)) }
  // A hand doesn't change its mind all at once, so the bends and the pressure are eased into each other.
  for (let k = 0; k < 14; k++) { let was = out[0]; for (let i = 1; i < out.length - 1; i++) { const now = out[i]; out[i] = now.map((v, j) => (was[j] + 2 * v + out[i + 1][j]) / 4); was = now } }
  return { pts: out, long }
}

/** Takes the steps of the grid out of an outline, and leaves its corners. */
function calm(loop) { for (let k = 0; k < 6; k++) { const was = loop.map((p) => p); for (let i = 0, n = loop.length; i < n; i++) { const a = was[(i + n - 1) % n], b = was[i], c = was[(i + 1) % n]; loop[i] = [(a[0] + 2 * b[0] + c[0]) / 4, (a[1] + 2 * b[1] + c[1]) / 4] } } }

/** A sheet of paper. Ink is how deep inside a stroke a place is, and anything above 0 is black. */
export function paper(x0, y0, w, h, fine = 0.5) {
  const cols = Math.ceil(w / fine) + 1, rows = Math.ceil(h / fine) + 1, ink = new Float32Array(cols * rows).fill(-9)
  return {
    /** One stroke. From `dry` on it's only bunches of bristles, and each of them leaves the paper at a moment of its own. */
    stroke(stops, seed, { dry = 1, bunches = 5, slant = 0, shift = 0, soonest = 0.5, gap = 3.6 } = {}) {
      const { pts, long } = line(stops.map(([x, y, b]) => [x + shift + (336 - y) * slant, y, b])), r = chance(seed), edge = [wander(`${seed} l`), wander(`${seed} r`)], wet = new Map(), thirsty = new Map()
      // Where each bunch is, from -1 to 1 across the brush, how wide it is, and when it's out of ink.
      const sizes = Array.from({ length: bunches }, () => r.from(0.6, 1.4)), all = sizes.reduce((a, b) => a + b, 0), hairs = []; let from = -1
      for (const s of sizes) { const half = s / all; hairs.push({ mid: from + half, half, end: dry + (1 - dry) * (soonest + (1 - soonest) * r()), early: r.from(0, 0.3), lean: r.from(-0.08, 0.08) }); from += half * 2 }
      for (let i = 1; i < pts.length; i++) {
        const [ax, ay, aw] = pts[i - 1], [bx, by, bw] = pts[i], dx = bx - ax, dy = by - ay, l2 = dx * dx + dy * dy || 1e-6, reach = Math.max(aw, bw) / 2 + 2
        for (let gy = Math.max(0, Math.floor((Math.min(ay, by) - reach - y0) / fine)); gy <= Math.min(rows - 1, (Math.max(ay, by) + reach - y0) / fine); gy++) for (let gx = Math.max(0, Math.floor((Math.min(ax, bx) - reach - x0) / fine)); gx <= Math.min(cols - 1, (Math.max(ax, bx) + reach - x0) / fine); gx++) {
          const px = x0 + gx * fine, py = y0 + gy * fine, s = Math.max(0, Math.min(1, ((px - ax) * dx + (py - ay) * dy) / l2)), d = Math.hypot(px - ax - dx * s, py - ay - dy * s), R = (aw + (bw - aw) * s) / 2, side = dx * (py - ay) - dy * (px - ax) < 0 ? -1 : 1, t = (i - 1 + s) / (pts.length - 1)
          let deep = R * (1 + 0.03 * edge[side < 0 ? 0 : 1]((t * long) / 34)) - d
          const key = gy * cols + gx
          if (t <= dry) { const had = wet.get(key); if (had === undefined || had < deep) wet.set(key, deep); continue }
          // Here it matters which hair a place is under, so only the nearest part of the line counts.
          const had = thirsty.get(key); if (had && had[0] <= d) continue
          let most = -9
          for (const b of hairs) { const q = (t - dry) / (b.end - dry); if (q >= 1) continue; const apart = Math.max(0, Math.min(1, (q - b.early) / 0.3)), tip = q > 0.5 ? Math.sqrt(1 - ((q - 0.5) / 0.5) ** 2) : 1; most = Math.max(most, (b.half * R + 1.2 - apart * (1.2 + gap / 2)) * tip - Math.abs(side * d - (b.mid + b.lean * q) * R)) }
          thirsty.set(key, [d, Math.min(deep, most)])
        }
      }
      for (const [k, v] of wet) if (v > ink[k]) ink[k] = v
      for (const [k, [, v]] of thirsty) if (v > ink[k]) ink[k] = v
      return this
    },
    /** Keeps the ink away from a shape, given as how far inside it a place is. */
    apart(inside) { for (let gy = 0, k = 0; gy < rows; gy++) for (let gx = 0; gx < cols; gx++, k++) if (ink[k] > -1) ink[k] = Math.min(ink[k], -inside(x0 + gx * fine, y0 + gy * fine)); return this },
    /** The outline of all of it. */
    outline(off = 0.09, least = 9) {
      const at = (x, y) => (x < 0 || y < 0 || x >= cols || y >= rows ? -9 : ink[y * cols + x]), next = new Map(), put = (a, b) => next.set(a.k, { to: b.k, p: a.p })
      const cut = (x1, y1, x2, y2) => { const a = at(x1, y1), b = at(x2, y2), f = a / (a - b); return { k: `${Math.min(x1, x2)},${Math.min(y1, y2)},${x1 === x2 ? 1 : 0}`, p: [x0 + (x1 + (x2 - x1) * f) * fine, y0 + (y1 + (y2 - y1) * f) * fine] } }
      for (let y = -1; y < rows; y++) for (let x = -1; x < cols; x++) {
        const a = at(x, y) > 0, b = at(x + 1, y) > 0, c = at(x + 1, y + 1) > 0, d = at(x, y + 1) > 0, m = a * 8 + b * 4 + c * 2 + d * 1; if (!m || m === 15) continue
        const N = () => cut(x, y, x + 1, y), E = () => cut(x + 1, y, x + 1, y + 1), Z = () => cut(x, y + 1, x + 1, y + 1), W = () => cut(x, y, x, y + 1)
        // Ink is always on the same side of the line, so that holes run the other way round.
        ;({ 1: () => put(W(), Z()), 2: () => put(Z(), E()), 3: () => put(W(), E()), 4: () => put(E(), N()), 5: () => { put(W(), N()); put(E(), Z()) }, 6: () => put(Z(), N()), 7: () => put(W(), N()), 8: () => put(N(), W()), 9: () => put(N(), Z()), 10: () => { put(N(), E()); put(Z(), W()) }, 11: () => put(N(), E()), 12: () => put(E(), W()), 13: () => put(E(), Z()), 14: () => put(Z(), W()) })[m]()
      }
      let d = ''
      while (next.size) { const loop = []; let [k] = next.keys(); while (next.has(k)) { const o = next.get(k); next.delete(k); loop.push(o.p); k = o.to } const area = loop.reduce((s, p, i) => { const q = loop[(i + 1) % loop.length]; return s + p[0] * q[1] - q[0] * p[1] }, 0) / 2; if (Math.abs(area) < least) continue; calm(loop); const half = Math.floor(loop.length / 2); d += smooth([...thin(loop.slice(0, half + 1), off), ...thin([...loop.slice(half), loop[0]], off).slice(1, -1)], true, 1) }
      return d
    },
  }
}
