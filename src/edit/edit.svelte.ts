// What's being edited. Clips sit back to back on the main row, and everything else has a place in time.
// Nothing here touches a file: the engine gets a list of pieces at the end (src-tauri/src/edit.rs).
import { listen } from '@tauri-apps/api/event'
import { api, fileName, type Area, type JobUpdate, type Word, type Work } from '../lib/api'
import { say, type Job } from '../lib/app.svelte'
import { settings } from '../lib/settings.svelte'
import type { Draft } from './drafts.svelte'
import { pace, pauses, sentences, SHORT, slice, span, spread, srt, stops, type Range } from './cuts'
import { PLAIN, type Style } from './style'
import { around, nearest, next as following, placed } from '../clips/marks'
import { type Shape } from '../lib/crop'
import { addons } from '../lib/addons.svelte'
import { holds, open, release, type Heard, type Keep, type Source } from './source.svelte'
import { best, cleaned, cleanOf, deadAir } from './voice'

/** Who wants to know how each slow step is going. */
const waiting = new Map<string, (note: string, progress: number | null) => void>()
listen<JobUpdate>('job', ({ payload: u }) => { if (u.state === 'running') waiting.get(u.id)?.(u.text, u.progress) })

/** `start` and `end` are seconds into the file. `speed` is how fast it goes by, if that isn't as it was filmed, and `smooth` has the frames in between drawn. */
export type Clip = { id: number; path: string; start: number; end: number; gain: number; shape: Shape; crop: Area | null; speed?: number; smooth?: boolean }
/** Done by an add-on, or the basic way. */
export type How = 'ai' | 'basic'
/** A sound with a place of its own, `at` seconds into the edit. */
export type Extra = { id: number; path: string; track: number; start: number; end: number; at: number; gain: number }
export type Lane = { id: number; name: string; gain: number; mute: boolean; duck: boolean; keep: Keep; clean?: string; items: Extra[] }
/** One of the audio tracks that belong to the clips. `clean` is how its voice is cleaned, as in voice.ts. */
export type Row = { gain: number; mute: boolean; keep: Keep; clean?: string }
export type Data = {
  clips: Clip[]; rows: Row[]; lanes: Lane[]; captions: boolean
  /** How the captions look, a look for the colours (see style.ts), twice as many pictures a second, and a larger picture. What isn't there is as it was. */
  style?: Style; lut?: string; double?: How; enlarge?: { times: 2 | 4; how: How }
}
/** A piece of sound, worked out: what to play, from when to when, where and how loud. */
export type Piece = { key: string; source: Source; track: number; keep: Heard; start: number; end: number; at: number; gain: number; speed: number }
/** A row of them, as shown, heard and exported. */
export type Track = { key: string; name: string; row: Row | Lane; lane: Lane | null; pieces: Piece[] }
export type Line = { from: number; to: number; words: Word[]; source: Source; first: number }

/** What's said in each file, by path. A list is never changed, only replaced, so steps to undo can share it. */
type Words = Record<string, readonly Word[]>
/** The edit as it was before a change. */
type Step = { text: string; words: Words }
let next = 1

export class Edit {
  kind: 'video' | 'sound' = 'video'
  #data = $state<Data>({ clips: [], rows: [], lanes: [], captions: false })
  /** Belongs to #data and is undone with it. It's apart because a talk has ten thousand words, and there are a hundred steps to undo. */
  #words = $state.raw<Words>({})
  sources = $state.raw<Record<string, Source>>({})
  /** Where the marker is, in seconds into the edit. */
  now = $state(0)
  playing = $state(false)
  chosen = $state<number | null>(null)
  /** The track whose settings are shown, by key. */
  row = $state('')
  /** The cutting tool is in hand. */
  cutting = $state(false)
  /** How loud stretches were found to be, for the automatic volume. */
  levels = $state.raw<Record<string, number>>({})
  /** Something slow is being worked out: what, how far along, and how to stop it. `note` is the engine's own words for the step it's on. */
  busy = $state<{ id: string; text: string; note?: string; progress: number | null } | null>(null)
  #past = $state.raw<Step[]>([])
  #future = $state.raw<Step[]>([])
  #held = false
  /** Which unfinished edit this is saved as. 0 until there's something to save. See drafts.svelte.ts. */
  draft = 0
  /** What was last exported, and the job doing it. */
  made = $state.raw<{ mark: string; job: Job } | null>(null)
  /** The project file it was opened from or saved to. */
  file = $state<string | null>(null)
  constructor(kind: 'video' | 'sound') { this.kind = kind; holds(() => Object.values(this.sources)) }

  get clips() { return this.#data.clips }
  get lanes() { return this.#data.lanes }
  get empty() { return !this.#data.clips.length }
  get captions() { return this.#data.captions }
  set captions(on: boolean) { this.#data.captions = on }
  get style() { return this.#data.style ?? PLAIN }
  /** Changes how the captions look. What's as usual isn't written down, so an edit that's as it was reads as it did. */
  restyle(to: Partial<Style>) { const s = { ...this.style, ...to }; if (s.look === 'plain' && s.place === 'bottom' && s.size === 1 && !s.colour) delete this.#data.style; else this.#data.style = s }
  /** The look for the colours, how the pictures are counted, and how large they are. */
  get finish() { return { lut: this.#data.lut, double: this.#data.double, enlarge: this.#data.enlarge } }
  set<K extends 'lut' | 'double' | 'enlarge'>(what: K, to: Data[K] | undefined) { this.do(() => { if (to === undefined) delete this.#data[what]; else this.#data[what] = to }) }
  /** How fast a clip goes by. `smooth` only matters for slow ones. */
  rate(c: Clip, speed: number, smooth = false) {
    this.do(() => { if (speed === 1) delete c.speed; else c.speed = speed; if (smooth && speed < 1) c.smooth = true; else delete c.smooth })
  }
  source(path: string) { return this.sources[path] }
  /** Brings everything to one loudness. Each page remembers its own choice. */
  get even() { return this.kind === 'video' ? settings.evenVideo : settings.sound.even }
  set even(on: boolean) { if (this.kind === 'video') settings.evenVideo = on; else settings.sound.even = on }

  /** Where each clip starts. */
  starts = $derived.by(() => { let at = 0; return this.#data.clips.map((c) => { const s = at; at += span(c); return s }) })
  /** How long the clips are together. */
  main = $derived(this.#data.clips.reduce((a, c) => a + span(c), 0))
  /** A video is as long as its picture. Sound goes on for as long as anything can be heard. */
  length = $derived(this.kind === 'video' ? this.main : Math.max(this.main, ...this.#data.lanes.flatMap((l) => l.items.map((i) => i.at + i.end - i.start))))
  /** As far as the timeline has to reach. */
  reach = $derived(Math.max(this.length, ...this.#data.lanes.flatMap((l) => l.items.map((i) => i.at + i.end - i.start))))
  /** The clip under the marker. At the very end, that's still the last one. */
  here = $derived.by(() => {
    const d = this.#data.clips
    if (!d.length) return null
    let i = this.starts.findLastIndex((s) => s <= this.now + 1e-6)
    i = Math.max(0, i)
    return { clip: d[i], index: i, at: this.starts[i], source: this.sources[d[i].path] }
  })
  pick = $derived.by(() => {
    const clip = this.#data.clips.find((c) => c.id === this.chosen)
    if (clip) return { clip, extra: null, lane: null, piece: clip, source: this.sources[clip.path] }
    for (const lane of this.#data.lanes) { const extra = lane.items.find((i) => i.id === this.chosen); if (extra) return { clip: null, extra, lane, piece: extra, source: this.sources[extra.path] } }
    return null
  })

  /** The moments that were marked while recording, where they are in the edit. */
  marks = $derived(placed(this.#data.clips, this.starts, (path) => this.sources[path]?.marks ?? []).sort((a, b) => a.at - b.at))
  /** On to the next of them, and from the last one back to the first. */
  toMark() { const m = following(this.marks, this.now); if (m) this.now = m.at }
  /** Leaves ten seconds on both sides of one of them, and the other clips as they are. */
  trimAround(m = nearest(this.marks, this.now)) {
    const c = m && this.#data.clips.find((c) => c.id === m.clip)
    if (!m || !c) return
    const [from, to] = around(m.inFile, c.start, c.end)
    this.do(() => { this.trim(c, 'end', to); this.trim(c, 'start', from) })
    this.chosen = c.id
    this.now = this.starts[this.#data.clips.indexOf(c)] + (m.inFile - c.start) / pace(c)
  }

  tracks = $derived.by((): Track[] => {
    const d = this.#data
    const wide = Math.max(0, ...d.clips.map((c) => this.sources[c.path]?.tracks.length ?? 0))
    const own = Array.from({ length: wide }, (_, r): Track => {
      const row: Row = d.rows[r] ?? { gain: 0, mute: false, keep: 'all' }
      const names = new Set(d.clips.map((c) => this.sources[c.path]?.tracks[r]?.name).filter(Boolean))
      return {
        key: `row ${r}`, row, lane: null,
        name: names.size === 1 && wide > 1 ? [...names][0]! : wide > 1 ? `Audio ${r + 1}` : 'Audio',
        pieces: d.clips.flatMap((c, i) => {
          const source = this.sources[c.path], t = source?.tracks[r]
          return t ? [{ key: `${c.id} ${r}`, source, track: t.index, keep: best(source.split, t.index, row.keep, row.clean), start: c.start, end: c.end, at: this.starts[i], gain: c.gain + row.gain + this.#lift(c.path, t.index, c), speed: pace(c) }] : []
        }),
      }
    })
    return [...own, ...d.lanes.map((l): Track => ({
      key: `lane ${l.id}`, row: l, lane: l, name: l.name,
      pieces: l.items.map((i) => ({ key: `${i.id}`, source: this.sources[i.path], track: i.track, keep: best(this.sources[i.path]?.split ?? {}, i.track, l.keep, l.clean), start: i.start, end: i.end, at: i.at, gain: i.gain + l.gain + this.#lift(i.path, i.track, i), speed: 1 })),
    }))]
  })
  #lift(path: string, track: number, p: { start: number; end: number }) { return this.even ? (this.levels[levelKey(path, track, p)] ?? 0) : 0 }
  /** Measures what hasn't been yet. Called whenever the pieces change while the automatic volume is on. */
  measure() {
    const all = [...this.#data.clips.flatMap((c) => (this.sources[c.path]?.tracks ?? []).map((t) => [c.path, t.index, c] as const)), ...this.#data.lanes.flatMap((l) => l.items.map((i) => [i.path, i.track, i] as const))]
    for (const [path, track, p] of all) {
      const key = levelKey(path, track, p)
      if (key in this.levels || asked.has(key)) continue
      asked.add(key)
      api.soundLevel(path, track, p.start, p.end).then((v) => (this.levels = { ...this.levels, [key]: Math.round(v * 2) / 2 }), () => asked.delete(key))
    }
  }

  // ---------------------------------------------------------------- captions

  /** What's said in the edit as it is now: words in parts that were cut out are gone. */
  lines = $derived.by((): Line[] => {
    const out: Line[] = []
    this.#data.clips.forEach((c, i) => {
      const source = this.sources[c.path], when = (t: number) => this.starts[i] + (t - c.start) / pace(c)
      let said: { w: Word; n: number }[] = []
      const end = () => { if (said.length) out.push(...share(said).map((l) => ({ from: l[0].w.from, to: l.at(-1)!.w.to, words: l.map((x) => x.w), source, first: l[0].n }))); said = [] }
      this.#words[c.path]?.forEach((w, n) => {
        const mid = (w.from + w.to) / 2
        if (mid < c.start || mid >= c.end) return end()
        const last = said.at(-1)?.w, from = when(Math.max(w.from, c.start))
        // A pause or the end of a sentence always starts a new line.
        if (last && stops(last, { from })) end()
        said.push({ w: { ...w, from, to: when(Math.min(w.to, c.end)) }, n })
      })
      end()
    })
    return out
  })
  heard = $derived(this.#data.clips.some((c) => this.#words[c.path]))
  /** Whether nobody has listened to this file yet. */
  unheard(path: string) { return !this.#words[path] }
  /** Changes what a line says. The new words share its time by how long they are. */
  rewrite(line: Line, text: string) {
    const path = line.source.path, words = this.#words[path]
    if (!words || text.trim() === said(line)) return
    const old = words.slice(line.first, line.first + line.words.length)
    const now = [...words.slice(0, line.first), ...spread(text, old[0].from, old.at(-1)!.to), ...words.slice(line.first + old.length)]
    this.do(() => (this.#words = { ...this.#words, [path]: now }))
  }
  /**
   * Finds out what's said in every file that hasn't been listened to, or in all of them `again`. `row` is the audio track to listen to, counted
   * as the timeline shows them. Without one it's the microphone, when it has a track to itself: that's where the voice is clearest.
   */
  async listen(again = false, row: number | null = null) {
    const fresh: Words = {}
    for (const path of new Set(this.#data.clips.map((c) => c.path))) {
      const s = this.sources[path]
      if ((!again && this.#words[path]) || !s.info.tracks.length) continue
      const from = (row === null ? undefined : s.tracks[row]) ?? s.tracks.find((t) => t.name === 'Microphone')
      const found = await this.#slow('Transcribing', (id) => api.hearWords(id, path, from?.index ?? 0, settings.speech, settings.spoken))
      if (!found) return false
      fresh[path] = s.words = found
      if (!again) this.#learn({ [path]: found })
    }
    if (again && Object.keys(fresh).length) this.do(() => (this.#words = { ...this.#words, ...fresh }))
    return true
  }
  /**
   * Puts the captions into another language, as one change. English is heard afresh from what's spoken. Every other language is translated from the
   * captions as they are, corrections too, and each sentence keeps its time.
   */
  async translate(to: string, row: number | null = null) {
    const fresh: Words = {}
    for (const path of new Set(this.#data.clips.map((c) => c.path))) {
      const s = this.sources[path], words = this.#words[path]
      if (!words?.length) continue
      if (to === 'en') {
        const from = (row === null ? undefined : s.tracks[row]) ?? s.tracks.find((t) => t.name === 'Microphone')
        const found = await this.#slow('Translating', (id) => api.hearWords(id, path, from?.index ?? 0, settings.speech, settings.spoken, true))
        if (!found) return false
        fresh[path] = found
      } else {
        const all = sentences(words), now = await this.#slow('Translating', (id) => api.translateLines(id, all, to))
        if (!now) return false
        fresh[path] = all.flatMap((l, i) => spread(now[i] ?? '', l.start, l.end))
      }
    }
    if (!Object.keys(fresh).length) return false
    this.do(() => (this.#words = { ...this.#words, ...fresh }))
    return true
  }
  /** Has a script read aloud, and puts it on a track of its own. */
  async narrate(text: string, voice: string, speed: number) {
    const path = await this.#slow('Generating voiceover', (id) => api.narrate(id, text, voice, speed))
    if (path) await this.add([{ path, name: fileName(path) }], 'track')
  }
  /** What was found out for the first time isn't a change somebody made, so undoing the last one doesn't forget it. */
  #learn(words: Words) {
    const add = (w: Words) => ({ ...words, ...w })
    this.#words = add(this.#words)
    this.#past = this.#past.map((s) => ({ ...s, words: add(s.words) }))
    this.#future = this.#future.map((s) => ({ ...s, words: add(s.words) }))
  }

  /** Takes several stretches out at once, as one change. Returns how many there were. */
  cutAll(gone: Range[]) {
    if (!gone.length) return 0
    const at = Math.min(...gone.map((g) => g[0])), here = this.now
    this.do(() => (this.#data.clips = slice(this.#data.clips, gone, () => next++)))
    // The marker stays on the same picture, or goes to the cut if that's gone.
    const before = gone.reduce((n, [a, b]) => n + Math.max(0, Math.min(here, b) - a), 0)
    this.now = Math.max(0, Math.min(this.length, here < at ? here : here - before))
    return gone.length
  }
  cutLine(line: Line) { return this.cutAll([[line.from, line.to]]) }
  cutPauses() { return this.cutAll(pauses(this.#data.clips.map((c) => ({ start: c.start, end: c.end, speed: c.speed, words: this.#words[c.path] as Word[] | undefined })))) }
  /** What's said as subtitles, with every correction. */
  get srt() { return srt(this.lines.map((l) => ({ from: l.from, to: l.to, text: said(l) }))) }
  /**
   * Cuts out every stretch in which nobody speaks. Returns how many there were, 'silent' if nobody speaks at all, or nothing if it was stopped. It
   * listens to the microphone, when that has a track to itself.
   */
  async cutDeadAir(learned: boolean): Promise<number | 'silent' | null> {
    const heard: Record<string, string> = {}
    for (const path of new Set(this.#data.clips.map((c) => c.path))) {
      const s = this.sources[path]
      if (!s.info.tracks.length) continue
      const track = s.tracks.find((t) => t.name === 'Microphone')?.index ?? 0, key = (heard[path] = `${track} ${learned}`)
      if (s.speech[key]) continue
      const found = await this.#slow('Listening for speech', (id) => api.findSpeech(id, path, track, learned))
      if (!found) return null
      s.speech = { ...s.speech, [key]: found }
    }
    const clips = this.#data.clips.map((c) => ({ start: c.start, end: c.end, speed: c.speed, speech: this.sources[c.path].speech[heard[c.path]] }))
    if (!clips.some((c) => c.speech?.some((s) => s.to > c.start && s.from < c.end))) return 'silent'
    return this.cutAll(deadAir(clips))
  }

  /** Makes every file a track needs, to be heard with or without its vocals and with a clean voice. False if one couldn't be. */
  async #make(track: Track, keep: Keep, clean: string | undefined): Promise<boolean | 'mono'> {
    let mono = false
    const [what, how] = keep.split(' '), c = cleanOf(clean)
    for (const { source: s, track: n } of track.pieces) {
      let from: [string, number] = [s.path, n]
      if (what !== 'all') {
        const key = `${n} ${keep}`
        if (!s.split[key]) {
          const made = await this.#slow(what === 'voice' ? 'Keeping only vocals' : 'Removing vocals', (id) => api.splitVocals(id, s.path, n, what === 'voice', how === 'ai'), (e) => (mono = /^This audio is mono/.test(e)))
          if (!made) return mono ? 'mono' : false
          s.parted(key, made)
        }
        from = [s.split[key], 0]
      }
      if (!c) continue
      const key = `${n} ${cleaned(keep, clean)}`
      if (s.split[key]) continue
      const made = await this.#slow('Cleaning up voices', (id) => api.cleanVoice(id, ...from, c.strength, c.how === 'ai'))
      if (!made) return false
      s.parted(key, made)
    }
    return true
  }
  /** Takes the voice out of a track, or puts it back. Says so if the basic method can't, because both sides are the same. */
  async keep(track: Track, keep: Keep): Promise<'mono' | void> {
    this.#refused = new Set()
    const made = await this.#make(track, keep, track.row.clean)
    if (made === 'mono') return 'mono'
    if (made) this.do(() => { this.#own(track).keep = keep })
  }
  /** Cleans the voice on a track, or leaves it as it came. `clean` is how and how much, as in voice.ts. */
  async clean(track: Track, clean: string | undefined) {
    if (clean === track.row.clean) return
    this.#refused = new Set()
    if (await this.#make(track, track.row.keep, clean)) this.do(() => { const r = this.#own(track); if (clean) r.clean = clean; else delete r.clean })
  }
  /** Tracks that couldn't be made the way they're set, so they aren't tried over and over. */
  #refused = $state.raw<ReadonlySet<string>>(new Set())
  /** Tracks with something on them that came later than what was done to the rest. */
  behind = $derived.by(() => this.tracks.filter((x) => {
    const want = cleaned(x.row.keep, x.row.clean)
    return want !== 'all' && x.pieces.some((p) => p.keep !== want && !this.#refused.has(`${p.source.path} ${p.track} ${want}`))
  }))
  /** Brings those up to date. */
  async catchUp() {
    const [x] = this.behind
    if (!x || this.busy) return
    if ((await this.#make(x, x.row.keep, x.row.clean)) !== true) this.#refused = new Set([...this.#refused, ...x.pieces.map((p) => `${p.source.path} ${p.track} ${cleaned(x.row.keep, x.row.clean)}`)])
  }
  /** The row's own settings, made the first time something about it changes. */
  #own(track: Track) {
    if (track.lane) return this.#data.lanes.find((l) => l.id === track.lane!.id)!
    const r = Number(track.key.slice(4))
    while (this.#data.rows.length <= r) this.#data.rows.push({ gain: 0, mute: false, keep: 'all' })
    return this.#data.rows[r]
  }
  tune(track: Track, to: Partial<Row & Lane>) { Object.assign(this.#own(track), to) }
  /** `known` takes over telling about a problem by returning true. */
  async #slow<T>(text: string, run: (id: string) => Promise<T>, known?: (e: string) => boolean): Promise<T | null> {
    const id = `edit${next++}`
    this.busy = { id, text, progress: null }
    waiting.set(id, (note, progress) => { if (this.busy?.id === id) Object.assign(this.busy, { note, progress }) })
    try { return await run(id) } catch (e) { if (String(e) !== 'cancelled' && this.busy && !known?.(String(e))) say(String(e), true); return null } finally { waiting.delete(id); this.busy = null }
  }
  stop() { if (this.busy) { api.cancelJob(this.busy.id); this.busy = null } }

  // ---------------------------------------------------------------- changing it

  #keep(): Step { return { text: JSON.stringify($state.snapshot(this.#data)), words: this.#words } }
  /** Makes a change that can be taken back. */
  do(change: () => void) {
    if (!this.#held) { this.#past = [...this.#past.slice(-99), this.#keep()]; this.#future = [] }
    change()
    this.now = Math.min(this.now, this.length)
  }
  /** Everything until `release` is one change, however many steps it takes. Used while dragging. */
  hold() { if (!this.#held) { this.#past = [...this.#past.slice(-99), this.#keep()]; this.#future = []; this.#held = true } }
  release() {
    this.#held = false
    // Picking something up and putting it back isn't a change.
    const was = this.#past.at(-1), now = this.#keep()
    if (was && was.text === now.text && was.words === now.words) this.#past = this.#past.slice(0, -1)
  }
  get canUndo() { return this.#past.length > 0 }
  get canRedo() { return this.#future.length > 0 }
  #step(from: 'past' | 'future') {
    const list = from === 'past' ? this.#past : this.#future, to = list.at(-1)
    if (!to) return
    const was = this.#keep()
    if (from === 'past') { this.#past = list.slice(0, -1); this.#future = [...this.#future, was] } else { this.#future = list.slice(0, -1); this.#past = [...this.#past, was] }
    this.#data = JSON.parse(to.text)
    this.#words = to.words
    this.now = Math.min(this.now, this.length)
  }
  undo() { this.#step('past') }
  redo() { this.#step('future') }

  /** `join` puts files after the last clip, `track` puts their sound on a track of its own, at the marker. */
  async add(files: { path: string; name: string }[], how: 'join' | 'track' = 'join') {
    const good: Source[] = []
    for (const f of files) {
      try {
        const s = await open(f.path, f.name)
        if (!s.info.tracks.length && (how === 'track' || this.kind === 'sound')) throw `${f.name} has no audio track.`
        good.push(s)
      } catch (e) { say(String(e), true) }
    }
    if (!good.length) return
    if (this.kind === 'video' && this.empty && !good.some((s) => s.video && how === 'join')) return say('Add a video first. Then you can drop sounds onto it.', true)
    this.sources = { ...this.sources, ...Object.fromEntries(good.map((s) => [s.path, s])) }
    // A file somebody listened to earlier still has its words.
    this.#learn(Object.fromEntries(good.filter((s) => s.words).map((s) => [s.path, s.words!])))
    this.do(() => {
      for (const s of good) {
        const apart = how === 'track' || (this.kind === 'video' && !s.video)
        const long = s.info.duration
        if (!apart) {
          const c: Clip = { id: next++, path: s.path, start: 0, end: long, gain: 0, shape: 'whole', crop: null }
          this.#data.clips.push(c)
          this.chosen = c.id
          continue
        }
        const at = this.now >= this.length - 0.1 ? 0 : this.now
        const i: Extra = { id: next++, path: s.path, track: s.tracks[0].index, start: 0, end: long, at, gain: 0 }
        // A free stretch on a track that's there already, or a new one.
        const lane = this.#data.lanes.find((l) => l.name === s.name.replace(/\.[^.]+$/, '') && free(l, i))
        if (lane) lane.items.push(i)
        else this.#data.lanes.push({ id: next++, name: s.name.replace(/\.[^.]+$/, ''), gain: 0, mute: false, duck: false, keep: 'all', items: [i] })
        this.chosen = i.id
      }
    })
  }
  /** Cuts whatever is at this moment in two: one sound, or the clip with everything that belongs to it. */
  split(t = this.now, id: number | null = this.pick?.extra && inside(this.pick.extra, t) ? this.chosen : null) {
    const lane = this.#data.lanes.find((l) => l.items.some((i) => i.id === id))
    const e = lane?.items.find((i) => i.id === id)
    if (lane && e) {
      if (!inside(e, t)) return
      const cut = e.start + t - e.at
      this.do(() => { const b = { ...e, id: next++, start: cut, at: t }; lane.items.push(b); e.end = cut; this.chosen = b.id })
      return
    }
    const i = this.#data.clips.findIndex((c, n) => t > this.starts[n] + SHORT && t < this.starts[n] + span(c) - SHORT)
    if (i < 0) return
    const c = this.#data.clips[i], cut = c.start + (t - this.starts[i]) * pace(c)
    this.do(() => { const b: Clip = { ...$state.snapshot(c), id: next++, start: cut }; this.#data.clips.splice(i + 1, 0, b); c.end = cut; this.chosen = b.id })
  }
  /** Takes a stretch out. Clips close up behind it, and sounds stay where they are. */
  cutOut(from: number, to: number, id: number | null = null) {
    if (to - from < SHORT) return
    this.do(() => {
      const lane = this.#data.lanes.find((l) => l.items.some((i) => i.id === id))
      if (lane) {
        lane.items = lane.items.flatMap((i) => {
          if (i.id !== id) return [i]
          const end = i.at + i.end - i.start
          return [{ ...i, end: i.start + Math.max(0, Math.min(from, end) - i.at) }, { ...i, id: next++, start: i.start + Math.max(0, to - i.at), at: Math.max(to, i.at) }].filter((p) => p.end - p.start > SHORT)
        })
        if (!lane.items.length) this.#data.lanes = this.#data.lanes.filter((l) => l !== lane)
        return
      }
      this.#data.clips = slice(this.#data.clips, [[from, to]], () => next++)
    })
    this.now = Math.min(from, this.length)
  }
  remove(id = this.chosen) {
    if (id === null) return
    this.do(() => {
      const i = this.#data.clips.findIndex((c) => c.id === id)
      if (i >= 0) { this.#data.clips.splice(i, 1); this.chosen = this.#data.clips[Math.min(i, this.#data.clips.length - 1)]?.id ?? null; return }
      for (const l of this.#data.lanes) l.items = l.items.filter((x) => x.id !== id)
      this.#data.lanes = this.#data.lanes.filter((l) => l.items.length)
      this.chosen = null
    })
  }
  drop(lane: Lane) { this.do(() => (this.#data.lanes = this.#data.lanes.filter((l) => l.id !== lane.id))) }
  move(id: number, to: number) {
    const from = this.#data.clips.findIndex((c) => c.id === id)
    if (from < 0 || to === from || to < 0 || to >= this.#data.clips.length) return
    const [c] = this.#data.clips.splice(from, 1)
    this.#data.clips.splice(to, 0, c)
  }
  /** Moves a sound in time, as far as its neighbours allow. */
  slide(e: Extra, at: number) {
    const lane = this.#data.lanes.find((l) => l.items.includes(e))
    if (lane && free(lane, { ...e, at: Math.max(0, at) })) e.at = Math.max(0, at)
  }
  trim(p: Clip | Extra, side: 'start' | 'end', t: number) {
    const long = this.sources[p.path].info.duration, was = p.start
    if (side === 'start') {
      p.start = Math.min(Math.max(0, t, 'at' in p ? p.start - p.at : 0), p.end - 0.1)
      // A sound's other end stays put.
      if ('at' in p) p.at += p.start - was
    } else p.end = Math.max(Math.min(long, t), p.start + 0.1)
  }
  /** Starts over. One step back brings everything up to here back, and files only older steps knew are let go of. */
  clear() {
    this.playing = false
    this.#past = []
    this.do(() => { this.#data = { clips: [], rows: [], lanes: [], captions: false }; this.#words = {} })
    this.now = 0
    this.chosen = null
    this.file = null
    this.#tidy()
  }
  /** Lets go of files that no step back or forward leads to. */
  #tidy() {
    const all = [this.#keep(), ...this.#past, ...this.#future].map((s) => s.text), used = (p: string) => all.some((t) => t.includes(JSON.stringify(p)))
    const gone = Object.values(this.sources).filter((s) => !used(s.path))
    if (!gone.length) return
    this.sources = Object.fromEntries(Object.entries(this.sources).filter(([p]) => used(p)))
    release(gone)
  }

  // ---------------------------------------------------------------- keeping it

  /** Everything about it as text. Two edits that read the same are the same. */
  mark() { const s = this.#keep(); return s.text + Object.values(s.words).map(numbered).join() }
  get words() { return this.#words }
  /** Everything needed to carry on with it another time. */
  pack(): Pick<Draft, 'data' | 'names' | 'words' | 'split'> {
    const data = $state.snapshot(this.#data) as Data, paths = new Set([...data.clips, ...data.lanes.flatMap((l) => l.items)].map((p) => p.path))
    const used = Object.entries(this.sources).filter(([p]) => paths.has(p))
    return {
      data, names: Object.fromEntries(used.map(([p, s]) => [p, s.name])), words: Object.fromEntries(used.filter(([p]) => this.#words[p]).map(([p]) => [p, this.#words[p] as Word[]])),
      split: Object.fromEntries(used.filter(([, s]) => Object.keys(s.split).length).map(([p, s]) => [p, s.split])),
    }
  }
  /** The picture isn't just cut: it goes by at another speed, or is finished in some way. */
  get #changed() { const d = this.#data; return d.clips.some((c) => c.speed) || !!d.lut || !!d.double || !!d.enlarge }
  /** Something has been done to it that would be a shame to lose. A file that was only opened isn't that. */
  get worth() {
    const d = this.#data, [c] = d.clips
    return !!c && (d.clips.length > 1 || d.lanes.length > 0 || !!c.crop || !!c.gain || this.#changed || c.start > 0.01 || c.end < (this.sources[c.path]?.info.duration ?? 0) - 0.05
      || d.rows.some((r) => r.gain || r.mute || r.clean || r.keep !== 'all') || d.clips.some((c) => this.#words[c.path]))
  }
  /** Carries on with an unfinished edit. Returns what couldn't be found, or nothing if it's all there. */
  async resume(d: Pick<Draft, 'data' | 'names' | 'words' | 'split'> & { id: number }): Promise<{ names: string[]; all: boolean } | null> {
    const data = structuredClone($state.snapshot(d.data)) as Data
    const paths = [...new Set([...data.clips, ...data.lanes.flatMap((l) => l.items)].map((p) => p.path))], got: Record<string, Source> = {}
    const there = await api.stillThere(paths)
    for (const [i, p] of paths.entries()) if (there[i]) try { got[p] = await open(p, d.names[p] ?? fileName(p)) } catch { /* it can't be read any more */ }
    const names = paths.filter((p) => !got[p]).map((p) => d.names[p] ?? fileName(p))
    // Something else may be in a file's place by now, and be shorter.
    const fits = (p: Clip | Extra) => { const s = got[p.path]; if (s) p.end = Math.min(p.end, s.info.duration); return !!s && p.end - p.start > SHORT }
    data.clips = data.clips.filter((c) => fits(c) && (this.kind === 'video' ? got[c.path].video : got[c.path].tracks.length > 0))
    for (const l of data.lanes) l.items = l.items.filter((i) => fits(i) && got[i.path].info.tracks.length > i.track)
    data.lanes = data.lanes.filter((l) => l.items.length)
    if (!data.clips.length) return { names, all: true }
    const words: Words = {}
    for (const [p, s] of Object.entries(got)) {
      const w = d.words[p] ?? s.words
      if (w) words[p] = w
      // Separated vocals are only kept for a few days.
      const split = Object.entries(d.split[p] ?? {}), left = await api.stillThere(split.map(([, f]) => f))
      const good = split.filter((_, i) => left[i])
      await Promise.all(good.map(([, f]) => api.allowPreview(f).catch(() => {})))
      s.split = { ...Object.fromEntries(good), ...s.split }
    }
    next = Math.max(next, ...[...data.clips, ...data.lanes, ...data.lanes.flatMap((l) => l.items)].map((x) => x.id + 1))
    this.playing = false
    this.sources = { ...this.sources, ...got }
    this.#data = data
    this.#words = words
    this.#past = []; this.#future = []; this.made = null
    this.file = null
    this.#tidy()
    this.now = 0
    this.chosen = null
    this.draft = names.length ? 0 : d.id
    for (const x of this.tracks) if (x.row.keep !== 'all' && x.pieces.some((p) => !p.source.split[`${p.track} ${x.row.keep}`])) {
      this.#own(x).keep = 'all'
      say('The separated vocals have been cleared. Separate them again under Vocals.')
    }
    // A clean voice is made again by itself, but nothing is downloaded for that without asking.
    const without = this.tracks.filter((x) => cleanOf(x.row.clean)?.how === 'ai' && this.behind.includes(x))
    if (without.length) await addons.refresh()
    if (without.length && !addons.has('voice-denoise')) {
      for (const x of without) this.#own(x).clean = x.row.clean!.replace('ai', 'basic')
      say('The AI voice cleaner isn’t installed, so the basic method is used.')
    }
    const lacks = (id: string, used: boolean) => used && !addons.has(id), drawn = data.clips.some((c) => c.smooth) || data.double === 'ai'
    if (drawn || data.enlarge?.how === 'ai') await addons.refresh()
    if (lacks('slowmo-ai', drawn) || lacks('upscaler', data.enlarge?.how === 'ai')) {
      const d = this.#data
      if (!addons.has('slowmo-ai')) { for (const c of d.clips) delete c.smooth; if (d.double === 'ai') d.double = 'basic' }
      if (d.enlarge && !addons.has('upscaler')) d.enlarge.how = 'basic'
      say('An AI add-on this project uses isn’t installed, so the basic method is used.')
    }
    return names.length ? { names, all: false } : null
  }

  // ---------------------------------------------------------------- making it

  get plain() {
    const [c] = this.#data.clips
    return this.#data.clips.length === 1 && !this.#data.lanes.length && !c.crop && !c.gain && !this.#changed && this.#data.rows.every((r) => !r.gain && !r.mute && !r.clean && r.keep === 'all') && !(this.captions && this.lines.length) && !this.even
      && !(this.kind === 'sound' && (settings.sound.fadeIn || settings.sound.fadeOut))
  }
  get untouched() { const [c] = this.#data.clips; return this.plain && c.end - c.start > this.sources[c.path].info.duration - 0.05 }
  work(fit: Extract<Work, { kind: 'compress' }>['options'] | null): Work {
    const s = settings.sound, name = this.sources[this.#data.clips[0].path].name.replace(/\.[^.]+$/, ''), video = this.kind === 'video'
    return { kind: 'edit', fit, edit: {
      from: this.#data.clips[0].path,
      clips: video ? this.#data.clips.map((c) => ({ src: c.path, start: c.start, end: c.end, crop: c.crop, speed: pace(c), smooth: !!c.smooth })) : [],
      rows: this.tracks.filter((t) => !t.row.mute).map((t) => ({ duck: t.lane?.duck ?? false, pieces: t.pieces.map((p) => { const [src, track] = p.source.from(p.track, p.keep); return { src, track, start: p.start, end: p.end, at: p.at, gain: p.gain, speed: p.speed } }) })),
      length: this.length, fadeIn: video ? 0 : s.fadeIn, fadeOut: video ? 0 : s.fadeOut, even: this.even,
      captions: video && this.captions ? this.lines.map((l) => l.words.map((w, i) => ({ ...w, text: w.text + after(l, i) }))) : [],
      style: { ...this.style, colour: this.style.colour || null }, lut: this.#data.lut ?? null, double: this.#data.double ?? null, enlarge: this.#data.enlarge ?? null,
      target: video ? 'mp4' : s.target, name: `${name} (${fit ? 'Discord' : this.plain ? 'trimmed' : 'edited'})`, gpu: settings.compress.gpu, fast: video && settings.fastTrim && this.plain && !fit,
    } }
  }
}

const asked = new Set<string>()
/** Divides a sentence into lines of about the same length, each short enough to read at a glance, so no word is left alone at the end. */
function share<T extends { w: Word }>(said: T[]): T[][] {
  const long = (l: T[]) => l.reduce((a, x) => a + x.w.text.length * (TIGHT.test(x.w.text) ? 2 : 1) + 1, 0)
  const all = long(said), count = Math.ceil(all / 34), out: T[][] = [[]]
  let done = 0
  for (const x of said) {
    const one = long([x])
    if (out.length < count && out.at(-1)!.length && done + one / 2 > (all * out.length) / count) out.push([])
    out.at(-1)!.push(x)
    done += one
  }
  return out
}
const levelKey = (path: string, track: number, p: { start: number; end: number }) => `${path}|${track}|${p.start.toFixed(1)}|${p.end.toFixed(1)}`
const inside = (e: Extra, t: number) => t > e.at + SHORT && t < e.at + e.end - e.start - SHORT
const free = (l: Lane, e: Extra) => l.items.every((i) => i.id === e.id || e.at >= i.at + i.end - i.start - 1e-3 || i.at >= e.at + e.end - e.start - 1e-3)
/** Chinese, Japanese and Thai don't put spaces between words. */
const TIGHT = /[\u0e00-\u0e7f\u3000-\u30ff\u3400-\u9fff\uff00-\uffef]/
export const gap = (a: string, b: string) => (TIGHT.test(a.slice(-1)) || TIGHT.test(b[0] ?? '') ? '' : ' ')
/** What comes between a word and the next one in its line. */
const after = (l: Line, i: number) => (l.words[i + 1] ? gap(l.words[i].text, l.words[i + 1].text) : '')
/** A line as it reads. */
export const said = (l: Line) => l.words.map((w, i) => w.text + after(l, i)).join('')
/** Tells lists of words apart without reading them. */
const numbers = new WeakMap<object, number>()
const numbered = (w: object) => { if (!numbers.has(w)) numbers.set(w, next++); return numbers.get(w)! }

export const cut = new Edit('video')
export const mix = new Edit('sound')
