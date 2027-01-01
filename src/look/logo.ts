// Decant's mark and its name. The mark is a D that's also a vessel, half full. In the name, it's the first letter, so its glass is a line
// as thick and as bright as the letters after it: however little liquid there is, it has to read as a D before anything else.
// Everything that shows the mark draws it from here: the sidebar, the taskbar, the icon by the clock, the splash and the installer.

/** The vessel, 308 wide and 344 tall. */
export const VESSEL = 'M0 58a58 58 0 0 1 58-58h78a172 172 0 0 1 0 344h-78a58 58 0 0 1-58-58z'
/** The room inside, `t` in from the outside all the way round. */
const inside = (t: number) => `M${t} 58a${58 - t} ${58 - t} 0 0 1 ${58 - t}-${58 - t}h78a${172 - t} ${172 - t} 0 0 1 0 ${344 - 2 * t}h-78a${58 - t} ${58 - t} 0 0 1-${58 - t}-${58 - t}z`
export const INSIDE = inside(44)
/** Where the liquid is cut off: a hair under the glass, so no gap shows between them. */
export const FILLED = inside(42)
/** The glass itself. */
export const RIM = VESSEL + INSIDE
/** A wave as it would be drawn for ever, so it can slide one whole wavelength (400) sideways without an end showing. */
const swell = (x: number, y: number, high: number) => `M${x} ${y}c72-${high} 128-${high} 200 0${`s128 ${high} 200 0s128-${high} 200 0`.repeat(3)}V760H${x}z`
export const FAR = swell(-630, 150, 34)
export const NEAR = swell(-440, 172, 36)

/** The letters after the D, as lines on the same baseline (344): each with its width. */
const drawn = (() => {
  const w = 50, x = 236, bar = 36, r = (x - w) / 2, top = 344 - x, cy = 344 - x / 2, n = (v: number) => +v.toFixed(1)
  const out: { d: string; w: number }[] = []
  const on = (c: number, deg: number) => `${n(c + r * Math.cos((deg * Math.PI) / 180))} ${n(cy + r * Math.sin((deg * Math.PI) / 180))}`
  let at = 308 + 26, c = at + r + w / 2
  // The bar of the e is a small wave, like the liquid in the D.
  const i = r + 2, y = cy - 4
  out.push({ d: `M${n(c + r)} ${n(y + bar / 2)}V${cy}A${r} ${r} 0 1 0 ${on(c, 47)}`, w })
  out.push({ d: `M${n(c - i)} ${y}c${n(i * 0.34)}-${n(i * 0.26)} ${n(i * 0.62)}-${n(i * 0.26)} ${i} 0s${n(i * 0.66)} ${n(i * 0.2)} ${i} 0`, w: bar })
  at = c + r + w / 2 + 14; c = at + r + w / 2
  out.push({ d: `M${on(c, -45)}A${r} ${r} 0 1 0 ${on(c, 45)}`, w })
  at = c + r * Math.SQRT1_2 + w / 2 + 12; c = at + r + w / 2
  out.push({ d: `M${n(c + r)} ${cy}A${r} ${r} 0 1 1 ${n(c + r)} ${n(cy - 0.1)}`, w }, { d: `M${n(c + r)} ${top}V344`, w })
  at = c + r + w / 2 + 30
  const arch = x - w - 26, s = n(at + w / 2)
  out.push({ d: `M${s} ${top}V344M${s} ${n(top + w / 2 + arch / 2)}a${arch / 2} ${arch / 2} 0 0 1 ${arch} 0V344`, w })
  at += w + arch + 16
  out.push({ d: `M${n(at + w / 2 + 22)} ${344 - x - 62}V${344 - w / 2 - 46}a46 46 0 0 0 46 46h24`, w }, { d: `M${n(at)} ${top + w / 2 - 3}h122`, w: w - 6 })
  return { out, wide: Math.ceil(at + 122) }
})()
export const LETTERS = drawn.out
/** How wide the whole name is. */
export const WIDE = drawn.wide

export type Paint = { /** The tile. */ tile: string; tile2: string; /** The glass: the outline of the D. */ glass: string; pale: string; pour: string; deep: string }

/** The mark on its own, in a 308 x 344 space. `id` keeps two drawings on one page apart. */
export function mark(id: string, p: Pick<Paint, 'glass' | 'pale' | 'pour' | 'deep'>, level = 0) {
  return `<clipPath id="${id}v"><path d="${FILLED}"/></clipPath><linearGradient id="${id}l" x1="0" y1="140" x2="0" y2="344" gradientUnits="userSpaceOnUse"><stop stop-color="${p.pale}"/><stop offset=".42" stop-color="${p.pour}"/><stop offset="1" stop-color="${p.deep}"/></linearGradient>` +
    `<path d="${INSIDE}" fill="${p.glass}" opacity=".16"/><path d="${RIM}" fill="${p.glass}" fill-rule="evenodd"/><g clip-path="url(#${id}v)"><path d="${FAR}" transform="translate(0 ${level})" fill="${p.deep}" opacity=".78"/><path d="${NEAR}" transform="translate(0 ${level})" fill="url(#${id}l)"/></g>`
}

/** The name as one drawing. */
export const wordmark = (ink: string, p: Pick<Paint, 'glass' | 'pale' | 'pour' | 'deep'>) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${WIDE} 344">${mark('d', p)}<g fill="none" stroke="${ink}" stroke-linejoin="round">${LETTERS.map((l) => `<path stroke-width="${l.w}" d="${l.d}"/>`).join('')}</g></svg>`
