import type { LogoArt } from '../logo'

// The name as it would stand over a theatre's doors, in capitals built with a compass and a rule: one thick stroke in each letter, cut lengthways by two fine
// lines, and the rest thin, with the waists low. The D is the dial over the lift turned on its side: half a sun engraved in the glass, and the liquid rises over it.
const H = 344, THICK = 72, THIN = 24, GAP = 6.5, BAND = (THICK - 2 * GAP) / 3, n = (v: number) => +v.toFixed(1)
/** The D's outline, moved in by k. */
const glass = (k: number) => `M${k} ${k}H128A${172 - k} ${172 - k} 0 0 1 128 ${H - k}H${k}z`
const sun = [-75, -50, -25, 0, 25, 50, 75].map((deg) => { const a = (deg * Math.PI) / 180, c = Math.cos(a), s = Math.sin(a), far = Math.min(88 * c + Math.sqrt(7744 * c * c + 9680), 132 / Math.max(0.01, Math.abs(s))); return `M${n(38 + 48 * c)} ${n(172 + 48 * s)}L${n(38 + far * c)} ${n(172 + far * s)}` }).join('')

/** A thick stroke that leans by `lean` on its way down: three bands with a hair between them. */
const thick = (x: number, lean = 0) => [0, 1, 2].map((i) => { const l = x + i * (BAND + GAP); return `M${n(l)} 0h${n(BAND)}L${n(l + BAND + lean)} ${H}H${n(l + lean)}z` }).join('')
const box = (x: number, y: number, w: number, h: number) => `M${n(x)} ${y}h${n(w)}v${h}h${n(-w)}z`
/** The bands of the C run together into its thin ends. */
const round = (x: number) => {
  const at = (k: number) => { const r = 172 - k / 3; return { r: n(r), rx: n(172 - k), top: n(k / 3), y: n(172 - Math.sqrt(r * r - 64 * 64)) } }
  return [0, 1, 2].map((i) => {
    const a = at(i * (BAND + GAP)), b = at(i * (BAND + GAP) + BAND), m = x + 172, e = x + 236
    return `M${e} ${a.y}A${a.r} ${a.r} 0 0 0 ${m} ${a.top}A${a.rx} ${a.r} 0 0 0 ${m} ${n(H - a.top)}A${a.r} ${a.r} 0 0 0 ${e} ${n(H - a.y)}V${n(H - b.y)}A${b.r} ${b.r} 0 0 1 ${m} ${n(H - b.top)}A${b.rx} ${b.r} 0 0 1 ${m} ${b.top}A${b.r} ${b.r} 0 0 1 ${e} ${b.y}z`
  }).join('')
}
const E = 336, C = 516, A = 754, N = 1030, T = 1288
const letters = [
  thick(E) + box(E + THICK - 1, 0, 82, THIN) + box(E + THICK - 1, 206, 62, THIN) + box(E + THICK - 1, H - THIN, 88, THIN),
  round(C),
  thick(A + 88, 90) + `M${A + 88} 0h26L${A + 26} ${H}H${A}z` + box(A + 44, 250, 112, THIN),
  thick(N, 164) + box(N, 0, THIN, H) + box(N + 212, 0, THIN, H),
  thick(T + 66) + box(T, 0, 204, THIN),
]

/** A fan of brass on black lacquer, in a frame with stepped corners. */
const fan = Array.from({ length: 15 }, (_, i) => { const a = ((i - 7) * 11.6 * Math.PI) / 180, w = ((i % 2 ? 1.5 : 3.4) * Math.PI) / 180, p = (f: number, r: number) => `${n(256 + r * Math.sin(f))} ${n(452 - r * Math.cos(f))}`, far = i % 2 ? 330 : 384; return `M${p(a - w, 74)}L${p(a - w, far)}L${p(a, far + 16)}L${p(a + w, far)}L${p(a + w, 74)}z` }).join('')
const frame = (k: number, s = 20) => `M${k + 2 * s} ${k}H${512 - k - 2 * s}v${s}h${s}v${s}h${s}V${512 - k - 2 * s}h${-s}v${s}h${-s}v${s}H${k + 2 * s}v${-s}h${-s}v${-s}h${-s}V${k + 2 * s}h${s}v${-s}h${s}z`

export default {
  box: [300, H], wide: T + 204, inside: glass(38.5), wave: { high: 26, long: 300 },
  back: `<path d="${glass(39)}" fill="currentColor" opacity=".1"/><path d="${sun}" stroke="currentColor" stroke-width="7" opacity=".42" fill="none"/><path d="M38 138a34 34 0 0 1 0 68z" fill="currentColor" opacity=".5"/>`,
  front: `<path d="${sun}" stroke="#fff" stroke-width="5" opacity=".16" fill="none"/><path d="${glass(0)}${glass(14)}${glass(21)}${glass(40)}" fill="currentColor" fill-rule="evenodd"/>`,
  letters: `<path d="${letters.join('')}" fill="currentColor"/>`,
  tile: `<defs><linearGradient id="{id}lacquer" x2="0" y2="1"><stop stop-color="#2a2419"/><stop offset=".5" stop-color="#110f0b"/><stop offset="1" stop-color="#070604"/></linearGradient><linearGradient id="{id}brass" x1="0" y1="60" x2="0" y2="452" gradientUnits="userSpaceOnUse"><stop stop-color="#7c5c28" stop-opacity=".35"/><stop offset=".55" stop-color="#c49d54" stop-opacity=".6"/><stop offset="1" stop-color="#f5e1b0"/></linearGradient><linearGradient id="{id}rim" x2="1" y2="1"><stop stop-color="#7c5c28"/><stop offset=".3" stop-color="#f5e1b0"/><stop offset=".55" stop-color="#a57f3a"/><stop offset=".8" stop-color="#ecd49a"/><stop offset="1" stop-color="#7c5c28"/></linearGradient></defs><rect width="512" height="512" fill="url(#{id}lacquer)"/><path d="${fan}" fill="url(#{id}brass)"/><path d="${frame(26)}" fill="none" stroke="url(#{id}rim)" stroke-width="9"/><path d="${frame(44)}" fill="none" stroke="#c49d54" stroke-width="3" opacity=".7"/>`,
} satisfies LogoArt
