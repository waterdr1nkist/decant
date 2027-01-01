import { convertFileSrc } from '@tauri-apps/api/core'
import { api, type MediaInfo, type Word } from '../lib/api'

/** What's kept of a track: all of it, or what's left without the voice, or only the voice. */
/** What's heard of a track. Found with the AI model, or the basic way. */
export type Keep = 'all' | 'music' | 'voice' | 'music ai' | 'voice ai'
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
  /** Tracks without their vocals, or only those: files of their own. */
  split = $state.raw<Record<string, string>>({})
  words = $state<Word[] | null>(null)
  #asked = new Set<string>()
  /** The audio tracks worth showing. A recording's mix only repeats the tracks after it. */
  tracks: { index: number; name: string }[]

  constructor(public path: string, public name: string, public info: MediaInfo) {
    const all = info.tracks.map((n, index) => ({ index, name: n }))
    this.tracks = all.length > 1 && all[0].name === 'Mix' ? all.slice(1) : all
    if (info.video) api.allowPreview(path).then(() => (this.url = convertFileSrc(path)), () => (this.plays = false))
    if (info.video) api.videoStrip(path, info.duration).then((b) => (this.strip = URL.createObjectURL(new Blob([b], { type: 'image/jpeg' }))), () => {})
  }
  get video() { return !!this.info.video }
  /** Where the picture plays from. Empty until the window has been handed the file. */
  url = $state('')

  /** Gets a track ready to be seen and heard. Asking again costs nothing. */
  want(track: number, keep: Keep) {
    const key = `${track} ${keep}`
    const file = keep === 'all' ? this.path : this.split[key]
    if (!file || this.#asked.has(key)) return
    this.#asked.add(key)
    api.soundWave(file, keep === 'all' ? track : 0, this.info.duration).then((b) => (this.waves = { ...this.waves, [key]: new Uint8Array(b) }), () => {})
    // The window can only play a file's first track, so others are copied out.
    const ready = keep !== 'all' ? Promise.resolve(file) : track === 0 && this.info.tracks.length === 1 ? api.allowPreview(this.path).then(() => this.path) : this.#take(track)
    ready.then((f) => (this.urls = { ...this.urls, [key]: convertFileSrc(f) }), () => {})
  }
  #take(track: number) { return api.soundTrack(`side${next++}`, this.path, track) }
  /** The window couldn't play it as it is, so it gets a copy it can. */
  retry(track: number) {
    const key = `${track} all copy`
    if (this.#asked.has(key)) return
    this.#asked.add(key)
    this.#take(track).then((f) => (this.urls = { ...this.urls, [`${track} all`]: convertFileSrc(f) }), () => {})
  }
  /** What the engine reads for a track. */
  from(track: number, keep: Keep): [string, number] { const s = this.split[`${track} ${keep}`]; return keep !== 'all' && s ? [s, 0] : [this.path, track] }
}

const known = new Map<string, Promise<Source>>()
export function open(path: string, name: string) {
  let s = known.get(path)
  if (!s) known.set(path, (s = api.probeMedia(path).then((info) => { if (!info.duration) throw `${name} has no readable audio or video.`; return new Source(path, name, info) })))
  // A file that couldn't be read may be fine next time.
  s.catch(() => known.delete(path))
  return s
}
