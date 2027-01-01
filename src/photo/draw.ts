import type { Mark, Stroke } from '../lib/api'
import type { Photo } from './bench.svelte'
import { coarse, isLit, tones } from './tone'

export type Back = { kind: 'keep' | 'clear' | 'colour' | 'blur'; colour: string }

const sheet = (w: number, h: number, read = false) => { const el = new OffscreenCanvas(Math.max(1, w), Math.max(1, h)); return { el, g: el.getContext('2d', { willReadFrequently: read })! } }

/** What one photo looks like under the brush, and with its strokes so far. Only one is on the bench, so only one is kept. */
let kept: { img: ImageBitmap; w: number; h: number; coarse: Map<string, OffscreenCanvas>; done: Stroke[]; on: ReturnType<typeof sheet> } | null = null
/** The whole picture in squares, or blurred, as hide() in photos.rs makes it. */
function rough(img: ImageBitmap, w: number, h: number, s: Stroke) {
  const size = coarse(w, h, s.size), step = s.pixels ? Math.round(size) : Math.max(1, size / 4)
  const cols = Math.ceil(w / step), rows = Math.ceil(h / step), small = sheet(cols, rows), out = sheet(w, h)
  small.g.imageSmoothingQuality = 'high'
  if (!s.pixels) small.g.filter = 'blur(4px)'
  // Once a little too large, so that the edges don't fade.
  const over = s.pixels ? 1 : 12
  small.g.drawImage(img, -over, -over, cols + over * 2, rows + over * 2)
  small.g.drawImage(img, 0, 0, w / step, h / step)
  out.g.imageSmoothingEnabled = !s.pixels
  out.g.drawImage(small.el, 0, 0, cols * step, rows * step)
  return out.el
}
const kind = (s: Stroke) => `${s.pixels} ${s.size}`
/** Strokes of one kind. */
function brush(g: OffscreenCanvasRenderingContext2D, img: ImageBitmap, w: number, h: number, all: Stroke[], had: Map<string, OffscreenCanvas>) {
  const [s] = all, key = kind(s), mask = sheet(w, h), m = mask.g
  if (!had.has(key)) had.set(key, rough(img, w, h, s))
  m.lineCap = m.lineJoin = 'round'
  m.lineWidth = s.size * Math.min(w, h)
  m.beginPath()
  // A line that goes nowhere still leaves a dot.
  for (const s of all) s.points.forEach(([x, y], i) => { if (!i) m.moveTo(x * w, y * h); m.lineTo(x * w, y * h) })
  m.stroke()
  m.globalCompositeOperation = 'source-in'
  m.drawImage(had.get(key)!, 0, 0)
  g.drawImage(mask.el, 0, 0)
}
/** The photo as it came, with what's hidden and its light. Turning, cropping and everything else comes after that. */
function ground(p: Photo, w: number, h: number): CanvasImageSource {
  const { hide } = p.look, img = p.pic!.img
  let on: CanvasImageSource = img
  if (hide.length) {
    const before = hide.slice(0, -1)
    if (kept?.img !== img || kept.w !== w || kept.h !== h || kept.done.length > before.length || kept.done.some((s, i) => s !== before[i])) {
      kept = { img, w, h, coarse: kept?.img === img && kept.w === w && kept.h === h ? kept.coarse : new Map(), done: [], on: sheet(w, h) }
      kept.on.g.drawImage(img, 0, 0, w, h)
    }
    // Every stroke but the last, which may still be growing.
    // Those of a kind that follow each other are painted in one go: a page of text can have a hundred.
    for (let rest = before.slice(kept.done.length); rest.length;) {
      const n = rest.findIndex((s) => kind(s) !== kind(rest[0])), some = rest.splice(0, n < 0 ? rest.length : n)
      brush(kept.on.g, img, w, h, some, kept.coarse)
      kept.done.push(...some)
    }
    const all = sheet(w, h)
    all.g.drawImage(kept.on.el, 0, 0)
    brush(all.g, img, w, h, [hide.at(-1)!], kept.coarse)
    on = all.el
  } else kept = null
  if (!isLit(p.look)) return on
  const lit = sheet(w, h, true), t = tones(p.look)
  lit.g.drawImage(on, 0, 0, w, h)
  const all = lit.g.getImageData(0, 0, lit.el.width, lit.el.height), d = all.data
  for (let i = 0; i < d.length; i += 4) { d[i] = t[d[i]]; d[i + 1] = t[d[i + 1]]; d[i + 2] = t[d[i + 2]] }
  lit.g.putImageData(all, 0, 0)
  return lit.el
}

/** Draws a photo as it will be saved, w by h real pixels. The mark goes on the part that's kept. `before` is how it was, only turned the same way. */
export function draw(el: HTMLCanvasElement, p: Photo, w: number, h: number, back: Back, mark: Mark | null, before = false) {
  el.width = w; el.height = h
  const g = el.getContext('2d')!, { turn, flip, crop } = p.look, img = p.pic!.img
  const [a, b] = turn % 2 ? [h, w] : [w, h]
  const put = (what: CanvasImageSource) => {
    g.save()
    g.translate(w / 2, h / 2)
    g.rotate((turn * Math.PI) / 2)
    if (flip) g.scale(-1, 1)
    g.drawImage(what, -a / 2, -b / 2, a, b)
    g.restore()
  }
  g.imageSmoothingQuality = 'high'
  if (before) return put(img)
  // No larger than what there is to draw from.
  const k = Math.min(1, img.width / a), gw = Math.max(1, Math.round(a * k)), gh = Math.max(1, Math.round(b * k)), on = ground(p, gw, gh)
  if (back.kind !== 'keep' && p.alone) {
    if (back.kind === 'colour') { g.fillStyle = back.colour; g.fillRect(0, 0, w, h) }
    if (back.kind === 'blur') { g.filter = `blur(${Math.max(w, h) / 60}px)`; put(on); g.filter = 'none' }
    if (on === img) put(p.alone)
    else {
      const top = sheet(gw, gh)
      top.g.drawImage(on, 0, 0, gw, gh)
      top.g.globalCompositeOperation = 'destination-in'
      top.g.drawImage(p.alone, 0, 0, gw, gh)
      put(top.el)
    }
  } else put(on)
  if (mark?.text.trim()) stamp(g, mark, crop ? [crop.x * w, crop.y * h, crop.w * w, crop.h * h] : [0, 0, w, h])
}

/** The same sums as stamp() in photos.rs, so what you see is what's saved. */
function stamp(g: CanvasRenderingContext2D, m: Mark, [x, y, w, h]: number[]) {
  const text = m.text.trim(), size = (Math.min(w, h) * m.size) / 100, edge = size * 0.7
  g.save()
  g.beginPath(); g.rect(x, y, w, h); g.clip()
  g.translate(x, y)
  g.globalAlpha = m.strength / 100
  g.font = `600 ${size}px "Segoe UI"`
  g.lineJoin = 'round'
  g.lineWidth = size * 0.07
  g.strokeStyle = '#00000073'
  g.fillStyle = '#fff'
  const line = (a: number, b: number) => { g.strokeText(text, a, b); g.fillText(text, a, b) }
  if (m.place === 'tile') {
    const stepX = [...text].length * size * 0.6 + size * 2.5, stepY = size * 3.4, reach = w + h
    g.translate(w / 2, h / 2)
    g.rotate((-28 * Math.PI) / 180)
    for (let b = -reach, n = 0; b < reach; b += stepY, n++) for (let a = -reach + (n % 2 ? stepX / 2 : 0); a < reach; a += stepX) line(a, b)
  } else {
    const left = m.place.includes('l'), right = m.place.includes('r'), tall = size * 1.5
    g.textAlign = left ? 'left' : right ? 'right' : 'center'
    const top = m.place.startsWith('t') ? edge * 0.6 : m.place.startsWith('b') ? h - tall - edge * 0.4 : (h - tall) / 2
    line(left ? edge : right ? w - edge : w / 2, top + size * 1.08)
  }
  g.restore()
}
