// The sums behind cropping, apart from the page so they can be tested.
import type { Area } from './api'

export const SHAPES = {
  whole: 'None', free: 'Free', '1:1': '1:1 (square)', '16:9': '16:9 (landscape)', '9:16': '9:16 (vertical)', '4:3': '4:3', '3:4': '3:4', '3:2': '3:2', '2:3': '2:3', '5:4': '5:4', '4:5': '4:5 (portrait)',
} as const
export type Shape = keyof typeof SHAPES

/** Width over height a chosen shape must keep, if any. */
export const ratioOf = (s: Shape) => { const [a, b] = s.split(':').map(Number); return b ? a / b : null }
/** What a shape becomes when the picture is turned on its side: 4:5 is 5:4 then. */
export const onItsSide = (s: Shape): Shape => { const t = s.split(':').reverse().join(':'); return t in SHAPES ? (t as Shape) : 'free' }
/** The box a shape starts with, on a picture this big. */
export function boxFor(s: Shape, w: number, h: number, was: Area | null): Area | null {
  const ratio = ratioOf(s)
  if (s === 'whole') return null
  if (!ratio) return was ?? { x: 0.1, y: 0.1, w: 0.8, h: 0.8 }
  // The biggest box of that shape, in the middle.
  const k = (ratio * h) / w, bw = Math.min(1, k), bh = Math.min(1, 1 / k)
  return { x: (1 - bw) / 2, y: (1 - bh) / 2, w: bw, h: bh }
}

/** The smallest a side may be, as a fraction of the picture. */
export const LEAST = 0.08
const hold = (v: number, a: number, b: number) => Math.min(Math.max(v, a), Math.max(a, b))
/** The same box somewhere else, never over the edge. */
export const slide = (f: Area, mx: number, my: number): Area => ({ ...f, x: hold(f.x + mx, 0, 1 - f.w), y: hold(f.y + my, 0, 1 - f.h) })
/**
 * A box with one corner or edge pulled by `mx` and `my`. `dx` and `dy` say which: -1 is left or top, 1 is right or bottom, and 0 leaves that
 * direction alone. What's opposite stays where it is. `k` is the width over the height it has to keep, both as fractions of the picture.
 */
export function pull(f: Area, dx: number, dy: number, mx: number, my: number, k: number | null = null): Area {
  const right = f.x + f.w, bottom = f.y + f.h
  // Pulling one edge of a fixed shape, the other direction grows from its middle, as far as the nearer side of the picture.
  const roomW = dx > 0 ? 1 - f.x : dx < 0 ? right : k ? 2 * Math.min(f.x + f.w / 2, 1 - f.x - f.w / 2) : f.w
  const roomH = dy > 0 ? 1 - f.y : dy < 0 ? bottom : k ? 2 * Math.min(f.y + f.h / 2, 1 - f.y - f.h / 2) : f.h
  // A box against the edge may have less room than the least. Then it's as large as it can be.
  let w = dx ? hold(f.w + mx * dx, Math.min(LEAST, roomW), roomW) : f.w
  let h = dy ? hold(f.h + my * dy, Math.min(LEAST, roomH), roomH) : f.h
  if (k) {
    const most = Math.min(roomW, roomH * k), least = Math.min(most, Math.max(LEAST, LEAST * k))
    w = hold(dx && dy ? Math.max(w, h * k) : dx ? w : h * k, least, most)
    h = w / k
  }
  const x = dx > 0 ? f.x : dx < 0 ? right - w : k ? f.x + (f.w - w) / 2 : f.x
  const y = dy > 0 ? f.y : dy < 0 ? bottom - h : k ? f.y + (f.h - h) / 2 : f.y
  return { x: hold(x, 0, 1 - w), y: hold(y, 0, 1 - h), w, h }
}
