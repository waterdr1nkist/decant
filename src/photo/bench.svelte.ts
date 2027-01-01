import { listen } from '@tauri-apps/api/event'
import { api, picture, type Area, type JobUpdate } from '../lib/api'
import { say } from '../lib/app.svelte'
import { Reel } from '../lib/reel.svelte'
import { boxFor, type Shape } from '../edit/edit.svelte'

let next = 1
export class Photo {
  id = next++
  /** Mirrored first, then turned, the way the engine does it. */
  flip = $state(false)
  turn = $state(0)
  shape = $state<Shape>('whole')
  crop = $state<Area | null>(null)
  pic = $state.raw<{ w: number; h: number; img: ImageBitmap } | null>(null)
  /** The same picture with nothing behind the subject. */
  alone = $state.raw<ImageBitmap | null>(null)
  /** What's being waited for, and what went wrong. */
  wait = $state('')
  trouble = $state('')
  constructor(public path: string, public name: string) {}
  /** As it stands now, after turning. */
  get size() { const p = this.pic ?? { w: 3, h: 2 }; return this.turn % 2 ? { w: p.h, h: p.w } : { w: p.w, h: p.h } }
  get touched() { return this.flip || this.turn !== 0 || this.crop !== null }
  async load() {
    if (this.pic || this.wait) return
    this.wait = 'Opening photo'
    try { const p = picture(await api.photoPreview(`photo-look-${this.id}`, this.path, false)); this.pic = { w: p.w, h: p.h, img: await createImageBitmap(p.blob) } }
    catch (e) { this.trouble = String(e) } finally { this.wait = '' }
  }
  async cutOut() {
    if (this.alone || this.wait) return
    this.wait = 'Finding the subject'
    this.trouble = ''
    try { this.alone = await createImageBitmap(picture(await api.photoPreview(`photo-look-${this.id}`, this.path, true)).blob) }
    catch (e) { this.trouble = String(e) } finally { this.wait = '' }
  }
  setShape(s: Shape) { this.shape = s; this.crop = boxFor(s, this.size.w, this.size.h, this.crop) }
  /** A quarter turn clockwise. The crop goes round with the picture. */
  rotate() {
    const c = this.crop
    this.turn = (this.turn + 1) % 4
    if (c) this.crop = { x: 1 - c.y - c.h, y: c.x, w: c.h, h: c.w }
    if (this.shape === '16:9') this.shape = '9:16'
    else if (this.shape === '9:16') this.shape = '16:9'
    else if (this.shape === '4:5') this.shape = 'free'
  }
  /** Left and right swap on screen, whichever way up it is. */
  mirror() {
    this.flip = !this.flip
    this.turn = (4 - this.turn) % 4
    if (this.crop) this.crop = { ...this.crop, x: 1 - this.crop.x - this.crop.w }
  }
  drop() { this.pic?.img.close(); this.alone?.close(); this.pic = this.alone = null }
}
class Bench extends Reel<Photo> {
  add(files: { path: string; name: string }[]) {
    const fresh = files.filter((f) => !this.all.some((p) => p.path === f.path))
    if (!fresh.length) return say('Those photos are already open.')
    const first = this.all.length
    this.all.push(...fresh.map((f) => new Photo(f.path, f.name)))
    this.at = first
  }
  remove(p: Photo) { p.drop(); super.remove(p) }
}
export const bench = new Bench()
listen<JobUpdate>('job', ({ payload: u }) => {
  if (u.state !== 'running' || !u.id.startsWith('photo-look-')) return
  const p = bench.all.find((p) => u.id === `photo-look-${p.id}`)
  if (p?.wait) p.wait = u.progress === null ? u.text : `${u.text} · ${Math.round(u.progress * 100)}%`
})
