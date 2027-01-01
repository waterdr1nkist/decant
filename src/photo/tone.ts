// Light, as numbers. lit() in photos.rs does the same sums, so what you see is what's saved.
export type Light = { exposure: number; brightness: number; contrast: number }
export const isLit = (l: Light) => l.exposure !== 0 || l.brightness !== 0 || l.contrast !== 0

/** What each of 256 tones becomes. */
export function tones({ exposure, brightness, contrast }: Light): Uint8ClampedArray {
  const gain = 2 ** exposure, c = contrast / 100, steep = 1 + c * (c > 0 ? 1.5 : 0.8)
  return Uint8ClampedArray.from({ length: 256 }, (_, n) => {
    const v = n / 255, linear = (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4) * gain
    const on = (linear <= 0.0031308 ? linear * 12.92 : 1.055 * linear ** (1 / 2.4) - 0.055) + brightness * 0.004
    return Math.round(Math.min(1, Math.max(0, (Math.min(1, Math.max(0, on)) - 0.5) * steep + 0.5)) * 255)
  })
}

/** How coarse the squares or the blur are, in pixels, as in photos.rs. */
export const coarse = (w: number, h: number, size: number) => Math.max(Math.max(w, h) / 64, (Math.min(1, Math.max(0.005, size)) * Math.min(w, h)) / 3, 2)

/** Where a point on the picture as it's shown is in the photo as it came. Both are fractions. The photo is mirrored first, then turned. */
export function back([x, y]: [number, number], flip: boolean, turn: number): [number, number] {
  const [u, v] = [[x, y], [y, 1 - x], [1 - x, 1 - y], [1 - y, x]][turn % 4]
  return [flip ? 1 - u : u, v]
}
