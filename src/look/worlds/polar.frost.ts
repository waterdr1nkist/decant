// Frost, grown when Northern Lights is put on. On a window it grows like ferns: a bent stem with branches off both sides at the one angle ice knows,
// 60 degrees, and branches on those. There are tens of thousands of needles, so they're drawn once on a canvas and are only a picture from then on.
const SIXTH = Math.PI / 3
/** Chance that comes out the same every time. */
const chance = (seed: number) => () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296 }
type Chance = () => number

function needle(c: CanvasRenderingContext2D, x: number, y: number, a: number, l: number, w: number) {
  const nx = (-Math.sin(a) * w) / 2, ny = (Math.cos(a) * w) / 2
  c.moveTo(x + nx, y + ny); c.lineTo(x + Math.cos(a) * l, y + Math.sin(a) * l); c.lineTo(x - nx, y - ny)
}
function fern(c: CanvasRenderingContext2D, r: Chance, x: number, y: number, a: number, long: number, bent: number, reach = 0.4) {
  const step = 6.5, n = Math.max(4, Math.round(long / step))
  c.beginPath()
  for (let i = 0; i < n; i++) {
    const t = i / n, thick = 2.3 * (1 - t * 0.8), full = long * reach * Math.min(1, (t + 0.06) / 0.26) * (1 - t) ** 0.85
    needle(c, x, y, a, step * 1.9, thick)
    for (const side of [1, -1]) {
      const l = full * (0.66 + r() * 0.44), b = a + side * SIXTH * (0.88 + r() * 0.16)
      if (l < 3) continue
      needle(c, x, y, b, l, Math.max(0.8, thick * 0.6))
      for (let k = 1, m = Math.min(7, Math.floor(l / 6)); k <= m; k++) { const u = k / (m + 1), s = l * 0.36 * (1 - u * 0.66) * (0.7 + r() * 0.4); for (const o of [1, -1]) if (s > 1.6) needle(c, x + Math.cos(b) * l * u, y + Math.sin(b) * l * u, b + o * SIXTH, s, 0.75) }
    }
    x += Math.cos(a) * step; y += Math.sin(a) * step; a += (bent / n) * (0.5 + r())
  }
  c.fill()
}

/** Frost that has come in from a corner of the window. It's drawn for the top left. */
export function corner(canvas: HTMLCanvasElement, seed: number, colour: string, thick: number) {
  const c = canvas.getContext('2d')!, r = chance(seed), w = canvas.width, mist = c.createRadialGradient(0, 0, 0, 0, 0, w * 0.62)
  mist.addColorStop(0, `${colour}8c`); mist.addColorStop(0.5, `${colour}2e`); mist.addColorStop(1, `${colour}00`)
  c.clearRect(0, 0, w, w); c.globalAlpha = thick; c.fillStyle = mist; c.fillRect(0, 0, w, w); c.fillStyle = colour
  for (let i = 0; i < 8; i++) { c.globalAlpha = 0.34 + r() * 0.4; fern(c, r, -8, -8, 0.06 + (i / 7) * (Math.PI / 2 - 0.12) + (r() - 0.5) * 0.1, w * (0.42 + 0.5 * r()), (r() - 0.5) * 0.9, 0.3) }
  for (let i = 0; i < 9; i++) { const along = w * (0.12 + 0.085 * i), down = i % 2 > 0; c.globalAlpha = 0.5 * (1 - along / w) + 0.16; fern(c, r, down ? along : -4, down ? -4 : along, down ? 1.25 - r() * 0.5 : 0.3 + r() * 0.5, w * 0.34 * (1.1 - along / w) * (0.7 + r() * 0.5), down ? -0.5 : 0.5, 0.42) }
}
/** A frosted pane with a hole rubbed clear in the middle. New crystals have begun to grow back in from its rim. `thick` is how much mist there is between the ferns. */
export function pane(wide: number, high: number, colour: string, thick: number) {
  const canvas = document.createElement('canvas'), c = Object.assign(canvas, { width: wide, height: high }).getContext('2d')!, r = chance(41), x = wide / 2, y = high / 2, on = (a: number, k: number): [number, number] => [x + Math.cos(a) * x * k, y + Math.sin(a) * y * k]
  const round = (stops: [number, string][], how: GlobalCompositeOperation) => { c.save(); c.globalCompositeOperation = how; c.globalAlpha = how === 'source-over' ? thick : 1; c.translate(x, y); c.scale(x, y); const g = c.createRadialGradient(0, 0, 0, 0, 0, 1.42); for (const [at, colour] of stops) g.addColorStop(at / 1.42, colour); c.fillStyle = g; c.fillRect(-1, -1, 2, 2); c.restore() }
  round([[0.62, `${colour}00`], [0.84, `${colour}59`], [1.1, `${colour}a6`], [1.42, `${colour}d9`]], 'source-over')
  c.fillStyle = colour
  for (let i = 0; i < 44; i++) { const a = (i / 44) * Math.PI * 2 + r() * 0.12, [fx, fy] = on(a, 1.02 + r() * 0.3); c.globalAlpha = 0.3 + r() * 0.45; fern(c, r, fx, fy, Math.atan2(y - fy, x - fx) + (r() - 0.5) * 1.5, high * (0.2 + r() * 0.24), (r() - 0.5) * 1.6, 0.36) }
  // The rim is the youngest and brightest: short, close together, and pointing in.
  for (let i = 0; i < 84; i++) { const a = (i / 84) * Math.PI * 2 + r() * 0.06, [fx, fy] = on(a, 0.86 + r() * 0.1); c.globalAlpha = 0.5 + r() * 0.5; fern(c, r, fx, fy, Math.atan2(y - fy, x - fx) + (r() - 0.5) * 1.1, high * (0.05 + r() ** 2 * 0.13), (r() - 0.5) * 0.9, 0.44) }
  round([[0, '#000'], [0.56, '#000'], [0.72, '#0000']], 'destination-out')
  // At night the trees are down there, and frost all over them is only noise. It's thinned out in front of them, and stays along the very edge.
  if (thick < 0.4) { c.globalCompositeOperation = 'destination-out'; c.globalAlpha = 0.46; c.translate(x, y * 1.58); c.scale(x * 0.9, y * 0.4); const g = c.createRadialGradient(0, 0, 0, 0, 0, 1); g.addColorStop(0.66, '#000'); g.addColorStop(1, '#0000'); c.fillStyle = g; c.fillRect(-1, -1, 2, 2) }
  return canvas
}

const SVG = 'http://www.w3.org/2000/svg'
/** Two or three fine lines that run from where something was pressed out to its edges. Gives back what makes them close again. */
export function crack(on: Element, px: number, py: number) {
  const box = on.getBoundingClientRect(), svg = document.createElementNS(SVG, 'svg'), cut = Math.min(7, box.height / 4), x0 = Math.min(box.width - 3, Math.max(3, px - box.left)), y0 = Math.min(box.height - 3, Math.max(3, py - box.top))
  let d = '', a = Math.random() * 6.3
  for (let i = 0, n = box.width > 60 ? 3 : 2; i < n; i++, a += 6.283 / n + (Math.random() - 0.5) * 0.8) {
    let x = x0, y = y0, b = a
    d += `M${x.toFixed(1)} ${y.toFixed(1)}`
    for (let k = 0; k < 9 && x > 0 && y > 0 && x < box.width && y < box.height; k++) { b = a + (Math.random() - 0.5) * 1.5; const l = 5 + Math.random() * 11; x += Math.cos(b) * l; y += Math.sin(b) * l; d += `L${x.toFixed(1)} ${y.toFixed(1)}` }
  }
  svg.setAttribute('aria-hidden', 'true')
  svg.style.cssText = `position:fixed;z-index:70;left:${box.left}px;top:${box.top}px;width:${box.width}px;height:${box.height}px;pointer-events:none;clip-path:polygon(${cut}px 0,calc(100% - ${cut}px) 0,100% ${cut}px,100% calc(100% - ${cut}px),calc(100% - ${cut}px) 100%,${cut}px 100%,0 calc(100% - ${cut}px),0 ${cut}px)`
  for (const [colour, off, w] of [['#0c2440', 0.9, 1], ['#fff', 0, 1.2]] as const) {
    const p = document.createElementNS(SVG, 'path')
    for (const [k, v] of Object.entries({ d, fill: 'none', stroke: colour, 'stroke-width': w, 'stroke-opacity': off ? 0.45 : 0.95, transform: `translate(${off} ${off})`, pathLength: 1, 'stroke-dasharray': '1 2', 'stroke-linejoin': 'bevel' })) p.setAttribute(k, String(v))
    svg.append(p); p.animate({ strokeDashoffset: [1, 0] }, { duration: 80, easing: 'ease-out' })
  }
  document.body.append(svg)
  return () => { svg.animate({ opacity: [1, 0.8, 0] }, { duration: 460, easing: 'ease-in', fill: 'forwards' }).finished.finally(() => svg.remove()) }
}
