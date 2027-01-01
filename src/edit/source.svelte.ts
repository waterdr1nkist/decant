import { convertFileSrc } from '@tauri-apps/api/core'
import { api, type Marker, type MediaInfo, type Word } from '../lib/api'
import type { Span } from './voice'

/** What's kept of a track: all of it, or what's left without the voice, or only the voice. Found with the AI model, or the basic way. */
export type Keep = 'all' | 'music' | 'voice' | 'music ai' | 'voice ai'
/** What's heard of a track: that, and how its voice was cleaned, if it was. See cleaned() in voice.ts. */
export type Heard = string
let next = 1

/** A file being edited, and everything found out about it. The same file is only ever looked at once. */
export class Source {
  /** False once the window turns out not to know this kind of video. Still pictures are shown then. */
  plays = $state(true)
  strip = $state('')
  /** How loud each moment of each track is, 0 to 255, where 255 is full and 0 is 48 dB below that. */
  waves = $state.raw<Record<string, Uint8Array>>({})
  /** What each track is played from. Missing while it's being taken out of the file. */
  urls = $state.raw<Record<string, string>>({})
  /** Tracks without their vocals, only those, or with a cleaner voice: files of their own. */
  split = $state.raw<Record<string, string>>({})
  /** What's said, as it was first written down. Corrections belong to an edit, not to the file. */
  words = $state.raw<Word[] | null>(null)
  /** Where somebody speaks, by track and by how that was found out. */
  speech = $state.raw<Record<string, Span[]>>({})
  /** The moments that were marked while it was recorded. */
  marks = $state.raw<Marker[]>([])
  /** Files made for this one that are played from, and what's still being worked out. */
  #copies: string[] = []
  #busy = new Set<string>()
  #gone = false
  #asked = new Set<string>()
  #heard = new Map<string, Promise<void>>()
  /** The audio tracks worth showing. A recording's mix only repeats the tracks after it. */
  tracks: { index: number; name: string }[]

  constructor(public path: string, public name: string, public info: MediaInfo) {
    const all = info.tracks.map((n, index) => ({ index, name: n }))
    this.tracks = all.length > 1 && all[0].name === 'Mix' ? all.slice(1) : all
    if (info.video) api.clips.markers(path).then((m) => (this.marks = m), () => {})
    if (info.video) api.allowPreview(path).then(() => (this.url = convertFileSrc(path)), () => (this.plays = false))
    if (info.video) this.#look((id) => api.videoStrip(id, path, info.duration)).then((b) => { if (!this.#gone) this.strip = URL.createObjectURL(new Blob([b], { type: 'image/jpeg' })) }, () => {})
  }
  async #look<T>(run: (id: string) => Promise<T>): Promise<T> {
    const id = `look${next++}`
    this.#busy.add(id)
    try { return await run(id) } finally { this.#busy.delete(id) }
  }
  /** Nobody needs it any more. */
  end() {
    this.#gone = true
    for (const id of this.#busy) api.cancelJob(id)
    URL.revokeObjectURL(this.strip)
    if (this.#copies.length) api.letGo(this.#copies.splice(0))
  }
  /** A working copy the engine made. It stays for as long as this does. */
  #hold(file: string) { if (this.#gone) api.letGo([file]); else this.#copies.push(file); return file }
  get video() { return !!this.info.video }
  /** Where the picture plays from. Empty until the window has been handed the file. */
  url = $state('')

  /** Gets a track ready to be seen and heard. Asking again costs nothing. */
  want(track: number, keep: Heard) { this.see(track, keep); void this.hear(track, keep) }
  /** Only how loud it is. */
  see(track: number, keep: Heard) {
    const key = `${track} ${keep}`
    const file = keep === 'all' ? this.path : this.split[key]
    if (!file || this.#asked.has(key)) return
    this.#asked.add(key)
    this.#look((id) => api.soundWave(id, file, keep === 'all' ? track : 0, this.info.duration)).then((b) => (this.waves = { ...this.waves, [key]: new Uint8Array(b) }), () => {})
  }
  /** Only its sound. Done once it can be played, or can't be. */
  hear(track: number, keep: Heard): Promise<void> {
    const key = `${track} ${keep}`
    const file = keep === 'all' ? this.path : this.split[key]
    if (!file) return Promise.resolve()
    const asked = this.#heard.get(key)
    if (asked) return asked
    // The window can only play a file's first track, so others are copied out.
    const ready = keep !== 'all' ? Promise.resolve(file) : track === 0 && this.info.tracks.length === 1 ? api.allowPreview(this.path).then(() => this.path) : this.#take(track)
    const heard = ready.then((f) => { this.urls = { ...this.urls, [key]: convertFileSrc(f) } }, () => {})
    this.#heard.set(key, heard)
    return heard
  }
  #take(track: number) { return this.#look((id) => api.soundTrack(id, this.path, track)).then((f) => this.#hold(f)) }
  /** A track without its vocals, only those, or with a cleaner voice has been made. */
  parted(key: string, file: string) { this.split = { ...this.split, [key]: this.#hold(file) } }
  /** The window couldn't play it as it is, so it gets a copy it can. */
  retry(track: number) {
    const key = `${track} all copy`
    if (this.#asked.has(key)) return
    this.#asked.add(key)
    this.#take(track).then((f) => (this.urls = { ...this.urls, [`${track} all`]: convertFileSrc(f) }), () => {})
  }
  /** The file has a new name. Everything found out about it still holds. */
  async moved(path: string, name: string) {
    const was = convertFileSrc(this.path)
    this.path = path
    this.name = name
    await api.allowPreview(path)
    const url = convertFileSrc(path)
    if (this.url) this.url = url
    this.urls = Object.fromEntries(Object.entries(this.urls).map(([k, v]) => [k, v === was ? url : v]))
  }
  /** What the engine reads for a track. */
  from(track: number, keep: Heard): [string, number] { const s = this.split[`${track} ${keep}`]; return keep !== 'all' && s ? [s, 0] : [this.path, track] }
}

/** Open files, by their path, when they last changed and how large they are. One that was changed by another program is looked at again. */
type Known = { path: string; source: Promise<Source> }
const known = new Map<string, Known>()
/** Files only looked at in passing, oldest first. Someone with hundreds of clips shouldn't end up with all of them in memory. */
const passing = new Set<string>()
/** Who's using what. A file somebody has on screen is never let go of. */
const users = new Set<() => Source[]>()
export function holds(what: () => Source[]) { users.add(what); return () => { users.delete(what) } }
function forget(key: string) {
  const k = known.get(key)
  passing.delete(key)
  known.delete(key)
  k?.source.then((s) => { if (![...users].some((u) => u().includes(s))) s.end() }, () => {})
}
/** An edit is done with these. */
export function release(gone: Source[]) {
  for (const [key, k] of known) if (!passing.has(key)) k.source.then((s) => { if (gone.includes(s) && known.get(key) === k && ![...users].some((u) => u().includes(s))) forget(key) }, () => {})
}
export async function open(path: string, name: string, inPassing = false): Promise<Source> {
  const key = `${path}|${(await api.fileStamp(path).catch(() => null))?.join() ?? ''}`
  let k = known.get(key)
  if (!inPassing) passing.delete(key)
  else if (!k || passing.delete(key)) passing.add(key)
  if (passing.size > 16) forget([...passing][0])
  if (!k) {
    // What was known about it before it changed is no use to anyone new.
    for (const [old, o] of known) if (o.path === path) forget(old)
    known.set(key, (k = { path, source: api.probeMedia(path).then((info) => { if (!info.duration) throw `${name} has no readable audio or video.`; return new Source(path, name, info) }) }))
    // A file that couldn't be read may be fine next time.
    k.source.catch(() => { known.delete(key); passing.delete(key) })
  }
  return k.source
}
/** A file has been renamed here. Whatever has it open carries on. */
export async function moved(from: string, to: string, name: string) {
  for (const [key, k] of [...known]) {
    if (k.path !== from) continue
    const now = to + key.slice(from.length)
    known.delete(key)
    known.set(now, { ...k, path: to })
    if (passing.delete(key)) passing.add(now)
    await (await k.source).moved(to, name)
  }
}
