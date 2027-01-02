// Draws Metro: the pictograms on its signs, its carriages, and the walls its stations have. Run it after adding an icon: node scripts/worlds/metro.mjs
// Everything is built the way signs are: on a grid, out of bars, discs and 45-degree cuts, with nothing thinner than two units of the 24 a pictogram has.
import { readFileSync, writeFileSync } from 'node:fs'
import { chance, trace } from './pen.mjs'

const r = (v) => +v.toFixed(2), P = (pts) => `M${pts.map(([x, y]) => `${r(x)} ${r(y)}`).join('L')}z`
const turn = (pts, deg, cx = 12, cy = 12) => { const a = (deg * Math.PI) / 180, c = Math.cos(a), s = Math.sin(a); return pts.map(([x, y]) => [cx + (x - cx) * c - (y - cy) * s, cy + (x - cx) * s + (y - cy) * c]) }
const move = (pts, dx, dy) => pts.map(([x, y]) => [x + dx, y + dy]), flip = (pts) => pts.map(([x, y]) => [24 - x, y]), round = (pts) => pts.map(([x, y]) => [24 - x, 24 - y])
const box = (x, y, w, h) => `M${r(x)} ${r(y)}h${r(w)}v${r(h)}h${r(-w)}z`
/** A plate with its corners cut off. */
const plate = (x, y, w, h, c = 1.3) => P([[x + c, y], [x + w - c, y], [x + w, y + c], [x + w, y + h - c], [x + w - c, y + h], [x + c, y + h], [x, y + h - c], [x, y + c]])
const disc = (x, y, k) => `M${r(x - k)} ${r(y)}a${k} ${k} 0 1 0 ${r(2 * k)} 0a${k} ${k} 0 1 0 ${r(-2 * k)} 0z`
/** Part of a ring, clockwise from one angle to another. 0 is to the right. */
const ring = (x, y, k, w, from, to) => {
  const at = (a, q) => `${r(x + q * Math.cos((a * Math.PI) / 180))} ${r(y + q * Math.sin((a * Math.PI) / 180))}`, big = to - from > 180 ? 1 : 0, o = k + w / 2, i = k - w / 2
  return `M${at(from, o)}A${r(o)} ${r(o)} 0 ${big} 1 ${at(to, o)}L${at(to, i)}A${r(i)} ${r(i)} 0 ${big} 0 ${at(from, i)}z`
}
/** The arrow of a station sign: a shaft, and a head whose arms are cut off along it. Its point is at x, y, and 0 is up. */
const arrow = (x, y, deg, long, wide, t = 2.9, s = 3) => { const h = wide / 2, c = t * Math.SQRT2; return turn([[x, y], [x + h, y + h], [x + h, y + h + c], [x + s / 2, y + s / 2 + c], [x + s / 2, y + long], [x - s / 2, y + long], [x - s / 2, y + s / 2 + c], [x - h, y + h + c], [x - h, y + h]], deg, x, y) }
/** An arrow into a corner: its arms lie along the edges, and its shaft leaves at 45 degrees. `dx` and `dy` are the way the shaft goes. */
const corner = (x, y, dx, dy, arm, long, t = 3) => { const q = (t / 2) * Math.SQRT1_2, n = t + q, at = (a, b) => [x + dx * a, y + dy * b]; return [at(0, 0), at(0, arm), at(t, arm), at(t, n + q), at(long - q, long + q), at(long + q, long - q), at(n + q, t), at(arm, t), at(arm, 0)] }
/** What's left of some outlines on one side of a line: to the right of it, going from a to b. */
const beside = (d, [ax, ay], [bx, by], off = 0) => {
  const nx = -(by - ay), ny = bx - ax, len = Math.hypot(nx, ny), side = ([x, y]) => ((x - ax) * nx + (y - ay) * ny) / len - off
  return trace(d, 0.4).map(({ pts }) => { const out = []; pts.forEach((p, i) => { const q = pts[(i + 1) % pts.length], a = side(p), b = side(q); if (a >= 0) out.push(p); if (a >= 0 !== b >= 0) out.push([p[0] + ((q[0] - p[0]) * a) / (a - b), p[1] + ((q[1] - p[1]) * a) / (a - b)]) }); return out.length > 2 ? P(out) : '' }).join('')
}
/** Cut in two along a line, with a gap as wide as `gap` where the line was. */
const cut = (d, a, b, gap) => [beside(d, a, b, gap / 2), beside(d, b, a, gap / 2)]
/** A bar from one place to another, with its ends cut square. */
const bar = ([ax, ay], [bx, by], t) => { const l = Math.hypot(bx - ax, by - ay), nx = (-(by - ay) / l) * (t / 2), ny = ((bx - ax) / l) * (t / 2); return [[ax + nx, ay + ny], [bx + nx, by + ny], [bx - nx, by - ny], [ax - nx, ay - ny]] }
const plus = (x, y, long, t) => { const a = long / 2, b = t / 2; return [[x - b, y - a], [x + b, y - a], [x + b, y - b], [x + a, y - b], [x + a, y + b], [x + b, y + b], [x + b, y + a], [x - b, y + a], [x - b, y + b], [x - a, y + b], [x - a, y - b], [x - b, y - b]] }
const times = (x, y, long, t) => turn(plus(x, y, long, t), 45, x, y)
/** Something drawn lying down with its point at the left, laid along a diagonal with that point at x, y. */
const slant = (pts, x, y, deg = -45) => turn(move(pts, x, y), deg, x, y)
const tick = (x, y, k) => P([[x - 7.2 * k, y + 0.6 * k], [x - 4.9 * k, y - 1.7 * k], [x - 1.9 * k, y + 1.3 * k], [x + 5 * k, y - 5.6 * k], [x + 7.3 * k, y - 3.3 * k], [x - 1.9 * k, y + 5.9 * k]])

const sheet = 'M4 1.8h8.6v7.6h7.4v12.8H4z', fold = 'M14.3 1.8L20 7.5h-5.7z'
const speaker = 'M1.8 8.2h4.4L12.2 2.8v18.4L6.2 15.8H1.8z', eye = 'M1 12C4 6.9 7.7 4.5 12 4.5s8 2.4 11 7.5c-3 5.1-6.7 7.5-11 7.5S4 17.1 1 12z'
const glass = (x, y, o, i) => disc(x, y, o) + disc(x, y, i), handle = (x, y, o) => P(bar([x + o * 0.74, y + o * 0.74], [22.1, 22.1], 3.9))
const undo = [[1.6, 8.4], [8.1, 1.9], [12.3, 1.9], [7.3, 6.9], [16.6, 6.9], [21.6, 11.9], [21.6, 15.9], [16.6, 20.9], [7.8, 20.9], [7.8, 17.9], [15.4, 17.9], [18.6, 14.7], [18.6, 13.1], [15.4, 9.9], [7.3, 9.9], [12.3, 14.9], [8.1, 14.9]]
const swap = [[22.8, 6.3], [18, 1.5], [14, 1.5], [17.4, 4.9], [5.2, 4.9], [1.4, 8.7], [1.4, 11], [4.2, 11], [4.2, 9.9], [6.4, 7.7], [17.4, 7.7], [14, 11.1], [18, 11.1]]
const shield = 'M12 1.2l9 3.4v6.6c0 5.2-3.6 9-9 11.6-5.4-2.6-9-6.4-9-11.6V4.6z'
const spin = (way) => { const d = ring(12, 12.4, 7.7, 3, 12, 292), a = (292 * Math.PI) / 180, x = 12 + 7.7 * Math.cos(a), y = 12.4 + 7.7 * Math.sin(a), head = turn([[x, y - 4.6], [x + 6.4, y], [x, y + 4.6]], 292 + 90 - 4, x, y); return way > 0 ? [d, P(head)] : [trace(d, 0.5).map((s) => P(flip(s.pts))).join(''), P(flip(head))] }
const clap = (x) => beside(beside(P([[x, 4.4], [x + 5, 4.4], [x + 7.6, 9], [x + 2.6, 9]]), [1.8, 20], [1.8, 0]), [22.2, 0], [22.2, 20])
const star = P(Array.from({ length: 10 }, (_, i) => { const a = (-90 + i * 36) * (Math.PI / 180), k = i % 2 ? 4.7 : 11; return [12 + k * Math.cos(a), 12.7 + k * Math.sin(a)] }))
const hills = (x, y, k) => P([[x, y], [x + 4.4 * k, y - 5.2 * k], [x + 7.2 * k, y - 2 * k], [x + 9.4 * k, y - 4.4 * k], [x + 13.2 * k, y]])
const ears = [[2, 2], [9, 2], [9, 5], [5, 5], [5, 9], [2, 9]], four = (pts) => [0, 90, 180, 270].map((a) => P(turn(pts, a)))

/** Each pictogram in a 24 square, as the solid pieces it's made of. Inside one piece, what overlaps is cut out. */
const DRAW = {
  AppWindow: [plate(1.8, 3.2, 20.4, 17.6) + 'M4.6 9.4v8.6h14.8V9.4z' + box(4.8, 5.2, 2.2, 2.2) + box(8.8, 5.2, 2.2, 2.2)],
  ArrowDown: [P(arrow(12, 21.8, 180, 19.6, 17.6))], ArrowLeft: [P(arrow(2.2, 12, 270, 19.6, 17.6))], ArrowRight: [P(arrow(21.8, 12, 90, 19.6, 17.6))], ArrowUp: [P(arrow(12, 2.2, 0, 19.6, 17.6))],
  ArrowUpCircle: [disc(12, 12, 10.6) + P(arrow(12, 5, 0, 13.6, 11.6, 2.5, 2.6))],
  AudioLines: [[1.6, 6], [6.1, 13], [10.6, 20.4], [15.1, 9.6], [19.6, 5]].map(([x, h]) => box(x, 12 - h / 2, 2.8, h)),
  Bold: ['M4.6 2.6h10.2l4 4v3.2l-1.9 2 2.5 2.5v3.1l-4 4H4.6zM8.3 5.9v4h5l1.7-1.7V7.6l-1.7-1.7zM8.3 13.1v5h5.6l1.7-1.7v-1.6l-1.7-1.7z'],
  Check: [tick(12, 12.1, 1.38)],
  ChevronDown: ['M3.4 8.8l2.3-2.3 6.3 6.3 6.3-6.3 2.3 2.3-8.6 8.6z'],
  Circle: [disc(12, 12, 10) + disc(12, 12, 7)],
  Clapperboard: [...[-0.8, 6.1, 13, 19.9].map(clap).map((d) => trace(d, 3).map((s) => P(turn(s.pts, -12, 2, 9))).join('')), plate(1.8, 10.8, 20.4, 11, 1.2) + 'M9.8 13v6.6l5.8-3.3z'],
  ClipboardPaste: [plate(3.6, 3.4, 16.8, 19) + 'M6.7 3.4h10.6v4.2H6.7z' + P(arrow(12, 19.8, 180, 10, 9.4, 2.2, 2.4)), plate(8.2, 1.4, 7.6, 4.6, 1)],
  Copy: [plate(7.9, 7.9, 14.3, 14.3), 'M3.1 1.8h12.1l1.3 1.3v3H6.1v10.4h-3l-1.3-1.3V3.1z'],
  Crop: ['M5.2 1.3h3.1v14.4h14.4v3.1H5.2z', 'M1.3 5.2h17.5v17.5h-3.1V8.3H1.3z'],
  Download: [P(arrow(12, 15.8, 180, 14.4, 13.4)), 'M1.9 14.4h3.1v4.7h14v-4.7h3.1v7.8H1.9z'],
  Eraser: [P(slant([[0, -4.3], [6, -4.3], [6, 4.3], [0, 4.3]], 4.7, 16.2)), P(slant([[7.6, -4.3], [17.6, -4.3], [17.6, 4.3], [7.6, 4.3]], 4.7, 16.2)), box(11.6, 19.4, 10.8, 2.8)],
  ExternalLink: ['M1.9 4.4h8.3v3H4.9v11.7h11.7v-5.3h3v8.3H1.9z', P([[22.2, 1.8], [22.2, 10.6], [19.2, 10.6], [19.2, 6.92], [11.7, 14.42], [9.58, 12.3], [17.08, 4.8], [13.4, 4.8], [13.4, 1.8]])],
  EyeOff: [...cut(eye + disc(12, 12, 4.7), [4.3, 3], [19.7, 21], 5.6), ...cut(disc(12, 12, 2.4), [4.3, 3], [19.7, 21], 5.6).filter((d) => d), P(bar([3.4, 1.94], [20.6, 22.06], 2.7))],
  FilePlus2: [sheet + P(plus(12, 15.7, 8.4, 2.5)), fold], FileText: [sheet + box(6.8, 12, 10.4, 2.2) + box(6.8, 16.4, 7, 2.2), fold], FileX: [sheet + P(times(12, 15.7, 8.2, 2.5)), fold],
  FlipVertical2: ['M4.6 1.8h14.8L12 9z', 'M4.6 22.2h14.8L12 15zM9.5 20.2h5L12 17.8z', box(1.4, 10.8, 5, 2.4), box(9.5, 10.8, 5, 2.4), box(17.6, 10.8, 5, 2.4)],
  FolderOpen: ['M1.8 3.4h7.8l2.4 2.8h8.2v3.2H6.1L1.8 18.7z', 'M7.4 11.2h15.8l-4 9.8H2.9z'],
  FolderPlus: ['M1.8 3.2h7.8l2.4 2.8h10.2v15H1.8z' + P(plus(12, 13.5, 8.6, 2.5))],
  Highlighter: [P(slant([[0, -1.3], [0, 1.3], [3.6, 3], [3.6, -3]], 4.2, 17.2)), P(slant([[5.2, -3.9], [18.4, -3.9], [18.4, 3.9], [5.2, 3.9]], 4.2, 17.2)), box(1.8, 20, 12.4, 2.7)],
  History: [ring(12.7, 12.2, 8, 3, -139, 172), 'M1.6 2.4L10.2 4.3 3.5 11z', 'M11.2 7h2.9v4.6l3.5 2.1-1.5 2.5-4.9-2.9z'],
  Image: [plate(1.8, 3.4, 20.4, 17.2) + disc(7.7, 8.7, 2.1) + hills(5.4, 17.6, 1)],
  ImagePlus: ['M3.1 5.4h9.7v6.4h6.8v8.5l-1.3 1.3H3.1l-1.3-1.3V6.7z' + hills(4.3, 18.7, 0.97), P(plus(18.4, 5.6, 8, 2.8))],
  Images: [plate(1.8, 7.2, 16, 14) + hills(3.8, 18.4, 0.9), 'M6.6 2.6h14.3l1.3 1.3v13.3h-2.7V5.3H6.6z'],
  Italic: ['M9.2 2.6h10.4l-.6 3h-3.4l-2.8 12.8h3.4l-.6 3H5.2l.6-3h3.4L12 5.6H8.6z'],
  Languages: [disc(12, 12, 10.4) + disc(12, 12, 7.8), 'M12 2.2c2.9 2.2 4.7 5.7 4.7 9.8s-1.8 7.6-4.7 9.8c-2.9-2.2-4.7-5.7-4.7-9.8s1.8-7.6 4.7-9.8zm0 3.3c-1.4 1.7-2.3 4-2.3 6.5s.9 4.8 2.3 6.5c1.4-1.7 2.3-4 2.3-6.5s-.9-4.8-2.3-6.5z', box(3, 10.8, 18, 2.4)],
  LoaderCircle: [ring(12, 12, 8.3, 3.2, -90, 180)],
  Lock: [plate(3.2, 10, 17.6, 12.2) + 'M12 12.8a2.2 2.2 0 0 1 1.3 3.98v2.82h-2.6v-2.82A2.2 2.2 0 0 1 12 12.8z', 'M5.8 10V7.6a6.2 6.2 0 0 1 12.4 0V10h-3.1V7.6a3.1 3.1 0 0 0-6.2 0V10z'],
  LockOpen: [plate(3.2, 10, 17.6, 12.2) + 'M12 12.8a2.2 2.2 0 0 1 1.3 3.98v2.82h-2.6v-2.82A2.2 2.2 0 0 1 12 12.8z', 'M5.8 10V7.2a6.2 6.2 0 0 1 12.2-1.5l-3 .75a3.1 3.1 0 0 0-6.1.75V10z'],
  Minimize2: [P(corner(13.3, 10.7, 1, -1, 7.7, 8.3)), P(corner(10.7, 13.3, -1, 1, 7.7, 8.3))],
  Minus: [box(2.8, 10.3, 18.4, 3.4)],
  Monitor: [plate(1.4, 2.8, 21.2, 14.8) + 'M4.3 5.7v9h15.4v-9z', 'M9.9 17.6h4.2v2h3.7v2.8H6.2v-2.8h3.7z'],
  MonitorDot: [plate(1.4, 2.8, 21.2, 14.8) + 'M4.3 5.7v9h15.4v-9z', disc(12, 10.2, 3.1), 'M9.9 17.6h4.2v2h3.7v2.8H6.2v-2.8h3.7z'],
  MousePointer2: ['M3 2.4l18.6 7.8-7.8 3.4-3.4 8z'],
  Pause: [box(4.4, 3, 5.4, 18), box(14.2, 3, 5.4, 18)],
  Pencil: [P(slant([[0, 0], [5.4, -3.5], [17, -3.5], [17, 3.5], [5.4, 3.5]], 2, 22)), P(slant([[18.7, -3.5], [22.9, -3.5], [22.9, 3.5], [18.7, 3.5]], 2, 22))],
  Play: ['M4.8 2v20L21.8 12z'],
  Plus: [P(plus(12, 12, 18.8, 3.4))],
  Printer: [box(5.8, 1.8, 12.4, 4.8), 'M1.8 8.2h20.4v9.6h-3.6v-3.6H5.4v3.6H1.8zM17 10.2v2h2.8v-2z', box(7, 15.8, 10, 6.4)],
  Undo2: [P(undo)], Redo2: [P(flip(undo))],
  RefreshCw: [[200, 322], [20, 142]].flatMap(([a, b]) => { const q = (b * Math.PI) / 180, x = 12 + 7.9 * Math.cos(q), y = 12 + 7.9 * Math.sin(q); return [ring(12, 12, 7.9, 3, a, b), P(turn([[x, y - 4.5], [x + 6.2, y], [x, y + 4.5]], b + 86, x, y))] }),
  Repeat: [P(swap), P(round(swap))],
  RotateCw: spin(1), RotateCcw: spin(-1),
  Save: ['M2.2 2.2h15.6l4 4v15.6H2.2zM6.4 4.8v5h9.2v-5zM6.4 13.2v6h11.2v-6z'],
  ScanFace: [...four([[1.8, 1.8], [7.6, 1.8], [7.6, 4.6], [4.6, 4.6], [4.6, 7.6], [1.8, 7.6]]), box(8, 7.8, 2.7, 3.6), box(13.3, 7.8, 2.7, 3.6), 'M6.9 13.4h2.9c.3 1.4 1.1 2 2.2 2s1.9-.6 2.2-2h2.9c-.4 3.1-2.4 4.8-5.1 4.8s-4.7-1.7-5.1-4.8z'],
  Scissors: [disc(5.7, 5.9, 4.3) + disc(5.7, 5.9, 1.7), disc(5.7, 18.1, 4.3) + disc(5.7, 18.1, 1.7), 'M8.6 6.5L22.6 17.6l-3.6 1.8L6.6 10z', 'M8.6 17.5L12.3 14.5l-2.6-2L6.6 14zM15.1 12.3l7.5-5.9-3.6-1.8-6.5 5z'],
  Search: [glass(9.9, 9.9, 8.1, 5), handle(9.9, 9.9, 8.1)],
  Settings2: [disc(7, 6.8, 4.5) + disc(7, 6.8, 1.8), box(13.1, 5.3, 9.3, 3), disc(17, 17.2, 4.5) + disc(17, 17.2, 1.8), box(1.6, 15.7, 9.3, 3)],
  ShieldCheck: [shield + tick(12, 11.8, 0.92)],
  Signature: [box(1.8, 19.4, 20.4, 2.7), { line: 'M2.7 15.9c3.3-8 6.4-12.6 8-11.6 2.1 1.4-4.5 10.3-2.5 11.3 1.8.9 3.7-5 5.5-4.5 1.3.4-.5 3.6 1.1 4.1 1.5.5 2.8-1.9 6.7-1.9', w: 2.6 }],
  Slash: [P(bar([3.4, 20.6], [20.6, 3.4], 3.2))],
  Smartphone: [plate(5, 1.2, 14, 21.6, 1.5) + 'M7.7 4.4v12.4h8.6V4.4z' + disc(12, 19.8, 1.3)],
  Square: ['M3 3h18v18H3zM6 6v12h12V6z'],
  Star: [star],
  TextCursorInput: ['M10.6 1.8h7.6v2.7h-2.4v15h2.4v2.7h-7.6v-2.7H13v-15h-2.4z', 'M1.6 6.4h9.8v2.8H4.4v5.6h7v2.8H1.6z', 'M17.4 6.4h5v11.2h-5v-2.8h2.2V9.2h-2.2z'],
  Trash2: ['M2.4 4.2h5.8V1.6h7.6v2.6h5.8v2.9H2.4z', 'M4 8.7h16l-1.1 13.7H5.1zM8.3 11.4l.4 8.3h2.2v-8.3zM13.1 11.4v8.3h2.2l.4-8.3z'],
  Type: ['M3.4 2.8h17.2v5.4h-3.2V6.1h-3.7v11.7h2.5v3.3H7.8v-3.3h2.5V6.1H6.6v2.1H3.4z'],
  X: [P(times(12, 12, 21.6, 3.5))],
  Captions: [plate(1.6, 3.6, 20.8, 16.8) + box(4.6, 9.6, 4.2, 2.5) + box(10.6, 9.6, 8.8, 2.5) + box(4.6, 14.2, 8.8, 2.5) + box(15.2, 14.2, 4.2, 2.5)],
  MicVocal: [disc(16.2, 7.8, 5.9), P(slant([[0, -1.3], [12, -3.5], [12, 3.5], [0, 1.3]], 2.3, 21.7))],
  Music: ['M7.6 4.3L21.4 1.6v15.2h-3V8.2l-7.8 1.5v9h-3z', disc(7, 18.7, 3.6), disc(17.8, 16.8, 3.6)],
  SquareSplitHorizontal: [plate(1.4, 4.8, 7.7, 14.4, 1.2), plate(14.9, 4.8, 7.7, 14.4, 1.2), box(10.7, 1.6, 2.6, 20.8)],
  Volume2: [speaker, ring(12.2, 12, 4.9, 2.7, -52, 52), ring(12.2, 12, 9.4, 2.7, -52, 52)], VolumeX: [speaker, P(times(18.3, 12, 9.6, 2.9))],
  ZoomIn: [disc(9.9, 9.9, 8.5) + P(plus(9.9, 9.9, 9.4, 2.6)), handle(9.9, 9.9, 8.5)], ZoomOut: [disc(9.9, 9.9, 8.5) + box(5.2, 8.6, 9.4, 2.6), handle(9.9, 9.9, 8.5)],
  Flag: [box(3, 1.6, 3, 20.8), 'M7.6 2.8h14.2L18 7.7l3.8 4.9H7.6z'],
  Maximize: four(ears), Minimize: four([[9, 2], [9, 9], [2, 9], [2, 6], [6, 6], [6, 2]]),
}
const names = [...readFileSync('src/look/icons.ts', 'utf8').matchAll(/(\w+) as _\w+/g)].map((m) => m[1])
for (const n of names) if (!DRAW[n]) throw new Error(`There's no pictogram for ${n} yet.`)
for (const n of Object.keys(DRAW)) if (!names.includes(n)) throw new Error(`Nothing is called ${n}.`)
const shape = (p) => (typeof p === 'string' ? (p ? `<path fill="currentColor" fill-rule="evenodd" d="${p}"/>` : '') : `<path stroke="currentColor" stroke-width="${p.w}" d="${p.line}"/>`)
const icons = JSON.stringify({ box: 24, draw: Object.fromEntries(names.map((n) => [n, DRAW[n].map(shape).join('')])) })
writeFileSync('src/look/worlds/icons/line.json', icons)
console.log(names.length, 'pictograms', (icons.length / 1024).toFixed(0), 'KB')

// ---- the walls, each as a piece that repeats. {names} are colours, filled in by ink.ts.
const many = (k, f) => Array.from({ length: k }, (_, i) => f(i)).join(''), fill = (d, c, more = '') => `<path fill="${c}" ${more}d="${d}"/>`
/** Glazed tiles, one straight above the other. Hardly two of them left the oven the same, and their edges catch the light. */
function tiles() {
  const c = chance('tiles'), w = 128, h = 64
  return { w: 4 * w, h: 4 * h, slice: null, body: fill(box(0, 0, 4 * w, 4 * h), '{tile}') + many(16, (i) => {
    const x = (i % 4) * w, y = Math.floor(i / 4) * h, k = c.from(-1, 1)
    return fill(box(x, y, w, h), k < 0 ? '{shade}' : '{gleam}', `opacity="${Math.abs(k * 0.5).toFixed(2)}" `) + fill(`${box(x + 2, y + 2, w - 2, 1)}${box(x + 2, y + 3, 1, h - 3)}`, '{gleam}') + fill(`${box(x + 2, y + h - 1, w - 2, 1)}${box(x + w - 1, y + 2, 1, h - 3)}`, '{shade}')
  }) + fill(many(4, (i) => box(i * w, 0, 2, 4 * h) + box(0, i * h, 4 * w, 2)), '{joint}') }
}
/** Concrete as it came out of the shuttering: a seam round every panel, the holes of the ties that held it, and where water has run from them. */
function concrete() {
  const c = chance('concrete'), w = 360, h = 232
  const panel = (x, y) => {
    const holes = [[46, 42], [w - 46, 42], [46, h - 42], [w - 46, h - 42]].map(([a, b]) => [x + a, y + b])
    return fill(box(x, y, w, h), c() < 0.5 ? '{shade}' : '{gleam}', `opacity="${c.from(0.1, 0.5).toFixed(2)}" `)
      + many(5, () => { const a = x + c.from(10, w - 30), t = c.from(8, 26); return fill(box(a, y, t, h), '{shade}', `opacity="${c.from(0.1, 0.3).toFixed(2)}" `) })
      + holes.map(([a, b]) => `<path fill="url(#run)" opacity="${c.from(0.3, 0.9).toFixed(2)}" d="${box(a - 2.5, b, 5, c.from(26, 70))}"/>${fill(disc(a, b, 5), '{joint}')}<path fill="none" stroke="{gleam}" stroke-width="1.5" d="M${a - 4.6} ${b + 2.6}a5.3 5.3 0 0 0 9.2 0"/>`).join('')
      + fill(box(x, y, w, 2) + box(x, y, 2, h), '{joint}') + fill(box(x + 2, y + 2, w - 2, 1) + box(x + 2, y + 2, 1, h - 2), '{gleam}')
  }
  return { w: 2 * w, h: 2 * h, slice: null, body: `<linearGradient id="run" x2="0" y2="1"><stop stop-color="{joint}"/><stop offset="1" stop-color="{joint}" stop-opacity="0"/></linearGradient>${fill(box(0, 0, 2 * w, 2 * h), '{tile}')}${panel(0, 0)}${panel(w, 0)}${panel(0, h)}${panel(w, h)}` }
}
/** Iron rings, bolted together: what a tunnel is lined with. */
function tunnel() {
  const w = 220, h = 300, flange = (x, y, a, b) => fill(box(x, y, a, b), '{tile}') + fill(a > b ? box(x, y, a, 1) + box(x, y + b - 1, a, 1) : box(x, y, 1, b) + box(x + a - 1, y, 1, b), '{joint}')
  const lamp = (x, y) => `<circle cx="${x}" cy="${y}" r="9" fill="{signal}" opacity=".13"/><circle cx="${x}" cy="${y}" r="2.6" fill="{signal}" opacity=".75"/>`, bolt = (x, y) => `<circle cx="${x}" cy="${y}" r="2.6" fill="{gleam}"/>`
  return { w: 2 * w, h, slice: null, body: fill(box(0, 0, 2 * w, h), '{shade}') + [0, 1].map((k) => { const x = k * w, y = k ? 190 : 60; return flange(x + 15, y, w - 15, 15) + many(3, (i) => bolt(x + 55 + i * 62, y + 7.5)) + flange(x, -2, 15, h + 4) + many(6, (i) => bolt(x + 7.5, 25 + i * 50)) }).join('') + lamp(117, 140) }
}
/** The track a switch runs on: straight on, over the points, and straight on again. */
const points = (c) => ({ w: 44, h: 24, slice: null, body: `<path fill="none" stroke="${c}" stroke-width="4" d="M4 16.5h13.5l9-9H40"/>` })
/** A carriage for a slider to push along, its windows in whatever can be seen on the colour. */
const car = { w: 40, h: 24, slice: null, body: '<path fill="{pour}" stroke="{surface}" stroke-width="2" d="M8 2h24l6.5 7v9.5a3 3 0 0 1-3 3h-31a3 3 0 0 1-3-3V9z"/><path fill="{onpour}" d="M8.3 5.5h1.7v6H4.4V9.7zM30 5.5h1.7l3.9 4.2v1.8H30zM12.5 5.5h6.5v6h-6.5zM21 5.5h6.5v6H21z"/><path fill="{onpour}" opacity=".3" d="M2 15.5h36v2H2z"/>' }
const art = { tiles: tiles(), concrete: concrete(), tunnel: tunnel(), 'points-off': points('{edge}'), 'points-on': points('{onpour}'), car }
/** The train on the map, from above: a coach with 45-degree corners, a windscreen at either end, and its lights on. */
const coach = '<path class="metro-body" d="M11 3h58l8 8v14l-8 8H11l-8-8V11z"/><path class="metro-roof" d="M15 7.5h50v21H15z"/><path class="metro-lit" d="M18 11.5h9.5v13H18zM29.5 11.5H39v13h-9.5zM41 11.5h9.5v13H41zM52.5 11.5H62v13h-9.5z"/><path class="metro-screen" d="M11 8v20l-4-4V12zM69 8v20l4-4V12z"/>'
const spare = (s) => s.replace(/(\.\d*?[1-9])0+(?!\d)/g, '$1')
writeFileSync('src/look/worlds/metro.json', spare(JSON.stringify({ art, car: coach })))

// ---- what's cut out of a colour: the pictogram on the page's sign, and the tracks of the depot
const STOPS = { convert: 'Repeat', download: 'Download', compress: 'Minimize2', clean: 'ShieldCheck', video: 'Scissors', sound: 'AudioLines', photo: 'Image', pdf: 'FileText', rename: 'TextCursorInput', history: 'History', clips: 'Clapperboard', record: 'MonitorDot', settings: 'Settings2' }
const mask = (w, h, body) => `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}">${body}</svg>`).replace(/%20/g, ' ').replace(/%3D/g, '=').replace(/%3A/g, ':').replace(/%2F/g, '/').replace(/%22/g, "'")}")`
const yard = mask(32, 38, '<path fill="none" stroke="#000" stroke-width="4.7" d="M16 0v32M16 3.5L5.5 14V32M16 3.5L26.5 14V32"/><path fill="none" stroke="#000" stroke-width="3.4" d="M1.5 33.5h8M12 33.5h8M22.5 33.5h8"/>')
writeFileSync('src/look/worlds/metro.art.css', `/* Drawn by scripts/worlds/metro.mjs. */\n:root[data-look='metro'] { --m-yard: ${spare(yard)};\n${Object.entries(STOPS).map(([id, n]) => `  --m-${id}: ${mask(24, 24, DRAW[n].map(shape).join('').replaceAll('currentColor', '#000'))};`).join('\n')} }\n${Object.keys(STOPS).map((id) => `:root[data-look='metro'][data-metro-stop='${id}'] { --m-sign: var(--m-${id}); }`).join('\n')}\n`)
console.log(Object.keys(art).length, 'pieces,', Object.keys(STOPS).length, 'stops')
