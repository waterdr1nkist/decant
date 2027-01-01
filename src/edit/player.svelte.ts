// Plays an edit before it exists as a file. Every row has two players that take turns, so the next piece is already
// loaded and waiting when a cut comes. A clock leads, and the players are nudged to stay with it.
import { settings } from '../lib/settings.svelte'
import type { Edit, Piece } from './edit.svelte'

type Part = { key: string; url: string; at: number; start: number; end: number; gain: number; /** The file it's from, for when it can't be played. */ lost?: () => void }
type Slot = { el: HTMLMediaElement; key: string; url: string; gain: GainNode | null; lost?: () => void }

class Deck {
  slots: Slot[]
  #live = 0
  constructor(make: () => HTMLMediaElement) {
    this.slots = [0, 1].map(() => {
      const slot: Slot = { el: make(), key: '', url: '', gain: null }
      slot.el.preload = 'auto'
      slot.el.addEventListener('error', () => { if (slot.url) slot.lost?.() })
      return slot
    })
  }
  get live() { return this.slots[this.#live] }
  #load(s: Slot, p: Part, t: number) {
    if (s.url !== p.url) { s.url = p.url; s.el.src = p.url }
    s.key = p.key
    s.lost = p.lost
    if (Math.abs(s.el.currentTime - t) > 0.02) s.el.currentTime = t
  }
  /** Brings this row to a moment. False while it's still loading what should be heard or seen now. */
  tick(parts: Part[], t: number, playing: boolean): boolean {
    const i = parts.findIndex((p) => t >= p.at - 1e-4 && t < p.at + p.end - p.start - 1e-4)
    const now = parts[i], soon = parts.find((p) => p.at > t + 1e-4 && p !== now)
    if (!now) for (const s of this.slots) s.el.pause()
    else {
      const want = now.start + t - now.at
      let s = this.live
      if (s.key !== now.key || s.url !== now.url) {
        // After a plain split the sound runs straight on, so the same player can too.
        if (s.url === now.url && Math.abs(s.el.currentTime - want) < 0.15) { s.key = now.key; s.lost = now.lost }
        else {
          s.el.pause()
          this.#live = 1 - this.#live
          s = this.live
          this.#load(s, now, want)
        }
      }
      const off = s.el.currentTime - want
      if (!playing) {
        s.el.pause()
        if (Math.abs(off) > 0.01 && !s.el.seeking) s.el.currentTime = want
      } else {
        if (Math.abs(off) > 0.25 && !s.el.seeking) s.el.currentTime = want
        // Too small to notice, and it never lets picture and sound drift apart.
        s.el.playbackRate = Math.abs(off) < 0.012 ? 1 : 1 - Math.max(-0.06, Math.min(0.06, off))
        if (s.el.paused) s.el.play().catch(() => {})
      }
      s.gain?.gain.setTargetAtTime(10 ** (now.gain / 20), s.gain.context.currentTime, 0.01)
    }
    const other = this.slots[1 - this.#live]
    other.el.pause()
    if (soon && soon.at - t < 8 && (other.key !== soon.key || other.url !== soon.url)) this.#load(other, soon, soon.start)
    return !now || (this.live.el.readyState >= 2 && !this.live.el.seeking)
  }
  empty() { for (const s of this.slots) { s.el.pause(); s.url = s.key = ''; s.el.removeAttribute('src'); s.el.load() } }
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
  constructor(public edit: Edit, box: () => HTMLElement | undefined) {
    this.picture = new Deck(() => {
      const v = document.createElement('video')
      v.muted = true
      v.playsInline = true
      v.addEventListener('loadedmetadata', () => { if (!v.videoWidth) this.#dark(v) })
      box()?.append(v)
      return v
    })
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
    for (const slot of s.deck.slots) { slot.gain = new GainNode(ctx); ctx.createMediaElementSource(slot.el).connect(slot.gain).connect(s.gain) }
  }

  /** Puts everything at the marker. Runs by itself when something changes while paused, and on every frame while playing. */
  sync(playing = this.edit.playing) {
    const e = this.edit, t = Math.min(e.now, Math.max(0, e.length - 1e-3))
    let ready = true
    if (e.kind === 'video') {
      const parts = e.clips.flatMap((c, i): Part[] => {
        const s = e.source(c.path)
        return s?.plays && s.url ? [{ key: String(c.id), url: s.url, at: e.starts[i], start: c.start, end: c.end, gain: 0, lost: () => (s.plays = false) }] : []
      })
      ready = this.picture.tick(parts, t, playing)
      for (const s of this.picture.slots) s.el.style.opacity = s === this.picture.live && s.key ? '1' : '0'
    }
    const seen = new Set<string>()
    for (const track of e.tracks) {
      seen.add(track.key)
      let s = this.#strips.get(track.key)
      if (!s) {
        s = { deck: new Deck(() => { const a = new Audio(); a.crossOrigin = 'anonymous'; return a }), gain: null, duck: null, meter: null }
        this.#strips.set(track.key, s)
        this.#join(s)
      }
      const parts = track.row.mute ? [] : track.pieces.flatMap((p): Part[] => {
        const url = p.source?.urls[`${p.track} ${p.keep}`]
        return url ? [{ key: p.key, url, at: p.at, start: p.start, end: p.end, gain: p.gain, lost: () => p.source.retry(p.track) }] : []
      })
      ready = s.deck.tick(parts, t, playing) && ready
    }
    for (const [key, s] of this.#strips) if (!seen.has(key)) { s.deck.empty(); s.gain?.disconnect(); this.#strips.delete(key) }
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
    const heard: Record<string, number> = {}
    const wave = new Float32Array(1024)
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
  play() {
    const e = this.edit
    if (e.empty) return
    this.#wire()
    this.#ctx!.resume()
    if (e.now >= e.length - 0.05) e.now = 0
    e.playing = true
    this.#before = performance.now()
    this.#waiting = 0
    cancelAnimationFrame(this.#frame)
    const step = (at: number) => {
      if (!e.playing || this.#gone) return
      const ready = this.sync(true)
      const passed = Math.min(0.1, (at - this.#before) / 1000)
      this.#before = at
      // The clock waits for what's loading, but not for ever: one broken file shouldn't stop the rest.
      this.#waiting = ready ? 0 : this.#waiting + passed
      if (ready || this.#waiting > 2) e.now = Math.min(e.length, e.now + Math.max(0, passed))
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
    for (const s of this.#strips.values()) s.deck.empty()
    this.#ctx?.close()
  }
}
export type { Piece }
