// The aurora over Northern Lights. A real one is a thin sheet of light hanging from high up and folded like a curtain, seen from underneath. So that's what
// is drawn: a line that wanders over the ground, and above every step of it one narrow upright ray, brightest at its foot. Where the curtain
// turns away from you its rays crowd together, and the fold lights up by itself.
// It's small, drawn at a third of its size and stretched: light this soft has no sharp edges to lose, and it keeps a slow PC quiet.

type Curtain = { /** Across the window, from 0 to 1, and how far off: where it starts and where it ends. */ from: [x: number, far: number]; to: [x: number, far: number]; /** How many folds there are on the way, and how far each swings towards you and away. */ folds: number; deep: number; /** How high its foot hangs, and how long its rays are. */ high: number; long: number; rays: number; bright: number; seed: number }
const TAU = Math.PI * 2
/** One comes up from behind the hills on the left and passes over you on the right, which leaves the page's title a dark piece of sky. The other stays far off. */
const CURTAINS: Curtain[] = [
  { from: [1.1, 8.6], to: [-0.1, 5.4], folds: 3.3, deep: 3.4, high: 1.1, long: 1.5, rays: 380, bright: 0.42, seed: 0.37 },
  { from: [-0.12, 5.6], to: [1.18, 1.85], folds: 2.7, deep: 3.3, high: 0.9, long: 1.3, rays: 640, bright: 1, seed: 0.06 },
]
/** One ray, lying ready to be stretched: bright just above its foot, then a long fading tail from green through blue to violet. */
function ray(colours: string[]) {
  const c = new OffscreenCanvas(24, 160), g = c.getContext('2d')!, up = g.createLinearGradient(0, 160, 0, 0)
  for (const [at, k] of [[0, 0], [0.03, 0.55], [0.075, 1], [0.16, 0.72], [0.3, 0.4], [0.5, 0.2], [0.72, 0.08], [1, 0]]) up.addColorStop(at, tint(colours, at, k))
  g.fillStyle = up; g.fillRect(0, 0, 24, 160)
  // Soft on both sides.
  g.globalCompositeOperation = 'destination-in'
  const side = g.createLinearGradient(0, 0, 24, 0); for (let i = 0; i <= 12; i++) { const x = i / 12; side.addColorStop(x, `rgb(0 0 0 / ${Math.exp(-(((x - 0.5) * 5.2) ** 2) / 2).toFixed(3)})`) }
  g.fillStyle = side; g.fillRect(0, 0, 24, 160)
  return c
}
/** The colours are, from the foot up: the thin pink hem, green, blue-green and violet. */
function tint(c: string[], at: number, k: number) {
  const stop = at < 0.05 ? [0, at / 0.05] : at < 0.3 ? [1, (at - 0.05) / 0.25] : at < 0.62 ? [2, (at - 0.3) / 0.32] : [3, 0], [i, f] = stop, a = c[i].split(' ').map(Number), b = c[Math.min(3, i + 1)].split(' ').map(Number)
  return `rgb(${a.map((v, n) => Math.round(v + (b[n] - v) * f)).join(' ')} / ${k.toFixed(3)})`
}
export type Night = { /** Foot, body, upper and top colours, as "r g b". */ colours: string[]; bright: number }
export const NIGHTS: Record<'slate' | 'dark' | 'oled', Night> = {
  slate: { colours: ['190 150 200', '120 225 190', '110 180 210', '140 130 210'], bright: 0.5 },
  dark: { colours: ['214 120 190', '52 236 150', '36 176 176', '118 74 214'], bright: 0.74 },
  oled: { colours: ['255 110 200', '40 255 148', '22 190 190', '132 66 240'], bright: 1 },
}
/** `t` is in seconds. `gain` is how bright it is, and `flare` where a surge of light is on its way across: 0 is the left edge and 1 the right. */
export function aurora(canvas: HTMLCanvasElement) {
  const g = canvas.getContext('2d')!
  let sprite: OffscreenCanvas | undefined, night: Night | undefined
  return (now: Night, t: number, gain = 1, flare = -9) => {
    if (now !== night) { night = now; sprite = ray(now.colours) }
    const w = canvas.width, h = canvas.height, hills = h * 0.8
    g.globalCompositeOperation = 'source-over'; g.clearRect(0, 0, w, h); g.globalCompositeOperation = 'lighter'
    for (const c of CURTAINS) {
      const s = c.seed * TAU, n = c.rays, step = (Math.abs(c.to[0] - c.from[0]) * w) / n, xs = new Float32Array(n), far = new Float32Array(n)
      // It bends the way a river does: always turning, never closing into a ring. What's nearer to you swings wider.
      for (let i = 0, x = 0, z = 0; i < n; i++) {
        const u = i / (n - 1), a = TAU * c.folds * u + s, swing = 1.45 + 0.7 * Math.sin(a * 0.37 + t * 0.021), turn = swing * Math.sin(a + t * 0.05) + 0.62 * Math.sin(a * 2.37 + s - t * 0.08) + 0.3 * Math.sin(a * 5.3 + s * 2 + t * 0.13)
        far[i] = ((c.from[1] * c.to[1]) / (c.to[1] + (c.from[1] - c.to[1]) * u)) * (1 + z)
        xs[i] = x; x += Math.cos(turn) / far[i]; z += (Math.sin(turn) * c.deep) / n - z * 0.0025
      }
      const all = xs[n - 1]
      for (let i = 0; i < n; i++) {
        const u = i / (n - 1), away = far[i], x = (c.from[0] + ((c.to[0] - c.from[0]) * xs[i]) / all) * w
        // Brightness runs along the curtain in rays: wide slow ones, and fine quick ones on top.
        const q = Math.sin(TAU * u * 9 + t * 0.4 + 2.2 * Math.sin(TAU * u * 3.1 + s)), r = Math.sin(TAU * u * 31 - t * 0.8 + 1.7 * Math.sin(TAU * u * 7.3 + t * 0.21)), f = Math.sin(TAU * u * 83 + t * 1.5 + s)
        const glow = Math.max(0.1, 0.56 + 0.2 * q + 0.19 * r + 0.15 * f), end = Math.min(1, u * 7, (1 - u) * 9), surge = Math.exp(-(((x / w - flare) / 0.17) ** 2))
        const foot = hills - (h * c.high) / away, tall = ((h * c.long) / away) * (0.78 + 0.17 * q + 0.13 * r) * (1 + surge * 0.5), wide = Math.max(3, step * 3.4, (w * 0.05) / away)
        if (x < -wide || x > w + wide || foot < 0) continue
        g.globalAlpha = Math.min(1, c.bright * now.bright * glow * end * 0.3 * (gain + surge * 1.9))
        g.drawImage(sprite!, x - wide / 2, foot - tall, wide, tall)
      }
    }
  }
}
