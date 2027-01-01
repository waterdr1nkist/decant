import { api, type Area, type Doc, type Edit, type Hit, type Item, type Style } from '../lib/api'
import { say } from '../lib/app.svelte'
import { Shelf } from '../lib/shelf'
import { invalidateThumb } from '../lib/Thumb.svelte'
import { named } from './pages'

export type Mode = 'select' | 'text' | 'highlight' | 'ink' | 'rect' | 'ellipse' | 'line' | 'redact'
export type Movable = Extract<Item, { ids: number[] }>

/** A stroke that isn't in the PDF yet, or whose page hasn't been drawn again since. */
export type Wet = { key: number; lines: [number, number][][]; color: string; width: number; sent: boolean; done: boolean }
/** How long the pen rests before what it drew goes into the PDF, in milliseconds. */
const REST = 900

export class Editor {
  doc = $state.raw<(Doc & { pages: { id: number }[] }) | null>(null)
  mode = $state<Mode>('select')
  style = $state<Style>({ font: 'Arial', size: 14, color: '#1a1a1a', bold: false, italic: false })
  ink = $state('#d02c2c')
  marker = $state('#ffe45c')
  width = $state(2)
  fill = $state(false)
  zoom = $state(1)
  current = $state(0)
  picked = $state<number[]>([])
  selection = $state.raw<{ page: number; item: Movable } | null>(null)
  redactions = $state<{ page: number; area: Area }[]>([])
  /** What the search found, and which of them is being looked at. */
  hits = $state.raw<Hit[]>([])
  hit = $state(0)
  busy = $state(false)
  /** True while a text box is open on a page. */
  typing = $state(false)
  /** Set when a click on a page only served to close the text box. */
  closedText = false
  /** What's been drawn and isn't on the page's picture yet. */
  wet = $state.raw<Wet[]>([])
  #rest: ReturnType<typeof setTimeout> | undefined
  /** Rendered pages, kept by content so undo and scrolling back are instant. */
  #pictures = new Shelf<string>(160, URL.revokeObjectURL)
  #items = new Map<number, Promise<Item[]>>()
  #line: Promise<unknown> = Promise.resolve()

  show(doc: Doc | null) {
    this.doc = doc && { ...doc, pages: named(this.doc?.pages ?? [], doc.pages) }
    this.selection = null
    this.wet = doc ? this.wet.filter((w) => !w.done || doc.pages.some((p) => p.key === w.key)) : []
    if (!doc) { clearTimeout(this.#rest); this.#pictures.forget(); this.#items.clear(); this.redactions = []; this.hits = []; this.picked = []; this.current = 0; return }
    this.current = Math.min(this.current, doc.pages.length - 1)
    this.picked = this.picked.filter((p) => p < doc.pages.length)
  }
  /** A page's picture. Say `done` once it's off the screen. */
  picture(key: number, page: number, width: number) {
    return this.#pictures.take(`${key}@${width}`, () => api.pdf.render(page, width).then((b) => URL.createObjectURL(new Blob([b], { type: 'image/png' }))))
  }
  items(page: number) {
    const key = this.doc!.pages[page].key
    let i = this.#items.get(key)
    if (!i) {
      i = api.pdf.items(page)
      this.#items.set(key, i)
      i.catch(() => this.#items.delete(key)) // so it's tried again next time
      if (this.#items.size > 200) this.#items.delete(this.#items.keys().next().value!)
    }
    return i
  }
  /** Edits run one after another, so each one sees the result of the last. */
  #do(work: () => Promise<Doc>, /** Takes care of what went wrong, if it can. */ care?: (trouble: string) => boolean): Promise<boolean> {
    this.settle()
    this.busy = true
    const run = this.#line.then(async () => {
      this.busy = true
      try { this.show(await work()); return true } catch (e) { if (e !== 'cancelled' && !care?.(String(e))) say(String(e), true); return false } finally { this.busy = false }
    })
    this.#line = run
    return run
  }
  idle() { this.settle(); return this.#line }

  /** True while something drawn hasn't gone into the PDF. */
  get drawn() { return this.wet.some((w) => !w.sent) }
  /** The pen is down, so the PDF can wait. */
  hold() { clearTimeout(this.#rest) }
  /** The pen is up. Strokes that follow one another go in together, because each time takes as long as the whole PDF is big. */
  rest() { this.hold(); if (this.drawn) this.#rest = setTimeout(() => this.settle(), REST) }
  draw(page: number, line: [number, number][]) {
    const { key } = this.doc!.pages[page], last = this.wet.at(-1)
    if (last && !last.sent && last.key === key && last.color === this.ink && last.width === this.width) { last.lines = [...last.lines, line]; this.wet = [...this.wet] }
    else { this.settle(); this.wet = [...this.wet, { key, lines: [line], color: this.ink, width: this.width, sent: false, done: false }] }
    this.rest()
  }
  /** Puts what's been drawn into the PDF, as one step. */
  settle() {
    this.hold()
    const w = this.wet.find((w) => !w.sent)
    if (!w) return
    w.sent = true
    this.wet = [...this.wet]
    this.#do(async () => {
      const page = this.doc!.pages.findIndex((p) => p.key === w.key)
      const doc = await api.pdf.edit({ op: 'ink', page, strokes: w.lines, color: w.color, width: w.width })
      // The page has a new key now, and anything drawn on it meanwhile goes along.
      const was = w.key
      w.done = true
      for (const x of this.wet) if (x.key === was) x.key = doc.pages[page].key
      return doc
    }).then((ok) => { if (!ok) this.wet = this.wet.filter((x) => x !== w) })
  }
  /** The page's new picture is up, with its strokes on it. */
  dried(key: number) { if (this.wet.some((w) => w.done && w.key === key)) this.wet = this.wet.filter((w) => !w.done || w.key !== key) }

  edit(e: Edit) { return this.#do(() => api.pdf.edit(e)) }
  undo() {
    // What's still wet only has to be taken off again, the last stroke first.
    const w = this.wet.find((w) => !w.sent)
    if (w) { w.lines = w.lines.slice(0, -1); this.wet = this.wet.filter((x) => x !== w || w.lines.length); this.rest(); return null }
    return this.doc?.canUndo ? this.#do(api.pdf.undo) : null
  }
  redo() { return !this.drawn && this.doc?.canRedo ? this.#do(api.pdf.redo) : null }
  lock(password: string | null) { return this.#do(() => api.pdf.lock(password)) }
  readScans(id: string, care: (trouble: string) => boolean) { return this.#do(() => api.pdf.readScans(id), care) }
  save(path: string) { return this.#do(() => api.pdf.save(path).then((d) => { invalidateThumb(path); return d })) }

  setMode(m: Mode) { this.settle(); this.mode = m; this.selection = null }
  remove() {
    const s = this.selection
    if (s) this.edit({ op: 'remove', page: s.page, ids: s.item.ids })
  }
  /** Changes the look of the selected text, or of the next text added. */
  restyle(change: Partial<Style>) {
    Object.assign(this.style, change)
    const s = this.selection
    // The open text box shows the change and applies it when it closes.
    if (this.typing || s?.item.type !== 'text') return
    const { page, item } = s
    this.edit({ op: 'setText', page, ids: item.ids, text: item.text, style: { ...item.style, ...change } }).then(async (ok) => {
      if (!ok || !this.doc) return
      // Its position in the page's list changed, so find it again by where it is.
      const near = (await this.items(page)).filter((i) => i.type === 'text').sort((a, b) => far(a.area, item.area) - far(b.area, item.area))[0]
      if (near) this.selection = { page, item: near }
    })
  }
}
const far = (a: Area, b: Area) => Math.hypot(a.x - b.x, a.y + a.h - b.y - b.h)
