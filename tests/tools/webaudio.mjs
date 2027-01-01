// A small stand-in for the parts of Web Audio that src/look/voice.ts uses, written from the maths in the W3C spec (automation curves, biquad
// coefficients, normalised periodic waves), so sounds can be measured in Node without a browser. One channel. Each node only works out the
// stretch where it isn't silent.

class Param {
  constructor(v) { this.value = v; this.events = [] }
  setValueAtTime(v, t) { this.events.push({ k: 'set', v, t }); return this }
  linearRampToValueAtTime(v, t) { this.events.push({ k: 'lin', v, t }); return this }
  exponentialRampToValueAtTime(v, t) { this.events.push({ k: 'exp', v, t }); return this }
  setTargetAtTime(v, t, tau) { this.events.push({ k: 'tgt', v, t, tau }); return this }
  /** Its value at every sample from `from` to `to`. */
  curve(from, to, fs) {
    const out = new Float64Array(to - from)
    if (!this.events.length) return out.fill(this.value)
    const ev = [...this.events].sort((a, b) => a.t - b.t), reach = (e, t) => e.v + (e.from - e.v) * Math.exp(-(t - e.t) / e.tau)
    let i = -1, v0 = this.value, t0 = 0
    for (let s = from; s < to; s++) {
      const t = s / fs
      while (i + 1 < ev.length && ev[i + 1].t <= t + 1e-12) {
        const was = ev[i], e = ev[++i], before = was?.k === 'tgt' ? reach(was, e.t) : v0
        if (e.k === 'tgt') e.from = v0 = before; else v0 = e.v
        t0 = e.t
      }
      const now = ev[i], next = ev[i + 1]
      out[s - from] = now?.k === 'tgt' ? reach(now, t) : next?.k === 'lin' ? v0 + ((next.v - v0) * (t - t0)) / (next.t - t0) : next?.k === 'exp' ? v0 * (next.v / v0) ** ((t - t0) / (next.t - t0)) : v0
    }
    return out
  }
}

class Node_ {
  constructor(ctx) { this.ctx = ctx; this.inputs = [] }
  connect(n) { n.inputs.push(this); return n }
  /** Everything coming in, added up, and how long it goes on ringing afterwards. */
  sum(tail = 0) {
    const all = this.inputs.map((i) => i.out()), from = Math.min(...all.map((a) => a.from)), to = Math.min(this.ctx.length, Math.max(...all.map((a) => a.to)) + tail)
    const x = new Float64Array(to - from)
    for (const a of all) for (let s = 0; s < a.x.length; s++) x[a.from - from + s] += a.x[s]
    return { from, to, x }
  }
  out() { return (this.memo ??= this.process()) }
  process() { return this.sum() }
  span(a, b) { return [Math.max(0, Math.ceil(a * this.ctx.sampleRate - 1e-6)), Math.min(this.ctx.length, Math.ceil(b * this.ctx.sampleRate - 1e-6))] }
}
// The built-in triangle: 8 sin(kπ/2) / (kπ)², which peaks at 1.
const TRIANGLE = Array.from({ length: 32 }, (_, i) => { const k = 2 * i + 1; return [k, (8 * Math.sin((k * Math.PI) / 2)) / (k * Math.PI) ** 2] })
class Osc extends Node_ {
  type = 'sine'; t0 = 0; t1 = Infinity
  constructor(ctx) { super(ctx); this.frequency = new Param(440) }
  setPeriodicWave(w) { this.wave = w }
  start(t = 0) { this.t0 = t } stop(t) { this.t1 = t }
  process() {
    const fs = this.ctx.sampleRate, [from, to] = this.span(this.t0, this.t1), f = this.frequency.curve(from, to, fs), x = new Float64Array(to - from)
    for (let s = 0, ph = 0; s < x.length; s++) {
      const w = 2 * Math.PI * ph
      let v = 0
      if (this.wave) { const { real, imag, scale } = this.wave; for (let k = 1; k < real.length && k * f[s] < fs / 2; k++) v += real[k] * Math.cos(k * w) + imag[k] * Math.sin(k * w); v *= scale }
      else if (this.type === 'triangle') for (const [k, b] of TRIANGLE) { if (k * f[s] >= fs / 2) break; v += b * Math.sin(k * w) }
      else v = Math.sin(w)
      x[s] = v; ph += f[s] / fs; ph -= Math.floor(ph)
    }
    return { from, to, x }
  }
}
class Gain extends Node_ {
  constructor(ctx) { super(ctx); this.gain = new Param(1) }
  process() { const { from, to, x } = this.sum(), g = this.gain.curve(from, to, this.ctx.sampleRate); return { from, to, x: x.map((v, i) => v * g[i]) } }
}
class Biquad extends Node_ {
  type = 'lowpass'
  constructor(ctx) { super(ctx); this.frequency = new Param(350); this.Q = new Param(1) }
  process() {
    const fs = this.ctx.sampleRate, { from, to, x } = this.sum(Math.round(fs * 0.05)), f = this.frequency.curve(from, to, fs), q = this.Q.value, o = new Float64Array(x.length)
    let x1 = 0, x2 = 0, y1 = 0, y2 = 0, was = -1, b0, b1, b2, a1, a2
    for (let s = 0; s < x.length; s++) {
      if (f[s] !== was) {
        was = f[s]
        const w = (2 * Math.PI * Math.min(was, fs / 2)) / fs, c = Math.cos(w), al = this.type === 'bandpass' ? Math.sin(w) / (2 * q) : Math.sin(w) / (2 * 10 ** (q / 20)), a0 = 1 + al // a low-pass's Q is in dB
        ;[b0, b1, b2] = (this.type === 'lowpass' ? [(1 - c) / 2, 1 - c, (1 - c) / 2] : [al, 0, -al]).map((v) => v / a0)
        a1 = (-2 * c) / a0; a2 = (1 - al) / a0
      }
      const y = b0 * x[s] + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2
      x2 = x1; x1 = x[s]; y2 = y1; y1 = y; o[s] = y
    }
    return { from, to, x: o }
  }
}
class Source extends Node_ {
  t0 = 0; off = 0; t1 = Infinity
  start(t = 0, off = 0) { this.t0 = t; this.off = off } stop(t) { this.t1 = t }
  process() {
    const b = this.buffer.getChannelData(0), fs = this.ctx.sampleRate, k = Math.round(this.off * fs), from = Math.round(this.t0 * fs), to = Math.min(this.ctx.length, from + b.length - k, Math.ceil(this.t1 * fs))
    return { from, to, x: Float64Array.from(b.subarray(k, k + to - from)) }
  }
}
class Buffer_ {
  constructor(length, sampleRate) { this.length = length; this.sampleRate = sampleRate; this.data = new Float32Array(length) }
  getChannelData() { return this.data }
}

export class OfflineAudioContext {
  constructor(_, length, sampleRate) { this.length = Math.ceil(length); this.sampleRate = sampleRate; this.destination = new Node_(this) }
  createOscillator() { return new Osc(this) }
  createGain() { return new Gain(this) }
  createBiquadFilter() { return new Biquad(this) }
  createBufferSource() { return new Source(this) }
  createBuffer(_, n, fs) { return new Buffer_(n, fs) }
  createPeriodicWave(real, imag) {
    let m = 0
    for (let n = 0; n < 4096; n++) { let v = 0; for (let k = 1; k < real.length; k++) { const w = (2 * Math.PI * k * n) / 4096; v += real[k] * Math.cos(w) + imag[k] * Math.sin(w) } m = Math.max(m, Math.abs(v)) }
    return { real, imag, scale: 1 / m }
  }
  async startRendering() { const b = new Buffer_(this.length, this.sampleRate), { from, x } = this.destination.sum(); b.data.set(x, from); return b }
}
