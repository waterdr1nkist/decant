import { api, type Area, type MediaInfo } from '../lib/api'
import { say } from '../lib/app.svelte'
import { Reel } from '../lib/reel.svelte'

export const SHAPES = { whole: 'None', free: 'Free', '16:9': '16:9 (landscape)', '9:16': '9:16 (vertical)', '1:1': '1:1 (square)', '4:5': '4:5 (portrait)' } as const
export type Shape = keyof typeof SHAPES
let next = 1

export class Clip {
  id = next++
  start = $state(0)
  end = $state(0)
  shape = $state<Shape>('whole')
  crop = $state<Area | null>(null)
  strip = $state('')
  /** False once the window turns out not to know this kind of video. Still pictures are shown then. */
  plays = $state(true)
  constructor(public path: string, public name: string, public info: MediaInfo) {
    this.end = info.duration
    api.videoStrip(path, info.duration).then((b) => (this.strip = URL.createObjectURL(new Blob([b], { type: 'image/jpeg' }))), () => {})
  }
  get length() { return this.end - this.start }
  setShape(s: Shape) { this.shape = s; this.crop = boxFor(s, this.info.width, this.info.height, this.crop) }
  setStart(t: number) { this.start = Math.min(Math.max(0, t), this.end - 0.1) }
  setEnd(t: number) { this.end = Math.max(Math.min(this.info.duration, t), this.start + 0.1) }
}

/** Width over height a chosen shape must keep, if any. */
export const ratioOf = (s: Shape) => { const [a, b] = s.split(':').map(Number); return b ? a / b : null }
/** The box a shape starts with, on a picture this big. */
export function boxFor(s: Shape, w: number, h: number, was: Area | null): Area | null {
  const ratio = ratioOf(s)
  if (s === 'whole') return null
  if (!ratio) return was ?? { x: 0.1, y: 0.1, w: 0.8, h: 0.8 }
  // The biggest box of that shape, in the middle.
  const k = (ratio * h) / w, bw = Math.min(1, k), bh = Math.min(1, 1 / k)
  return { x: (1 - bw) / 2, y: (1 - bh) / 2, w: bw, h: bh }
}

class Cut extends Reel<Clip> {
  async add(files: { path: string; name: string }[]) {
    for (const f of files) {
      try {
        const info = await api.probeMedia(f.path)
        if (!info.video || !info.duration) throw `${f.name} isn't a video.`
        this.all.push(new Clip(f.path, f.name, info))
      } catch (e) { say(String(e), true) }
    }
  }
  remove(c: Clip) {
    if (c.strip) URL.revokeObjectURL(c.strip)
    super.remove(c)
  }
}
export const cut = new Cut()
