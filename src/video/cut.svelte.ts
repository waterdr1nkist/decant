import { api, type Area, type MediaInfo } from '../lib/api'
import { say } from '../lib/app.svelte'

export const SHAPES = { whole: 'Whole picture', free: 'Any shape', '16:9': 'Wide 16:9', '9:16': 'Tall 9:16', '1:1': 'Square', '4:5': 'Portrait 4:5' } as const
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
  /** Width over height that the crop must keep, if any. */
  get ratio() {
    const [a, b] = this.shape.split(':').map(Number)
    return b ? a / b : null
  }
  setShape(s: Shape) {
    this.shape = s
    if (s === 'whole') { this.crop = null; return }
    if (!this.ratio) { this.crop ??= { x: 0.1, y: 0.1, w: 0.8, h: 0.8 }; return }
    // The biggest box of that shape, in the middle.
    const k = (this.ratio * this.info.height) / this.info.width
    const w = Math.min(1, k), h = Math.min(1, 1 / k)
    this.crop = { x: (1 - w) / 2, y: (1 - h) / 2, w, h }
  }
  setStart(t: number) { this.start = Math.min(Math.max(0, t), this.end - 0.1) }
  setEnd(t: number) { this.end = Math.max(Math.min(this.info.duration, t), this.start + 0.1) }
}

class Cut {
  clips = $state<Clip[]>([])
  at = $state(0)
  get clip() { return this.clips[Math.min(this.at, this.clips.length - 1)] as Clip | undefined }
  async add(files: { path: string; name: string }[]) {
    for (const f of files) {
      try {
        const info = await api.probeMedia(f.path)
        if (!info.video || !info.duration) throw `${f.name} isn't a video.`
        this.clips.push(new Clip(f.path, f.name, info))
      } catch (e) { say(String(e), true) }
    }
  }
  remove(c: Clip) {
    if (c.strip) URL.revokeObjectURL(c.strip)
    this.clips = this.clips.filter((x) => x !== c)
    this.at = Math.max(0, Math.min(this.at, this.clips.length - 1))
  }
  move(i: number, by: number) {
    const c = [...this.clips]
    ;[c[i], c[i + by]] = [c[i + by], c[i]]
    this.clips = c
    if (this.at === i) this.at = i + by
    else if (this.at === i + by) this.at = i
  }
}
export const cut = new Cut()
