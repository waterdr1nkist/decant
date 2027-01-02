// Decant's name as a railway: every letter is a length of track, all of one width, that only ever runs straight or turns by 45 degrees. The D is the window
// of a carriage, and the liquid stands in it.
import type { LogoArt } from '../logo.ts'

type Point = [x: number, y: number]
const W = 50, H = 340, n = (v: number) => +v.toFixed(1)
/** A line through some places, going round its 45-degree corners in a wide curve, as track does. Square corners stay square. */
function track(at: Point[], wide: number, closed = false) {
  const all = at.length, out: string[] = []
  at.forEach(([x, y], i) => {
    const [px, py] = at[(i + all - 1) % all], [qx, qy] = at[(i + 1) % all], a = Math.hypot(px - x, py - y), b = Math.hypot(qx - x, qy - y)
    const ux = (px - x) / a, uy = (py - y) / a, vx = (qx - x) / b, vy = (qy - y) / b, turn = Math.PI - Math.acos(Math.max(-1, Math.min(1, ux * vx + uy * vy)))
    if ((!closed && (i === 0 || i === all - 1)) || turn > 1 || turn < 0.01) { out.push(`${out.length ? 'L' : 'M'}${n(x)} ${n(y)}`); return }
    const cut = Math.min(wide * Math.tan(turn / 2), a / 2, b / 2), round = cut / Math.tan(turn / 2), way = ux * vy - uy * vx < 0 ? 1 : 0
    out.push(`${out.length ? 'L' : 'M'}${n(x + ux * cut)} ${n(y + uy * cut)}A${n(round)} ${n(round)} 0 0 ${way} ${n(x + vx * cut)} ${n(y + vy * cut)}`)
  })
  return out.join('') + (closed ? 'z' : '')
}
/** The D's own line, or that line moved `by` towards the middle. Where it turns by 45 degrees it moves less, so the glass is the same width all the way round. */
function window(by = 0) {
  const l = W / 2 + by, t = W / 2 + by, r = 268 - W / 2 - by, b = H - W / 2 - by, c = 96 - by * (2 - Math.SQRT2)
  return track([[l, t], [r - c, t], [r, t + c], [r, b - c], [r - c, b], [l, b]], Math.max(8, 74 - by), true)
}
const top = H - 240 + W / 2, low = H - W / 2, mid = (top + low) / 2
/** The letters after the D, each from its own left edge, with its width and the room after it. */
const letters: { lines: Point[][]; wide: number; gap: number }[] = [
  { lines: [[[W / 2, mid], [177, mid], [177, top + 52], [125, top], [77, top], [W / 2, top + 52], [W / 2, low - 52], [77, low], [180, low]]], wide: 202, gap: 32 },
  { lines: [[[164, top], [77, top], [W / 2, top + 52], [W / 2, low - 52], [77, low], [164, low]]], wide: 164, gap: 28 },
  { lines: [[[34, top], [125, top], [177, top + 52], [177, H]], [[177, mid], [56, mid], [W / 2, mid + 31], [W / 2, low - 31], [56, low], [177, low]]], wide: 202, gap: 44 },
  { lines: [[[W / 2, H], [W / 2, top - W / 2]], [[W / 2, top], [122, top], [174, top + 52], [174, H]]], wide: 199, gap: 24 },
  { lines: [[[56, 40], [56, low - 52], [108, low], [146, low]], [[0, top], [146, top]]], wide: 146, gap: 0 },
]
let at = 268 + 36
const lines = letters.map(({ lines, wide, gap }) => { const d = lines.map((l) => track(l.map(([x, y]) => [x + at, y] as Point), 46)).join(''); at += wide + gap; return d }).join('')

export default {
  box: [268, H], wide: at, wave: { high: 20, long: 340 },
  inside: window(W / 2 - 1.5), back: `<path d="${window(W / 2 - 1.5)}" fill="currentColor" opacity=".14"/>`,
  front: `<path d="${window()}" fill="none" stroke="currentColor" stroke-width="${W}"/>`,
  letters: `<path d="${lines}" fill="none" stroke="currentColor" stroke-width="${W}"/>`,
  tile: '<path d="M0 0h512v512H0z" fill="#d1291f"/><path d="M-20 430H118c17 0 33-6 45-18L580 -5" fill="none" stroke="#a81d15" stroke-width="74"/>',
} satisfies LogoArt
