// Deck: the name as it's cut into the front of an amplifier, squared off, with a bridge wherever a stencil needs one. The liquid is a level meter.
import type { LogoArt } from '../logo.ts'

const LINE = 46, SLIT = 15, R = 46, h = LINE / 2, top = 108 + h, base = 344 - h, n = (v: number) => +v.toFixed(1)
/** A corner that's a little squarer than a circle. `over` is one that starts out level, and otherwise it starts upright. */
const bend = (x1: number, y1: number, x2: number, y2: number, over = false) => {
  const k = 0.64, a = over ? [x1 + (x2 - x1) * k, y1] : [x1, y1 + (y2 - y1) * k], b = over ? [x2, y2 - (y2 - y1) * k] : [x2 - (x2 - x1) * k, y2]
  return `C${[...a, ...b, x2, y2].map(n).join(' ')}`
}
/** The D: a post, and a bowl that stands a slit away from it. */
const D = (() => { const r = 308 - h, c = 76; return `M${h} 0V344M${LINE + SLIT} ${h}H${r - c}${bend(r - c, h, r, h + c, true)}V${base - c}${bend(r, base - c, r - c, base)}H${LINE + SLIT}` })()
/** Six bars, and three of them are lit when it's half full. */
const bars = (() => { const from = LINE + 15, high = (344 - 2 * from - 5 * 15) / 6; return Array.from({ length: 6 }, (_, i) => `M${LINE + SLIT} ${n(from + i * (high + 15))}H${308 - LINE - 18}v${n(high)}H${LINE + SLIT}z`).join('') })()

/** e, c, a, n and t, each from the same few parts. */
const drawn = (() => {
  const W = 214, out: string[] = []
  const back = (l: number) => `M${l + R + 4} ${top}H${l + R}${bend(l + R, top, l, top + R, true)}V${base - R}${bend(l, base - R, l + R, base)}H${l + R + 4}`
  let x = 308 + 32
  { const l = x + h, e = x + W - h, arm = l + R + 4 + SLIT; out.push(`${back(l)}M${l + h + SLIT} 226H${e}V${top + R}${bend(e, top + R, e - R, top)}H${arm}M${arm} ${base}H${e + h - 4}`); x += W + 26 }
  { const l = x + h, e = x + W - 14, arm = l + R + 4 + SLIT; out.push(`${back(l)}M${e} ${top}H${arm}M${arm} ${base}H${e}`); x += W + 10 }
  // The a is the e turned round, on a straight post.
  { const l = x + h, e = x + W - h, q = R * 0.8, s = R * 0.3; out.push(`M${x + 8} ${top}H${e - R - 4 - SLIT}M${e - R - 4} ${top}H${e - R}${bend(e - R, top, e, top + R, true)}V344M${e - h - SLIT} 230H${n(l + q)}${bend(l + q, 230, l, 230 + q, true)}V${n(base - s)}${bend(l, base - s, l + s, base)}H${e - h - SLIT}`); x += W + 32 }
  { const l = x + h, e = x + W - h; out.push(`M${l} 108V344M${l + h + SLIT} ${top}H${e - R}${bend(e - R, top, e, top + R, true)}V344`); x += W + 22 }
  { const l = x + 32 + h; out.push(`M${l} 40V${base - 40}${bend(l, base - 40, l + 40, base)}H${x + 146}M${x} ${top}H${x + 146}`); x += 146 }
  return { d: out.join(''), wide: Math.ceil(x) }
})()

/** Brushed metal: the same fine scratches every time. */
const brushed = (() => {
  let seed = 5
  const scratch = (colour: string, strong: number) => `<path d="${Array.from({ length: 46 }, () => `M0 ${n(((seed = (seed * 16807) % 2147483647) / 2147483647) * 512)}h512`).join('')}" stroke="${colour}" stroke-opacity="${strong}" stroke-width="2.2"/>`
  return scratch('#fff', 0.075) + scratch('#000', 0.13) + scratch('#fff', 0.045)
})()

export default {
  box: [308, 344], wide: drawn.wide, inside: bars,
  // Level, and only one surface: a step this long never comes into view, and it puts the liquid behind exactly as low as the one in front.
  wave: { high: -22, long: 2000, step: true },
  back: `<path d="${bars}" fill="currentColor" fill-opacity=".16"/>`,
  front: `<path d="${D}" fill="none" stroke="currentColor" stroke-width="${LINE}"/>`,
  letters: `<path d="${drawn.d}" fill="none" stroke="currentColor" stroke-width="${LINE}"/>`,
  tile: `<linearGradient id="{id}-a" x1="0" y1="0" x2="0" y2="1"><stop stop-color="{tile2}"/><stop offset="1" stop-color="{tile}"/></linearGradient><path d="M0 0h512v512H0z" fill="url(#{id}-a)"/>${brushed}`,
} satisfies LogoArt
