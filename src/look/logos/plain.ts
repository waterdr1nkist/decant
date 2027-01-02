// Plain: one thin line, the same width everywhere, and nothing that isn't needed. The liquid stands a little way off the glass, so the D stays a D however
// full it is.
import { VESSEL, type LogoArt } from '../logo.ts'

const LINE = 38, GAP = 17, h = LINE / 2, r = 118 - h, mid = 226, top = 108, base = 344, half = Math.SQRT1_2
/** The outline of the D, this far in from its edge. */
const wall = (t: number) => `M${t} 58a${58 - t} ${58 - t} 0 0 1 ${58 - t}-${58 - t}h78a${172 - t} ${172 - t} 0 0 1 0 ${344 - 2 * t}h-78a${58 - t} ${58 - t} 0 0 1-${58 - t}-${58 - t}z`

/** e, c, a, n and t out of circles and straight lines. */
const drawn = (() => {
  const n = (v: number) => +v.toFixed(1), out: string[] = []
  const on = (c: number, up: 1 | -1) => `${n(c + r * half)} ${n(mid + up * r * half)}`
  let x = 308 + 38, c = x + 118
  out.push(`M${n(c - r)} ${mid}H${n(c + r)}A${r} ${r} 0 1 0 ${on(c, 1)}`)
  x = c + 118 + 30; c = x + 118
  out.push(`M${on(c, -1)}A${r} ${r} 0 1 0 ${on(c, 1)}`)
  x = c + r * half + h + 29; c = x + 118
  out.push(`M${n(c + r)} ${mid}a${r} ${r} 0 1 1 0-.1zM${n(c + r)} ${top}V${base}`)
  x = c + 118 + 42
  const arch = 174, s = n(x + h)
  out.push(`M${s} ${top}V${base}M${s} ${top + h + arch / 2}a${arch / 2} ${arch / 2} 0 0 1 ${arch} 0V${base}`)
  x += arch + LINE + 26
  out.push(`M${n(x + 44)} 40V${base - h - 52}a52 52 0 0 0 52 52h22M${n(x)} ${top + h}h118`)
  return { d: out.join(''), wide: Math.ceil(x + 118) }
})()

export default {
  flat: true,
  box: [308, 344], wide: drawn.wide, inside: wall(LINE + GAP),
  // Level, and only one surface: a step this long never comes into view, and it puts the liquid behind exactly as low as the one in front.
  wave: { high: -22, long: 2000, step: true },
  front: `<path d="${VESSEL}${wall(LINE)}" fill="currentColor" fill-rule="evenodd"/>`,
  letters: `<path d="${drawn.d}" fill="none" stroke="currentColor" stroke-width="${LINE}"/>`,
  tile: '<path d="M0 0h512v512H0z" fill="{tile}"/><path d="M0 0h512v512H0z" fill="{tile2}" opacity=".4"/>',
} satisfies LogoArt
