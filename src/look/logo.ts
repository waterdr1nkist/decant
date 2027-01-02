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

export type Paint = { /** The tile. */ tile: string; tile2: string; /** The glass: the outline of the D. */ glass: string; pale: string; pour: string; deep: string; /** How the look you're in draws it. */ art?: LogoArt }

/** A look's own drawing of the name. Its D is always a vessel that the liquid rises and falls in. The pieces of SVG may use `currentColor` for the ink,
    var(--pour), var(--pour-pale) and var(--pour-deep) for the liquid, and {id} to keep the names of gradients apart. */
export type LogoArt = {
  /** The D on its own, and how wide the whole name is, in the units everything here is drawn in. */ box: readonly [w: number, h: number]; wide: number
  /** Where the liquid shows, as one outline. A hair larger than the hole in the glass, so that no gap is seen. */ inside: string
  /** How high its waves are (0 is level), how long, and whether they're steps. In the same units. */ wave?: { high: number; long: number; step?: boolean }
  /** Behind the liquid, and in front of it. */ back?: string; front: string
  /** e, c, a, n and t. The mark is used without them where there's no room. */ letters: string
  /** What's behind the mark as an app icon, 512 square. {tile} and {tile2} are the theme's own colours. */ tile?: string
}
/** One wave, drawn on for as long as it takes to slide a whole one sideways without an end showing. */
export function wave(art: LogoArt, y: number, from: number) {
  const [w, h] = art.box, { high, long, step } = art.wave ?? { high: 36, long: 400 }, half = long / 2, n = (v: number) => +v.toFixed(1), times = Math.ceil((w * 3.2) / long) + 1
  const x = n(-w * 1.2 - long * from)
  if (step) return `M${x} ${n(y)}${`h${n(half)}v${n(-high)}h${n(half)}v${n(high)}`.repeat(times + 1)}V${n(h * 2.3)}H${x}z`
  return `M${x} ${n(y)}c${n(half * 0.36)}-${n(high)} ${n(half * 0.64)}-${n(high)} ${n(half)} 0${`s${n(half * 0.64)} ${n(high)} ${n(half)} 0s${n(half * 0.64)}-${n(high)} ${n(half)} 0`.repeat(times)}V${n(h * 2.3)}H${x}z`
}
/** The one every other is measured against, and what a look has until it has its own. */
export const CLASSIC: LogoArt = {
  box: [308, 344], wide: WIDE, inside: FILLED, wave: { high: 35, long: 400 }, back: `<path d="${INSIDE}" fill="currentColor" opacity=".16"/>`, front: `<path d="${RIM}" fill="currentColor" fill-rule="evenodd"/>`,
  letters: `<g fill="none" stroke="currentColor" stroke-linejoin="round">${LETTERS.map((l) => `<path stroke-width="${l.w}" d="${l.d}"/>`).join('')}</g>`,
}

/** The mark on its own, in a 308 x 344 space. `id` keeps two drawings on one page apart. */
export function mark(id: string, p: Pick<Paint, 'glass' | 'pale' | 'pour' | 'deep'>, level = 0) {
  return `<clipPath id="${id}v"><path d="${FILLED}"/></clipPath><linearGradient id="${id}l" x1="0" y1="140" x2="0" y2="344" gradientUnits="userSpaceOnUse"><stop stop-color="${p.pale}"/><stop offset=".42" stop-color="${p.pour}"/><stop offset="1" stop-color="${p.deep}"/></linearGradient>` +
    `<path d="${INSIDE}" fill="${p.glass}" opacity=".16"/><path d="${RIM}" fill="${p.glass}" fill-rule="evenodd"/><g clip-path="url(#${id}v)"><path d="${FAR}" transform="translate(0 ${level})" fill="${p.deep}" opacity=".78"/><path d="${NEAR}" transform="translate(0 ${level})" fill="url(#${id}l)"/></g>`
}
/** A piece of a look's drawing as a picture by itself, where the page's colours don't reach. */
export const painted = (svg: string, id: string, p: Paint) => svg.replaceAll('{id}', id).replaceAll('{tile}', p.tile).replaceAll('{tile2}', p.tile2).replaceAll('currentColor', p.glass).replaceAll('var(--pour-pale)', p.pale).replaceAll('var(--pour-deep)', p.deep).replaceAll('var(--pour)', p.pour)
/** A look's own mark, half full, in the same 308 x 344 space. */
export function markOf(id: string, p: Paint, art: LogoArt) {
  const [w, h] = art.box, s = Math.min(308 / w, 344 / h), n = (v: number) => +v.toFixed(3)
  return `<clipPath id="${id}v"><path d="${art.inside}"/></clipPath><linearGradient id="${id}l" x1="0" y1="${n(h * 0.4)}" x2="0" y2="${h}" gradientUnits="userSpaceOnUse"><stop stop-color="${p.pale}"/><stop offset=".42" stop-color="${p.pour}"/><stop offset="1" stop-color="${p.deep}"/></linearGradient>` +
    `<g transform="translate(${n((308 - w * s) / 2)} ${n((344 - h * s) / 2)}) scale(${n(s)})">${painted(art.back ?? '', id, p)}<g clip-path="url(#${id}v)"><path d="${wave(art, h * 0.436, 0.5)}" fill="${p.deep}" opacity=".78"/><path d="${wave(art, h * 0.5, 0.1)}" fill="url(#${id}l)"/></g>${painted(art.front, id, p)}</g>`
}

/** The name as one drawing. */
export const wordmark = (ink: string, p: Pick<Paint, 'glass' | 'pale' | 'pour' | 'deep'>) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${WIDE} 344">${mark('d', p)}<g fill="none" stroke="${ink}" stroke-linejoin="round">${LETTERS.map((l) => `<path stroke-width="${l.w}" d="${l.d}"/>`).join('')}</g></svg>`
