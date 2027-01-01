// What was found in a photo to hide: faces, or lines of text. Apart from the page so it can be tested.
import type { Area, Stroke } from '../lib/api'

export type Kind = 'faces' | 'text'
/** A stroke that hides something that was found says what, so that it can be taken back. */
export type Hidden = Stroke & { spot?: string }
export const tag = (kind: Kind, n: number) => `${kind} ${n}`

/** Each width needs a picture of its own to paint with, so they come in steps. */
const STEP = 1.15
/** A stroke of the privacy brush that covers all of a box. `w` and `h` are the photo's size in pixels. */
export function cover(a: Area, w: number, h: number, pixels: boolean): Stroke {
  const bw = a.w * w, bh = a.h * h, least = Math.min(w, h), low = Math.min(bw, bh)
  // No wider than the photo's shorter side, which is as wide as the brush gets.
  const size = Math.min(1, Math.max(0.01, STEP ** Math.ceil(Math.log((low * 1.25) / least) / Math.log(STEP) - 1e-9))), d = size * least
  // The corners are covered when the line stays this close to every edge.
  const x = Math.min(bw / 2, d * 0.3), y = Math.min(bh / 2, d * 0.3)
  const l = (a.x * w + x) / w, r = ((a.x + a.w) * w - x) / w, t = (a.y * h + y) / h, b = ((a.y + a.h) * h - y) / h
  // Along the middle of a narrow one, and round the inside of one that's as wide as the photo.
  const mid = (p: number, q: number) => (p + q) / 2
  const points: [number, number][] = d >= low * 1.25 - 1e-6 ? (bw >= bh ? [[l, mid(t, b)], [r, mid(t, b)]] : [[mid(l, r), t], [mid(l, r), b]]) : [[l, t], [r, t], [r, b], [l, b], [l, t]]
  return { points, size, pixels }
}
/** Hides everything that was found, on top of what's hidden already. Those of a width come together, which is quicker to draw. */
export function hideAll(hide: readonly Hidden[], kind: Kind, found: readonly Area[], w: number, h: number, pixels: boolean): Hidden[] {
  return [...showAll(hide, kind), ...found.map((a, n) => ({ ...cover(a, w, h, pixels), spot: tag(kind, n) })).sort((a, b) => a.size - b.size)]
}
export const showAll = (hide: readonly Hidden[], kind: Kind) => hide.filter((s) => !s.spot?.startsWith(`${kind} `))
/** Hides one of them, or shows it again. */
export function flick(hide: readonly Hidden[], kind: Kind, n: number, a: Area, w: number, h: number, pixels: boolean): Hidden[] {
  const spot = tag(kind, n)
  return hide.some((s) => s.spot === spot) ? hide.filter((s) => s.spot !== spot) : [...hide, { ...cover(a, w, h, pixels), spot }]
}
/** As the engine wants them. */
export const plain = (hide: readonly Hidden[]): Stroke[] => hide.map(({ points, size, pixels, erase }) => ({ points, size, pixels, ...(erase && { erase }) }))
/** What has been erased so far, in turn, up to and including `last`. What's hidden has no part in that: it goes on top, whenever it was painted. */
export const erasures = (hide: readonly Hidden[], last?: Hidden): Hidden[] => { const all = hide.filter((s) => s.erase); return last ? all.slice(0, all.indexOf(last) + 1) : all }

/** Where a box in the photo as it came is on the picture as it's shown. The photo is mirrored first, then turned. */
export function shown(a: Area, flip: boolean, turn: number): Area {
  const x = flip ? 1 - a.x - a.w : a.x, { y, w, h } = a
  return [{ x, y, w, h }, { x: 1 - y - h, y: x, w: h, h: w }, { x: 1 - x - w, y: 1 - y - h, w, h }, { x: y, y: 1 - x - w, w: h, h: w }][turn % 4]
}
