// The boxes of Comic, inked as the app runs, because how round they are is a setting. Every line has a thick side and a thin one, and wanders a little, as a brush does.
// Colours are {names} that ink.ts fills in. Each box says how far it stands out past the thing it's round.
import type { Art } from './ink'

type P = [number, number]
type Four = [number, number, number, number]
const C = (names: string) => Object.fromEntries(names.split(' ').map((n) => [n, `--co-${n}`]))
/** Which custom property each {name} in a drawing is. */
export const COLOURS: Record<string, string> = { ...C('ink drop face card well spot tint cap faint plate paper star starslip stardot ray under dot dot1 dot2 dot3 dot4 one two three four clips record city lamp town townlamp off'), pour: '--pour', focus: '--focus' }

const f1 = (v: number) => Math.round(v * 10) / 10
const path = (pts: P[]) => `M${pts.map(([x, y]) => `${f1(x)} ${f1(y)}`).join('L')}z`
/** A slow wander that's nothing at `from` and at `to`, so that what's between them can be repeated. */
function wave(seed: number, from: number, to: number, much: number) {
  let s = seed * 7919 + 17
  const next = () => (s = (s * 16807) % 2147483647) / 2147483647, parts = [1, 2, 3].map((k) => [k, (0.5 + next()) / k ** 0.7, next() * 6.28])
  const at = (v: number) => parts.reduce((t, [k, a, p]) => t + a * Math.sin((2 * Math.PI * k * (v - from)) / (to - from) + p), 0), rest = at(from)
  return (v: number) => (at(v) - rest) * much
}
/** The outline of a box with corners of `q`, moved about by `dx` down its sides and `dy` along its top and bottom. */
function ring(l: number, t: number, r: number, b: number, q: number, dx: (y: number) => number, dy: (x: number) => number): P[] {
  const pts: P[] = [], k = Math.max(0, q)
  const arc = (cx: number, cy: number, from: number) => { if (k < 0.8) pts.push([cx, cy]); else for (let i = 0; i <= 5; i++) { const a = from + (i / 5) * (Math.PI / 2); pts.push([cx + Math.cos(a) * k, cy + Math.sin(a) * k]) } }
  const run = (x0: number, y0: number, x1: number, y1: number) => { const n = Math.floor(Math.hypot(x1 - x0, y1 - y0) / 12); for (let i = 1; i < n; i++) pts.push([x0 + ((x1 - x0) * i) / n, y0 + ((y1 - y0) * i) / n]) }
  arc(l + k, t + k, Math.PI); run(l + k, t, r - k, t); arc(r - k, t + k, -Math.PI / 2); run(r, t + k, r, b - k); arc(r - k, b - k, 0); run(r - k, b, l + k, b); arc(l + k, b - k, Math.PI / 2); run(l, b - k, l, t + k)
  return pts.map(([x, y]) => [x + dx(y), y + dy(x)])
}
type Box = { seed: number; r: number; line: Four; cut?: [number, number]; out?: number; wob?: number; drop?: number; face?: string; plate?: string; slip?: number; ink?: string; spur?: number; tail?: boolean }
function box({ seed, r, line, cut = [14, 12], out = 1, wob = 0.34, drop = 0, face = '{face}', plate, slip = 2, ink = '{ink}', spur = 0, tail }: Box) {
  const pad = Math.ceil(Math.max(out, spur) + 1), end = pad + drop, low = end + (tail ? 13 : 0), [cx, cy] = cut, w = pad + cx * 2 + 150 + end, h = pad + cy * 2 + 44 + low, slice: Four = [pad + cy, end + cx, low + cy, pad + cx]
  const L = pad - out, T = pad - out, R = w - end + out, B = h - low + out, dy = (n: number) => wave(seed * 5 + n, slice[3], w - slice[1], wob), dx = (n: number) => wave(seed * 5 + n, slice[0], h - slice[2], wob)
  const outer = path(ring(L, T, R, B, r + out, dx(0), dy(1))), inner = path(ring(L + line[3], T + line[0], R - line[1], B - line[2], r + out - Math.min(...line), dx(2), dy(3)))
  let body = `${drop ? `<path fill="{drop}" transform="translate(${drop} ${drop})" d="${outer}"/>` : ''}<path fill="${face}" d="${outer}"/>${plate ? `<path fill="${plate}" transform="translate(${slip} ${slip})" d="${inner}"/>` : ''}<path fill="${ink}" fill-rule="evenodd" d="${outer}${inner}"/>`
  // Lines that were ruled a little too far at two of the corners.
  if (spur) body += `<path fill="${ink}" d="M${L + 3} ${T}L${L - spur} ${T + line[0] * 0.55}L${L + 3} ${T + line[0]}zM${R - line[1]} ${B - 3}L${R - line[1] * 0.45} ${B + spur}L${R} ${B - 3}zM${R - 3} ${B - line[2]}L${R + spur * 0.8} ${B - line[2] * 0.5}L${R - 3} ${B}z"/>`
  if (tail) { const y = B - line[2]; body += `<path fill="${ink}" d="M${L + 11} ${B - 1}Q${L + 14} ${B + 8} ${L + 3} ${B + 12.5}Q${L + 20} ${B + 11} ${L + 29} ${B - 1}z"/><path fill="${face}" d="M${L + 14} ${y - 1}Q${L + 16.5} ${B + 6} ${L + 11} ${B + 9}Q${L + 19} ${B + 7} ${L + 24.5} ${y - 1}z"/>` }
  return { art: { w, h, slice, body }, reach: `${pad}px ${end}px ${low}px ${pad}px` }
}
/** A panel with every edge cut at its own angle. `q` is how far the corners are in from the box's: top left, top right, bottom right and bottom left. `lean` is how far in the sides are: left at the top and bottom, right at the top and bottom. */
function panel(seed: number, w: number, q: Four, face: string, line: Four, lean: Four = [0, 0, 0, 0], spur = 5) {
  const pad = 6, h = 130, W = w + pad * 2, H = h + pad * 2, at: P[] = [[pad + lean[0], pad + q[0]], [W - pad - lean[2], pad + q[1]], [W - pad - lean[3], H - pad - q[2]], [pad + lean[1], H - pad - q[3]]]
  // Each edge moved inwards, and where they meet then.
  const inset = (by: Four): P[] => at.map((_, i) => { const e = (n: number) => { const [x, y] = at[n], [u, v] = at[(n + 1) % 4], l = Math.hypot(u - x, v - y); return [x - ((v - y) / l) * by[n], y + ((u - x) / l) * by[n], (u - x) / l, (v - y) / l] }, [x1, y1, a, b] = e((i + 3) % 4), [x2, y2, c, d] = e(i), t = ((x2 - x1) * d - (y2 - y1) * c) / (a * d - b * c); return [x1 + a * t, y1 + b * t] })
  const rough = (pts: P[], n: number): P[] => pts.flatMap((p, i) => { const [u, v] = pts[(i + 1) % 4], f = wave(seed * 11 + n + i, 0, 1, 0.5), l = Math.hypot(u - p[0], v - p[1]), many = Math.max(2, Math.round(l / 22)); return Array.from({ length: many }, (_, k): P => { const t = k / many, o = f(t); return [p[0] + (u - p[0]) * t - ((v - p[1]) / l) * o, p[1] + (v - p[1]) * t + ((u - p[0]) / l) * o] }) })
  const outer = path(rough(at, 0)), hole = path(rough(inset(line), 50)), [a, b, c, d] = at, past = (p: P, o: P, t: number): string => { const l = Math.hypot(p[0] - o[0], p[1] - o[1]), x = (p[0] - o[0]) / l, y = (p[1] - o[1]) / l; return `M${f1(p[0] - x * 4)} ${f1(p[1] - y * 4)}L${f1(p[0] + x * spur - y * t * 0.5)} ${f1(p[1] + y * spur + x * t * 0.5)}L${f1(p[0] - x * 4 - y * t)} ${f1(p[1] - y * 4 + x * t)}z` }
  return { art: { w: W, h: H, slice: [pad + 16, pad + 16, pad + 16, pad + 16], body: `<path fill="{paper}" d="${outer}"/><path fill="${face}" transform="translate(2.2 2)" d="${hole}"/><path fill="{ink}" fill-rule="evenodd" d="${outer}${hole}"/>${spur ? `<path fill="{ink}" d="${past(b, a, line[0])}${past(c, b, line[1])}${past(d, c, line[2])}"/>` : ''}` }, reach: `${pad}px` }
}

/** Every box, for corners of `round`. */
export function frames(round: number): { art: Art; reach: Record<string, string> } {
  const r = Math.min(round * 0.8, 14), big = Math.min(round, 16), cut: [number, number] = [Math.max(12, r + 4), Math.max(11, Math.min(13, r + 3))], wide: [number, number] = [Math.max(20, big + 6), Math.max(20, big + 6)], spur = round <= 5 ? 4 : 0
  const key: Four = [1.9, 2.5, 2.7, 2.1], held: Four = [2.6, 2, 1.9, 2.5]
  const all: Record<string, { art: Art[string]; reach: string }> = {
    strip: box({ seed: 30, r: big, line: [2.2, 2.8, 3, 2.3], cut: wide, out: 2, drop: 4, face: '{plate}', spur }), plate: box({ seed: 31, r: big, line: [2.5, 3.2, 3.6, 2.7], cut: wide, out: 2, drop: 5, face: '{plate}', spur }),
    say: box({ seed: 32, r: Math.max(big, 9), line: [2.3, 2.9, 3, 2.4], cut: [31, 15], out: 2, drop: 0, face: '{plate}', tail: true }),
    page: panel(21, 560, [7, 0, 6, 1], '{paper}', [3.4, 4.4, 4.8, 3.8], [0, 5, 6, 0], 9), off: box({ seed: 41, r, line: [1.5, 1.5, 1.5, 1.5], cut, face: '{off}', ink: '{faint}' }), flat: box({ seed: 42, r, line: key, cut, face: '{paper}', plate: '{spot}' }),
    well: box({ seed: 43, r, line: held, cut, face: '{well}' }), well1: box({ seed: 44, r, line: held, cut, face: '{well}' }), lit: box({ seed: 45, r, line: [3, 2.6, 2.6, 3], cut, face: '{well}', ink: '{focus}' }), held: box({ seed: 46, r, line: held, cut, face: '{paper}', plate: '{pour}', slip: 1.5 }),
    clips: panel(51, 118, [0, 0, 0, 0], '{clips}', [2.4, 3, 3, 2.6], [0, 0, 0, 9], 4), record: panel(52, 118, [0, 0, 0, 0], '{record}', [2.4, 3.2, 3, 2.6], [9, 0, 0, 0], 4),
  }
  for (const i of [0, 1, 2]) {
    all[`btn${i}`] = box({ seed: 1 + i, r, line: key, cut, drop: 3 }); all[`over${i}`] = box({ seed: 1 + i, r, line: key, cut, drop: 3, face: '{paper}', plate: '{spot}' }); all[`down${i}`] = box({ seed: 1 + i, r, line: key, cut, face: '{spot}' })
    all[`pour${i}`] = box({ seed: 5 + i, r, line: [2.1, 2.7, 2.9, 2.3], cut, drop: 3, face: '{paper}', plate: '{pour}' }); all[`card${i}`] = box({ seed: 10 + i, r: big, line: [1.7, 2.2, 2.5, 1.9], cut: wide, out: 2, face: '{card}', spur })
  }
  // The panels of the sidebar: on the left as they are, and the narrow ones for when it's slim.
  const P: [string, Four, string][] = [['one', [0, 7, 8, 0], '{one}'], ['two', [8, 0, 0, 6], '{two}'], ['three', [0, 6, 5, 0], '{three}'], ['four', [5, 0, 0, 0], '{four}']]
  P.forEach(([name, q, face], i) => { all[name] = panel(60 + i, 222, q, face, [2.5, 3.3, 3.5, 2.7]); all[`${name}-slim`] = panel(70 + i, 62, q.map((v) => v * 0.6) as Four, face, [2.3, 3, 3.1, 2.4], undefined, 3) })
  return { art: Object.fromEntries(Object.entries(all).map(([k, v]) => [k, v.art])), reach: Object.fromEntries(Object.entries(all).map(([k, v]) => [k, v.reach])) }
}
