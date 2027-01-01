// Plays an edit before it exists as a file. Every row has two players that take turns, so the next piece is already
// loaded and waiting when a cut comes. A clock leads, and the players are nudged to stay with it.
import { settings } from '../lib/settings.svelte'
import type { Edit, Piece } from './edit.svelte'
import { pace } from './cuts'
import { LOST, nudge } from './pace'

type Part = { key: string; url: string; at: number; start: number; end: number; gain: number; /** How fast it goes by. */ speed: number; /** The file it's from, for when it can't be played. */ lost?: () => void }
type Slot = {
  el: HTMLMediaElement; key: string; url: string; gain: GainNode | null; from: MediaElementAudioSourceNode | null; lost?: () => void
  /** Until when it may still fade out, in milliseconds of the page's clock. */
  rest: number
}
/** How long the end of a piece takes to fade once the next one has begun. A sound that stops dead clicks. */
const FADE = 40

class Deck {
  slots: Slot[]
  #live = 0
  #on = false
  constructor(make: () => HTMLMediaElement, public sound: boolean) {
    this.slots = [0, 1].map(() => {
      const slot: Slot = { el: make(), key: '', url: '', gain: null, from: null, rest: 0 }
      slot.el.preload = 'auto'
      // Keeping the pitch while the speed changes makes sound warble. A hundredth faster or slower without that can't be heard.
      if (sound) slot.el.preservesPitch = false
      slot.el.addEventListener('error', () => { if (slot.url) slot.lost?.() })
      return slot
    })
  }
  get live() { return this.slots[this.#live] }
  #load(s: Slot, p: Part, t: number) {
    if (s.url !== p.url) { s.url = p.url; s.el.src = p.url }
    s.key = p.key
    s.lost = p.lost
    s.rest = 0
    if (s.gain) { s.gain.gain.cancelScheduledValues(0); s.gain.gain.value = 0 }
    if (Math.abs(s.el.currentTime - t) > 0.02) s.el.currentTime = t
  }
  #still(s: Slot) { s.rest = 0; if (!s.el.paused) s.el.pause() }
  /** Gets this row ready for a moment. False while it's still loading what should be heard or seen now. Nothing starts until `go`. */
  aim(parts: Part[], t: number, playing: boolean): boolean {
    const i = parts.findIndex((p) => t >= p.at - 1e-4 && t < p.at + (p.end - p.start) / p.speed - 1e-4)
    const now = parts[i], soon = parts.find((p) => p.at > t + 1e-4 && p !== now)
    this.#on = !!now
    if (now) {
      const k = now.speed, want = now.start + (t - now.at) * k
      let s = this.live
      if (s.key !== now.key || s.url !== now.url) {
        // After a plain split the sound runs straight on, so the same player can too.
        if (s.url === now.url && Math.abs(s.el.currentTime - want) < 0.15) { s.key = now.key; s.lost = now.lost }
        else {
          if (playing && s.gain && !s.el.paused) { s.gain.gain.setTargetAtTime(0, s.gain.context.currentTime, FADE / 5000); s.rest = performance.now() + FADE } else this.#still(s)
          this.#live = 1 - this.#live
          s = this.live
          if (s.key !== now.key || s.url !== now.url || Math.abs(s.el.currentTime - want) > 0.02) this.#load(s, now, want)
        }
      }
      // In the time of the edit, whichever speed the file goes by at.
      const off = (s.el.currentTime - want) / k
      // Slow motion keeps its pitch. At its own speed it's only nudged, and then that would be heard.
      if (this.sound && s.el.preservesPitch !== (k !== 1)) s.el.preservesPitch = k !== 1
      if (!playing) { if (Math.abs(off) > 0.01 / k && !s.el.seeking) s.el.currentTime = want }
      else if (Math.abs(off) > LOST) { if (!s.el.seeking) s.el.currentTime = want }
      else { const rate = k * nudge(off, s.el.playbackRate / k, this.sound); if (s.el.playbackRate !== rate) s.el.playbackRate = rate }
      s.gain?.gain.setTargetAtTime(10 ** (now.gain / 20), s.gain.context.currentTime, 0.008)
    }
    const other = this.slots[1 - this.#live]
    if (performance.now() >= other.rest) {
      this.#still(other)
      if (soon && soon.at - t < 8 && (other.key !== soon.key || other.url !== soon.url)) this.#load(other, soon, soon.start)
    }
    return !now || (this.live.el.readyState >= 2 && !this.live.el.seeking)
  }
  /** Plays what it was aimed at, or stands still. */
  go(on: boolean) {
    if (on && this.#on) { if (this.live.el.paused) this.live.el.play().catch(() => {}) }
    else { this.#still(this.live); if (!on) this.#still(this.slots[1 - this.#live]) }
  }
  empty() {
    for (const s of this.slots) {
      s.el.pause(); s.url = s.key = ''; s.el.removeAttribute('src'); s.el.load()
      s.from?.disconnect(); s.gain?.disconnect()
      s.from = s.gain = null
    }
  }
}

type Strip = { deck: Deck; gain: GainNode | null; duck: GainNode | null; meter: AnalyserNode | null }

export class Player {
  picture: Deck
  #strips = new Map<string, Strip>()
  #ctx: AudioContext | null = null
  #sum: GainNode | null = null
  #even: DynamicsCompressorNode | null = null
  /** Everything together, for the bars above the timeline. */
  meter: AnalyserNode | null = null
  /** How loud each track is right now, in decibels. */
  heard = $state.raw<Record<string, number>>({})
  #frame = 0
  #before = 0
  #waiting = 0
  #gone = false
  /** Which clock the time was last read from. */
  #by = ''
  #metered = 0
  /** What the sound card's clock said last, and when that was. */
  #last = { at: -1, page: 0 }
  #wave = new Float32Array(1024)
  constructor(public edit: Edit, box: () => HTMLElement | undefined) {
    this.picture = new Deck(() => {
      const v = document.createElement('video')
      v.muted = true
      v.playsInline = true
      // A canvas may only draw on what it was allowed to read: see Grade.svelte.
      v.crossOrigin = 'anonymous'
      v.addEventListener('loadedmetadata', () => { if (!v.videoWidth) this.#dark(v) })
      box()?.append(v)
      return v
    }, false)
  }
  #dark(v: HTMLVideoElement) { this.picture.slots.find((s) => s.el === v)?.lost?.() }

  /** The mixer. Browsers only allow one once something has been clicked. */
  #wire() {
    if (this.#ctx) return
    const ctx = (this.#ctx = new AudioContext({ latencyHint: 'playback' }))
    this.#sum = new GainNode(ctx)
    this.#even = new DynamicsCompressorNode(ctx, { threshold: 0, ratio: 1, attack: 0.015, release: 0.35, knee: 6 })
    this.meter = new AnalyserNode(ctx, { fftSize: 2048, smoothingTimeConstant: 0.78 })
    this.#sum.connect(this.#even).connect(this.meter).connect(ctx.destination)
    for (const s of this.#strips.values()) this.#join(s)
  }
  #join(s: Strip) {
    const ctx = this.#ctx
    if (!ctx || s.gain) return
    s.gain = new GainNode(ctx)
    s.duck = new GainNode(ctx)
    s.meter = new AnalyserNode(ctx, { fftSize: 1024, smoothingTimeConstant: 0 })
    s.gain.connect(s.meter).connect(s.duck).connect(this.#sum!)
    for (const slot of s.deck.slots) { slot.gain = new GainNode(ctx); slot.from = ctx.createMediaElementSource(slot.el); slot.from.connect(slot.gain).connect(s.gain) }
  }

  /** A track that's gone leaves nothing behind in the mixer. */
  #part(s: Strip) { s.deck.empty(); s.gain?.disconnect(); s.meter?.disconnect(); s.duck?.disconnect() }

  /**
   * Puts everything at the marker. Runs by itself when something changes while paused, and on every frame while playing.
   * While one row is still loading the others stand still with it, unless it's taken too long already.
   */
  sync(playing = this.edit.playing, patient = true) {
    const e = this.edit, t = Math.min(e.now, Math.max(0, e.length - 1e-3))
    let ready = true
    if (e.kind === 'video') {
      const parts = e.clips.flatMap((c, i): Part[] => {
        const s = e.source(c.path)
        return s?.plays && s.url ? [{ key: String(c.id), url: s.url, at: e.starts[i], start: c.start, end: c.end, gain: 0, speed: pace(c), lost: () => (s.plays = false) }] : []
      })
      ready = this.picture.aim(parts, t, playing)
      for (const s of this.picture.slots) s.el.style.opacity = s === this.picture.live && s.key ? '1' : '0'
    }
    const seen = new Set<string>()
    for (const track of e.tracks) {
      seen.add(track.key)
      let s = this.#strips.get(track.key)
      if (!s) {
        s = { deck: new Deck(() => { const a = new Audio(); a.crossOrigin = 'anonymous'; return a }, true), gain: null, duck: null, meter: null }
        this.#strips.set(track.key, s)
        this.#join(s)
      }
      const parts = track.row.mute ? [] : track.pieces.flatMap((p): Part[] => {
        const url = p.source?.urls[`${p.track} ${p.keep}`]
        return url ? [{ key: p.key, url, at: p.at, start: p.start, end: p.end, gain: p.gain, speed: p.speed, lost: () => p.source.retry(p.track) }] : []
      })
      ready = s.deck.aim(parts, t, playing) && ready
    }
    for (const [key, s] of this.#strips) if (!seen.has(key)) { this.#part(s); this.#strips.delete(key) }
    const go = playing && (ready || !patient)
    this.picture.go(go)
    for (const s of this.#strips.values()) s.deck.go(go)
    return ready
  }
  #level() {
    const e = this.edit, ctx = this.#ctx
    if (!ctx || !this.#sum || !this.#even) return
    const o = settings.sound
    let k = 1
    if (e.kind === 'sound') {
      if (o.fadeIn) k *= Math.min(1, e.now / o.fadeIn)
      if (o.fadeOut) k *= Math.min(1, Math.max(0, (e.length - e.now) / o.fadeOut))
    }
    this.#sum.gain.value = k
    this.#even.threshold.value = e.even ? -22 : -1
    this.#even.ratio.value = e.even ? 3 : 20
    // Twenty times a second is as often as a meter can be read, and as often as a voice needs noticing.
    const now = performance.now()
    if (now - this.#metered < 48) return
    this.#metered = now
    const heard: Record<string, number> = {}, wave = this.#wave
    let lead = 0
    for (const t of e.tracks) {
      const m = this.#strips.get(t.key)?.meter
      if (!m) continue
      m.getFloatTimeDomainData(wave)
      let top = 0, sum = 0
      for (const v of wave) { top = Math.max(top, Math.abs(v)); sum += v * v }
      heard[t.key] = 20 * Math.log10(Math.max(top, 1e-4))
      if (!t.lane?.duck) lead = Math.max(lead, Math.sqrt(sum / wave.length))
    }
    for (const t of e.tracks) this.#strips.get(t.key)?.duck?.gain.setTargetAtTime(t.lane?.duck && lead > 0.02 ? 0.28 : 1, ctx.currentTime, lead > 0.02 ? 0.03 : 0.25)
    this.heard = heard
  }
  /**
   * Seconds on the sound card's own clock. Everything that's heard runs by it, so the marker does too. It only moves on in steps, so what has
   * passed since the last one is added. Without a sound card it stands still, and then the page's clock has to do.
   */
  #time(): { now: number; by: string } {
    const ctx = this.#ctx, page = performance.now()
    if (ctx?.state !== 'running') return { now: page / 1000, by: 'page' }
    if (ctx.currentTime !== this.#last.at) this.#last = { at: ctx.currentTime, page }
    // Headphones that were unplugged take their clock with them.
    else if (page - this.#last.page > 500) return { now: page / 1000, by: 'page' }
    const s = ctx.getOutputTimestamp()
    if (!s.performanceTime || s.contextTime === undefined) return { now: ctx.currentTime, by: 'sound' }
    return { now: s.contextTime + Math.min(0.2, Math.max(0, (page - s.performanceTime) / 1000)), by: 'stamp' }
  }
  play() {
    const e = this.edit
    if (e.empty) return
    this.#wire()
    this.#ctx!.resume()
    if (e.now >= e.length - 0.05) e.now = 0
    e.playing = true
    this.#by = ''
    this.#waiting = 0
    cancelAnimationFrame(this.#frame)
    const step = () => {
      if (!e.playing || this.#gone) return
      const ready = this.sync(true, this.#waiting <= 2)
      const { now, by } = this.#time()
      // The first look at a clock only says where it is.
      const passed = by === this.#by ? Math.min(0.25, Math.max(0, now - this.#before)) : 0
      if (by !== this.#by || now > this.#before) this.#before = now
      this.#by = by
      // The clock waits for what's loading, but not for ever: one broken file shouldn't stop the rest.
      this.#waiting = ready ? 0 : this.#waiting + passed
      if (ready || this.#waiting > 2) e.now = Math.min(e.length, e.now + passed)
      this.#level()
      if (e.now >= e.length) { this.pause(); return }
      this.#frame = requestAnimationFrame(step)
    }
    this.#frame = requestAnimationFrame(step)
  }
  pause() {
    this.edit.playing = false
    cancelAnimationFrame(this.#frame)
    this.heard = {}
    this.sync(false)
  }
  toggle() { if (this.edit.playing) this.pause(); else this.play() }
  end() {
    this.#gone = true
    this.edit.playing = false
    cancelAnimationFrame(this.#frame)
    this.picture.empty()
    for (const s of this.#strips.values()) this.#part(s)
    this.#strips.clear()
    this.#ctx?.close()
  }
}
export type { Piece }
