// Colour arithmetic for the themes: OKLCH in, colours a screen can show out, with contrast that can be promised.
// Lightness is 0 to 1, chroma about 0 to 0.37, hue in degrees.
export type Lch = readonly [l: number, c: number, h: number]
export type Rgb = readonly [r: number, g: number, b: number]

const RAD = Math.PI / 180
const toLinear = (v: number) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)
const toGamma = (v: number) => (v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055)

/** In light itself, where 0 to 1 is what a screen can show. */
export function linear([l, c, h]: Lch): Rgb {
  const a = c * Math.cos(h * RAD), b = c * Math.sin(h * RAD)
  const L = (l + 0.3963377774 * a + 0.2158037573 * b) ** 3
  const M = (l - 0.1055613458 * a - 0.0638541728 * b) ** 3
  const S = (l - 0.0894841775 * a - 1.291485548 * b) ** 3
  return [4.0767416621 * L - 3.3077115913 * M + 0.2309699292 * S, -1.2684380046 * L + 2.6097574011 * M - 0.3413193965 * S, -0.0041960863 * L - 0.7034186147 * M + 1.707614701 * S]
}
const inside = (c: Lch) => linear(c).every((v) => v >= -0.0002 && v <= 1.0002)

/** The strongest version of a colour that a normal screen can show. Only the chroma gives way, so it never changes hue or lightness. */
export function fit(c: Lch): Lch {
  if (c[0] <= 0) return [0, 0, c[2]]
  if (c[0] >= 1) return [1, 0, c[2]]
  if (inside(c)) return c
  let low = 0, high = c[1]
  for (let i = 0; i < 18; i++) { const mid = (low + high) / 2; if (inside([c[0], mid, c[2]])) low = mid; else high = mid }
  return [c[0], low, c[2]]
}
/** The most chroma this lightness and hue can have. */
export const most = (l: number, h: number) => fit([l, 0.4, h])[1]

export const rgb = (c: Lch): Rgb => linear(fit(c)).map((v) => Math.round(Math.min(1, Math.max(0, toGamma(v))) * 255)) as unknown as Rgb
export const hex = (c: Lch) => toHex(rgb(c))
export const toHex = (c: Rgb) => `#${c.map((v) => v.toString(16).padStart(2, '0')).join('')}`
export function fromHex(s: string): Rgb {
  const n = parseInt(s.length === 4 ? s.replace(/[^#]/g, '$&$&').slice(1) : s.slice(1), 16)
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255]
}
export function lch(s: string): Lch {
  const [r, g, b] = fromHex(s).map((v) => toLinear(v / 255))
  const L = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b)
  const M = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b)
  const S = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b)
  const a = 1.9779984951 * L - 2.428592205 * M + 0.4505937099 * S, B = 0.0259040371 * L + 0.7827717662 * M - 0.808675766 * S
  const c = Math.hypot(a, B)
  return [0.2104542553 * L + 0.793617785 * M - 0.0040720468 * S, c, c < 0.0004 ? 0 : (Math.atan2(B, a) / RAD + 360) % 360]
}

/** How bright a colour is, the way WCAG 2 counts it. */
export function luminance(s: string) {
  const [r, g, b] = fromHex(s).map((v) => toLinear(v / 255))
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}
/** WCAG 2 contrast, 1 to 21. Text needs 4.5, large text and the edges of controls need 3. */
export function contrast(a: string, b: string) {
  const x = luminance(a), y = luminance(b)
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05)
}
/** APCA contrast (0.0.98G). Closer to what eyes see, above all in dark mode, so it's a second opinion on the number above. Negative is light text on dark. */
export function apca(text: string, back: string) {
  const y = (s: string) => { const [r, g, b] = fromHex(s).map((v) => (v / 255) ** 2.4); const n = 0.2126729 * r + 0.7151522 * g + 0.072175 * b; return n < 0.022 ? n + (0.022 - n) ** 1.414 : n }
  const t = y(text), b = y(back)
  if (Math.abs(b - t) < 0.0005) return 0
  const s = b > t ? (b ** 0.56 - t ** 0.57) * 1.14 : (b ** 0.65 - t ** 0.62) * 1.14
  return Math.abs(s) < 0.1 ? 0 : (s > 0 ? s - 0.027 : s + 0.027) * 100
}

/** Moves a colour's lightness away from every background until it has the contrast asked for, and no further. */
export function against(c: Lch, backs: string[], ratio: number): Lch {
  const enough = (l: number) => { const s = hex([l, c[1], c[2]]); return backs.every((b) => contrast(s, b) >= ratio) }
  if (enough(c[0])) return c
  // Away from the backgrounds: up if they're dark, down if they're light.
  const up = backs.reduce((a, b) => a + luminance(b), 0) / backs.length < 0.18
  const end = up ? 1 : 0
  if (!enough(end)) return [end, 0, c[2]]
  let near = c[0], far = end
  for (let i = 0; i < 16; i++) { const mid = (near + far) / 2; if (enough(mid)) far = mid; else near = mid }
  return [far, c[1], c[2]]
}
/** Part of the way from one colour to another, without the grey middle that mixing opposite hues gives. */
export function mix(a: Lch, b: Lch, t: number): Lch {
  const turn = ((b[2] - a[2] + 540) % 360) - 180
  const hue = a[1] < 0.004 ? b[2] : b[1] < 0.004 ? a[2] : (a[2] + turn * t + 360) % 360
  return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, hue]
}
/** The same colour, but see-through. */
export const veil = (s: string, alpha: number) => `${s}${Math.round(alpha * 255).toString(16).padStart(2, '0')}`
