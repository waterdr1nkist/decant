import type { Work } from './api'
import { settings, type Tool } from './settings.svelte'

/** One thing Decant has made. `work` lets it be done again, and `back` puts old names back. */
export type Past = { id: number; at: number; tool: Tool; name: string; outputs: string[]; note?: string; work?: Work; dir?: string | null; back?: [string, string][] }
const KEY = 'decant.history', MOST = 300

function read(): Past[] {
  try { const a = JSON.parse(localStorage.getItem(KEY) ?? '[]'); return Array.isArray(a) ? a : [] } catch { return [] }
}
class History {
  all = $state.raw<Past[]>(read())
  #keep(list: Past[]) {
    this.all = list.slice(0, MOST)
    try { localStorage.setItem(KEY, JSON.stringify(this.all)) } catch { /* full: it's still there until Decant closes */ }
  }
  add(p: Omit<Past, 'id' | 'at'>) {
    if (!settings.remember) return null
    const item = { ...p, id: Date.now() * 100 + Math.floor(Math.random() * 100), at: Date.now() }
    this.#keep([item, ...this.all])
    return item
  }
  remove(p: Past) { this.#keep(this.all.filter((x) => x.id !== p.id)) }
  clear() { this.#keep([]); localStorage.removeItem('decant.pages') }
}
export const past = new History()
