import { listen } from '@tauri-apps/api/event'
import { lacks } from '../lib/addon'
import { api, patchOf, picture, type Area, type Cut, type JobUpdate, type Stroke } from '../lib/api'
import { say } from '../lib/app.svelte'
import { getOcr } from '../lib/ocr.svelte'
import { Reel } from '../lib/reel.svelte'
import { boxFor, onItsSide, type Shape } from '../lib/crop'
import { erasures, hideAll, plain, type Hidden, type Kind } from './spots'
import { isLit, type Light } from './tone'

/** Everything that's done to one photo. It's never changed, only replaced, so the steps to undo are the looks it had. */
export type Look = Light & {
  /** Mirrored first, then turned, the way the engine does it. */
  flip: boolean; turn: number; shape: Shape; crop: Area | null; hide: readonly Hidden[]
}
const FRESH: Look = { flip: false, turn: 0, shape: 'whole', crop: null, hide: [], exposure: 0, brightness: 0, contrast: 0 }

/** What goes where something was erased, as fractions of the photo. */
export type Patch = Area & { img: ImageBitmap | null }

let next = 1
export class Photo {
  id = next++
  #look = $state.raw(FRESH)
  #past = $state.raw<Look[]>([])
  #future = $state.raw<Look[]>([])
  #held = false
  pic = $state.raw<{ w: number; h: number; img: ImageBitmap } | null>(null)
  /** The same picture with nothing behind the subject. */
  alone = $state.raw<ImageBitmap | null>(null)
  /** How closely that was cut out. */
  how = $state<Cut>('standard')
  /** What's being waited for, and what went wrong. */
  wait = $state('')
  trouble = $state('')
  /** What's being waited for can be stopped. */
  stops = $state(false)
  /** Where the faces are, and the lines of text, once somebody has asked. */
  found = $state.raw<Partial<Record<Kind, Area[]>>>({})
  /** What each stroke of the eraser left. A stroke is always worked out on the ones before it, and those never change, so this stays true through undo and redo. */
  patches = $state.raw<ReadonlyMap<Stroke, Patch>>(new Map())
  /** Closed for good. Whatever is still on its way is thrown away. */
  #gone = false
  /** It couldn't be opened, so it isn't tried again and again. */
  #broken = false
  /** When the file last changed, and its size. A cut-out of what it used to be is no use. */
  #stamp = ''
  constructor(public path: string, public name: string) {}
  get look() { return this.#look }
  get crop() { return this.#look.crop }
  set crop(crop: Area | null) { this.#look = { ...this.#look, crop } }
  /** As it stands now, after turning. */
  get size() { const p = this.pic ?? { w: 3, h: 2 }; return this.#look.turn % 2 ? { w: p.h, h: p.w } : { w: p.w, h: p.h } }
  get touched() { const l = this.#look; return l.flip || l.turn !== 0 || l.crop !== null || l.hide.length > 0 || isLit(l) }

  // ---- changing it, and taking that back
  /** One change. Between `hold` and `release` it's part of a larger one. */
  put(to: Partial<Look>) {
    if (!this.#held) { this.#past = [...this.#past.slice(-99), this.#look]; this.#future = [] }
    this.#look = { ...this.#look, ...to }
  }
  /** Everything until `release` is one change, however many steps it takes. Used while dragging. */
  hold() { if (!this.#held) { this.#past = [...this.#past.slice(-99), this.#look]; this.#future = []; this.#held = true } }
  release() {
    if (!this.#held) return
    this.#held = false
    if (JSON.stringify(this.#past.at(-1)) === JSON.stringify(this.#look)) this.#past = this.#past.slice(0, -1)
  }
  get canUndo() { return this.#past.length > 0 }
  get canRedo() { return this.#future.length > 0 }
  undo() { const to = this.#past.at(-1); if (to) { this.#past = this.#past.slice(0, -1); this.#future = [...this.#future, this.#look]; this.#look = to } }
  redo() { const to = this.#future.at(-1); if (to) { this.#future = this.#future.slice(0, -1); this.#past = [...this.#past, this.#look]; this.#look = to } }
  reset() { if (this.touched) this.put(FRESH) }
  setShape(s: Shape) { this.put({ shape: s, crop: boxFor(s, this.size.w, this.size.h, this.crop) }) }
  /** A quarter turn clockwise. The crop goes round with the picture, and so does its shape: 4:5 is 5:4 then. */
  rotate() {
    const { turn, crop: c, shape } = this.#look
    this.put({ turn: (turn + 1) % 4, crop: c && { x: 1 - c.y - c.h, y: c.x, w: c.h, h: c.w }, shape: onItsSide(shape) })
  }
  /** Left and right swap on screen, whichever way up it is. */
  mirror() {
    const { flip, turn, crop: c } = this.#look
    this.put({ flip: !flip, turn: (4 - turn) % 4, crop: c && { ...c, x: 1 - c.x - c.w } })
  }

  // ---- its pictures
  get #job() { return `photo-look-${this.id}` }
  async load() {
    if (this.pic || this.wait || (this.#broken && this.trouble)) return
    this.wait = 'Opening photo'
    this.#broken = false
    try {
      const stamp = (await api.fileStamp(this.path).catch(() => null))?.join() ?? ''
      if (stamp !== this.#stamp) { this.forget(); this.found = {}; this.#unpatch() }
      this.#stamp = stamp
      const p = picture(await api.photoPreview(this.#job, this.path, null)), img = await createImageBitmap(p.blob)
      if (this.#gone) img.close(); else this.pic = { w: p.w, h: p.h, img }
    } catch (e) { if (!this.#gone) { this.#broken = true; this.trouble = String(e) } } finally { this.wait = '' }
  }
  /** The one there was stays until there's a better one. */
  async cutOut(how: Cut) {
    if (this.wait || (this.alone && this.how === how)) return
    this.wait = 'Finding the subject'
    this.trouble = ''
    this.stops = true
    try {
      const img = await createImageBitmap(picture(await api.photoPreview(this.#job, this.path, how)).blob)
      if (this.#gone) img.close(); else { this.alone?.close(); this.alone = img; this.how = how; keep(this) }
    } catch (e) { if (!this.#gone) this.trouble = String(e) === 'cancelled' ? 'Cancelled' : String(e) } finally { this.wait = ''; this.stops = false }
  }
  /** A stroke of the eraser that hasn't been worked out yet. */
  get unfinished() { return erasures(this.#look.hide).find((s) => !this.patches.has(s)) }
  /** Works out what's behind it. If that can't be done, the stroke goes again. */
  async erase() {
    const s = this.unfinished
    if (!s || this.wait || !this.pic || this.#held) return
    this.wait = 'Erasing'
    this.stops = true
    try {
      const { blob, ...at } = patchOf(await api.eraseLook(this.#job, this.path, plain(erasures(this.#look.hide, s)))), img = blob && (await createImageBitmap(blob))
      if (this.#gone) img?.close(); else this.patches = new Map([...this.patches, [s, { ...at, img }]])
    } catch (e) {
      if (this.#gone) return
      // Out of every step, so that neither undo nor redo brings it back.
      const less = (l: Look): Look => (l.hide.includes(s) ? { ...l, hide: l.hide.filter((x) => x !== s) } : l)
      this.#look = less(this.#look)
      this.#past = this.#past.map(less).filter((l, i, all) => JSON.stringify(l) !== JSON.stringify(all[i + 1] ?? this.#look))
      this.#future = this.#future.map(less)
      if (String(e) !== 'cancelled') say(String(e), true)
    } finally { this.wait = ''; this.stops = false }
  }
  /** Finds faces or text and hides them all. Every one of them can be shown again. `lost` is called when that couldn't be done, and `again` once what was missing has been downloaded. */
  async find(kind: Kind, pixels: boolean, lost: () => void, again: () => void) {
    if (this.found[kind] || this.wait || !this.pic) return
    this.wait = kind === 'faces' ? 'Looking for faces' : 'Looking for text'
    this.stops = true
    try {
      const all = await api.photoFind(this.#job, this.path, kind === 'text')
      if (this.#gone) return
      this.found = { ...this.found, [kind]: all }
      if (all.length && this.pic) this.put({ hide: hideAll(this.#look.hide, kind, all, this.pic.w, this.pic.h, pixels) })
    } catch (e) {
      const text = String(e)
      if (!this.#gone) lost()
      if (!this.#gone && text !== 'cancelled') say(text, true, lacks(text) ? { label: 'Install Offline OCR', go: async () => { if (await getOcr() && !this.#gone) again() } } : undefined)
    } finally { this.wait = ''; this.stops = false }
  }
  stop() { api.cancelJob(this.#job) }
  /** Lets go of the picture while another photo is on the bench. */
  drop() { this.pic?.img.close(); this.pic = null }
  forget() { this.alone?.close(); this.alone = null }
  #unpatch() { for (const p of this.patches.values()) p.img?.close(); this.patches = new Map() }
  end() { this.#gone = true; if (this.wait) this.stop(); this.drop(); this.forget(); this.#unpatch() }
}
/** The cut-outs found last stay, so going back to a photo doesn't find its subject again. */
let cutOuts: Photo[] = []
function keep(p: Photo) {
  cutOuts = [p, ...cutOuts.filter((x) => x !== p && x.alone)]
  for (const old of cutOuts.splice(3)) old.forget()
}
class Bench extends Reel<Photo> {
  add(files: { path: string; name: string }[]) {
    const fresh = files.filter((f) => !this.all.some((p) => p.path === f.path))
    if (!fresh.length) return say('Those photos are already open.')
    const first = this.all.length
    this.all.push(...fresh.map((f) => new Photo(f.path, f.name)))
    this.at = first
  }
  remove(p: Photo) { super.remove(p); p.end() }
}
export const bench = new Bench()
listen<JobUpdate>('job', ({ payload: u }) => {
  if (u.state !== 'running' || !u.id.startsWith('photo-look-')) return
  const p = bench.all.find((p) => u.id === `photo-look-${p.id}`)
  if (p?.wait) p.wait = u.progress === null ? u.text : `${u.text} · ${Math.round(u.progress * 100)}%`
})
