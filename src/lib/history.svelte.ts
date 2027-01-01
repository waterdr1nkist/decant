import { api } from './api'
import { joined, list, MOST, type Past } from './past'
import { settings } from './settings.svelte'
export type { Past } from './past'

/** Where it was kept before it had a file of its own. */
const KEY = 'decant.history'

class History {
  all = $state.raw<Past[]>(list(localStorage.getItem(KEY)))
  #open = false
  #writing: Promise<unknown> | null = null
  #again = false
  constructor() { void this.#read() }
  /** Brings in the file. Anything from before there was one, or added while it was being read, goes in with it. */
  async #read() {
    let saved: string | null
    // If it's there but can't be read, it's left alone: this list would take its place.
    try { saved = await api.history.read() } catch { return }
    const before = list(saved)
    this.all = joined(this.all, before)
    this.#open = true
    const moving = localStorage.getItem(KEY) !== null
    if (!moving && this.all.length === before.length) return
    // Only let go of the old copy once the new one is safely on the drive.
    if ((await this.#write()) && moving) localStorage.removeItem(KEY)
  }
  /** One at a time, and the last one has everything. */
  async #write(): Promise<boolean> {
    if (!this.#open) return false
    if (this.#writing) { this.#again = true; await this.#writing; return true }
    let ok = true
    this.#writing = (async () => {
      do { this.#again = false; try { await api.history.write(JSON.stringify(this.all)); ok = true } catch { ok = false /* it's still there until Decant closes */ } } while (this.#again)
    })()
    await this.#writing
    this.#writing = null
    return ok
  }
  /** Done once everything is on the drive. */
  async saved() { await this.#writing }
  #keep(all: Past[]) { this.all = all.slice(0, MOST); void this.#write() }
  add(p: Omit<Past, 'id' | 'at'>) {
    if (!settings.remember) return null
    const item = { ...p, id: Date.now() * 100 + Math.floor(Math.random() * 100), at: Date.now() }
    this.#keep([item, ...this.all])
    return item
  }
  remove(...gone: Past[]) { const ids = new Set(gone.map((p) => p.id)); this.#keep(this.all.filter((x) => !ids.has(x.id))) }
  /** Puts back what was removed, where it was. */
  restore(items: Past[]) { this.#keep(joined(this.all, items)) }
  clear() { this.#keep([]); settings.projects = []; localStorage.removeItem('decant.pages') }
}
export const past = new History()
