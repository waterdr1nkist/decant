// The Clips page's list: every video in the recordings folder, and which game each is from.
import { api, fileName, folderOf, type ClipFile, type MediaInfo } from './api'
import { show } from './app.svelte'
import { settings } from './settings.svelte'
import { moved } from '../edit/source.svelte'

export type Clip = ClipFile & { name: string; /** Empty when it isn't known. */ game: string; at: number }
/** What can't be told from the file itself. Games are kept by the moment a clip was taken, so its copies have the same one. */
type Notes = { stars: string[]; games: Record<string, string> }
const KEY = 'decant.clips'
function read(): Notes {
  try { const n = JSON.parse(localStorage.getItem(KEY) ?? '{}'); return { stars: Array.isArray(n.stars) ? n.stars : [], games: n.games && typeof n.games === 'object' ? n.games : {} } } catch { return { stars: [], games: {} } }
}
/** "Counter-Strike 2 recording" is a recording of Counter-Strike 2. Without a game it's only "Clip" or "Recording". */
export const gameIn = (title: string) => (title === 'Clip' || title === 'Recording' ? '' : title.replace(/ recording$/, ''))
const id = (f: ClipFile) => f.taken ?? f.path

class Library {
  files = $state.raw<ClipFile[]>([])
  ready = $state(false)
  /** The clip that's open, by its path. */
  open = $state<string | null>(null)
  #notes = $state.raw(read())
  all = $derived(this.files.map((f): Clip => {
    const game = this.#notes.games[id(f)] ?? (f.taken ? gameIn(f.title) : '')
    return { ...f, game, name: gameIn(f.title) || game || f.title, at: f.taken ? +new Date(f.taken) : f.changed }
  }))
  /** Every game there are clips of, the one with the most first. */
  games = $derived.by(() => {
    const n = new Map<string, number>()
    for (const c of this.all) n.set(c.game, (n.get(c.game) ?? 0) + 1)
    return [...n].sort((a, b) => Number(!a[0]) - Number(!b[0]) || b[1] - a[1] || a[0].localeCompare(b[0]))
  })
  #turn = 0
  async refresh() {
    const turn = ++this.#turn
    try { const files = await api.clips.all(settings.recordDir); if (turn === this.#turn) this.files = files } finally { this.ready = true }
  }
  #keep(n: Partial<Notes>) { this.#notes = { ...this.#notes, ...n }; localStorage.setItem(KEY, JSON.stringify(this.#notes)) }
  starred(c: ClipFile) { return this.#notes.stars.includes(c.path) }
  star(c: ClipFile) { const s = this.#notes.stars; this.#keep({ stars: s.includes(c.path) ? s.filter((p) => p !== c.path) : [...s, c.path] }) }
  setGame(c: ClipFile, game: string) { this.#keep({ games: { ...this.#notes.games, [id(c)]: game.trim() } }) }
  /** Gives the file a new name. Its date stays in it, and its game is still known. */
  async rename(c: Clip, to: string) {
    let name = to.replace(/[\\/:*?"<>|\u0000-\u001f]/g, '').replace(/\s+/g, ' ').trim().replace(/[. ]+$/, '')
    // Windows keeps these for itself.
    if (/^(con|prn|aux|nul|com\d|lpt\d)(\..*)?$/i.test(name)) name = `_${name}`
    if (!name || name === c.name) return
    const old = fileName(c.path), date = c.taken ? ` ${c.taken.replace('T', ' ').replaceAll(':', '-')}` : ''
    const path = `${folderOf(c.path)}\\${name}${date}${c.rest ? ` ${c.rest}` : ''}${old.slice(old.lastIndexOf('.'))}`
    await api.renameFiles([[c.path, path]])
    void moved(c.path, path, name)
    const { [id(c)]: _, ...games } = this.#notes.games
    this.#keep({ games: { ...games, [c.taken ?? path]: c.game }, stars: this.#notes.stars.map((p) => (p === c.path ? path : p)) })
    this.files = this.files.map((f) => (f.path === c.path ? { ...f, path, title: name } : f))
    if (this.open === c.path) this.open = path
  }
  async remove(gone: Clip[]) {
    const paths = gone.map((c) => c.path)
    // Windows can take a few seconds over it. They come back if it couldn't.
    this.files = this.files.filter((f) => !paths.includes(f.path))
    try { await api.clips.recycle(paths) } finally { await this.refresh() }
    this.#keep({ stars: this.#notes.stars.filter((p) => !paths.includes(p)) })
  }
  /** Opens the page at one clip. */
  async view(path: string) { show('clips'); this.open = path; await this.refresh() }
}
export const library = new Library()

// ---- pictures and lengths, found out for what's on screen, three at a time
export type Look = { url: string; info: MediaInfo }
const looks = new Map<string, Promise<Look>>()
const line: (() => Promise<unknown>)[] = []
let busy = 0
function pump() { while (busy < 3 && line.length) { busy++; line.pop()!().finally(() => { busy--; pump() }) } }
export function look(c: ClipFile) {
  const key = `${c.path} ${c.changed}`
  let l = looks.get(key)
  if (!l) {
    l = new Promise<Look>((ok, no) => line.push(async () => {
      try {
        const info = await api.probeMedia(c.path)
        ok({ info, url: URL.createObjectURL(new Blob([await api.clips.picture(c.path, info.duration / 2)], { type: 'image/jpeg' })) })
      } catch (e) { no(e) }
    }))
    looks.set(key, l)
    l.catch(() => looks.delete(key)) // it may still have been on its way to the disk
    if (looks.size > 2000) { const [old, was] = looks.entries().next().value!; looks.delete(old); was.then((w) => URL.revokeObjectURL(w.url), () => {}) }
    pump()
  }
  return l
}
