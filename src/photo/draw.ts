import type { Mark } from '../lib/api'
import type { Photo } from './bench.svelte'

export type Back = { kind: 'keep' | 'clear' | 'colour' | 'blur'; colour: string }

/** Draws a photo as it will be saved, w by h real pixels. The mark goes on the part that's kept. */
export function draw(el: HTMLCanvasElement, p: Photo, w: number, h: number, back: Back, mark: Mark | null) {
  el.width = w; el.height = h
  const g = el.getContext('2d')!
  const put = (img: ImageBitmap) => {
    g.save()
    g.translate(w / 2, h / 2)
    g.rotate((p.turn * Math.PI) / 2)
    if (p.flip) g.scale(-1, 1)
    const [a, b] = p.turn % 2 ? [h, w] : [w, h]
    g.drawImage(img, -a / 2, -b / 2, a, b)
    g.restore()
  }
  g.imageSmoothingQuality = 'high'
  const cut = back.kind !== 'keep' && p.alone
  if (cut) {
    if (back.kind === 'colour') { g.fillStyle = back.colour; g.fillRect(0, 0, w, h) }
    if (back.kind === 'blur') { g.filter = `blur(${Math.max(w, h) / 60}px)`; put(p.pic!.img); g.filter = 'none' }
    put(p.alone!)
  } else put(p.pic!.img)
  if (mark?.text.trim()) stamp(g, mark, p.crop ? [p.crop.x * w, p.crop.y * h, p.crop.w * w, p.crop.h * h] : [0, 0, w, h])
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
