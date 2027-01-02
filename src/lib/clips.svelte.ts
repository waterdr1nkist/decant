// The Clips page's list: every video in the recordings folder, and which game each is from.
import { api, fileName, folderOf, type ClipFile, type MediaInfo } from './api'
import { show } from './app.svelte'
import { settings } from './settings.svelte'
import { Shelf, turns } from './shelf'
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
  #open = $state<string | null>(null)
  /** The clip that's open, by its path. It's enlarged to be watched, until `trim` is set. */
  get open() { return this.#open }
  set open(path) { this.#open = path; if (!path) this.trim = false }
  /** It's being edited instead. */
  trim = $state(false)
  /** Where it was while it was watched, so that editing goes on from there. */
  at = 0
  edit(at: number) { this.at = at; this.trim = true }
  #notes = $state.raw(read())
  #stars = $derived(new Set(this.#notes.stars))
  all = $derived(this.files.map((f): Clip => {
    const game = this.#notes.games[id(f)] ?? (f.taken ? gameIn(f.title) : '')
    return { ...f, game, name: gameIn(f.title) || game || f.title, at: f.taken ? +new Date(f.taken) : f.changed }
  }))
  /** One that's really there is enlarged. */
  watching = $derived(!!this.#open && !this.trim && this.all.some((c) => c.path === this.#open))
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
  starred(c: ClipFile) { return this.#stars.has(c.path) }
  star(c: ClipFile) { const s = this.#notes.stars; this.#keep({ stars: this.#stars.has(c.path) ? s.filter((p) => p !== c.path) : [...s, c.path] }) }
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
    const paths = gone.map((c) => c.path), away = new Set(paths)
    // Windows can take a few seconds over it. They come back if it couldn't.
    this.files = this.files.filter((f) => !away.has(f.path))
    try { await api.clips.recycle(paths) } finally { await this.refresh() }
    this.#keep({ stars: this.#notes.stars.filter((p) => !away.has(p)) })
  }
  /** Opens the page at one clip. */
  async view(path: string) { show('clips'); this.open = path; this.trim = false; await this.refresh() }
}
export const library = new Library()

// ---- pictures and lengths, found out for what's on screen, three at a time
export type Look = { url: string; info: MediaInfo }
const looks = new Shelf<Look>(600, (l) => URL.revokeObjectURL(l.url))
const turn = turns(3)
/** What a clip looks like. Say `done` once its card is off the screen. */
export const look = (c: ClipFile) => looks.take(`${c.path} ${c.changed}`, () => turn(() => api.clips.look(c.path)).then((l) => ({ info: l.info, url: URL.createObjectURL(l.picture) })))
