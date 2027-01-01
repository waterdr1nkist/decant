import { api, type Area, type Doc, type Edit, type Hit, type Item, type Style } from '../lib/api'
import { say } from '../lib/app.svelte'

export type Mode = 'select' | 'text' | 'highlight' | 'ink' | 'rect' | 'ellipse' | 'line' | 'redact'
export type Movable = Extract<Item, { ids: number[] }>

/** Rendered pages, kept by content so undo and scrolling back are instant. */
class Pictures {
  #have = new Map<string, Promise<string>>()
  get(key: number, page: number, width: number) {
    const id = `${key}@${width}`
    let p = this.#have.get(id)
    if (p) this.#have.delete(id) // put it back at the end, as the most recently used
    else {
      p = api.pdf.render(page, width).then((b) => URL.createObjectURL(new Blob([b], { type: 'image/png' })))
      p.catch(() => this.#have.delete(id))
    }
    this.#have.set(id, p)
    if (this.#have.size > 160) {
      const [old, url] = this.#have.entries().next().value!
      this.#have.delete(old)
      url.then(URL.revokeObjectURL, () => {})
    }
    return p
  }
  clear() {
    for (const url of this.#have.values()) url.then(URL.revokeObjectURL, () => {})
    this.#have.clear()
  }
}

export class Editor {
  doc = $state.raw<Doc | null>(null)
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
  pictures = new Pictures()
  #items = new Map<number, Promise<Item[]>>()
  #line: Promise<unknown> = Promise.resolve()

  show(doc: Doc | null) {
    this.doc = doc
    this.selection = null
    if (!doc) { this.pictures.clear(); this.#items.clear(); this.redactions = []; this.hits = []; this.picked = []; this.current = 0; return }
    this.current = Math.min(this.current, doc.pages.length - 1)
    this.picked = this.picked.filter((p) => p < doc.pages.length)
  }
  items(page: number) {
    const key = this.doc!.pages[page].key
    let i = this.#items.get(key)
    if (!i) {
      i = api.pdf.items(page)
      this.#items.set(key, i)
      if (this.#items.size > 200) this.#items.delete(this.#items.keys().next().value!)
    }
    return i
  }
  /** Edits run one after another, so each one sees the result of the last. */
  #do(work: () => Promise<Doc>): Promise<boolean> {
    this.busy = true
    const run = this.#line.then(async () => {
      this.busy = true
      try { this.show(await work()); return true } catch (e) { say(String(e), true); return false } finally { this.busy = false }
    })
    this.#line = run
    return run
  }
  idle() { return this.#line }
  edit(e: Edit) { return this.#do(() => api.pdf.edit(e)) }
  undo() { return this.doc?.canUndo ? this.#do(api.pdf.undo) : null }
  redo() { return this.doc?.canRedo ? this.#do(api.pdf.redo) : null }
  lock(password: string | null) { return this.#do(() => api.pdf.lock(password)) }
  readScans() { return this.#do(api.pdf.readScans) }
  save(path: string) { return this.#do(() => api.pdf.save(path)) }

  setMode(m: Mode) { this.mode = m; this.selection = null }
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
