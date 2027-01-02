// How a look sounds: fourteen short recipes, made into sound here instead of being played from files.
// Every look follows the same grammar, so nobody has to learn a new one: on, start, add, undo and done rise, off, stop and delete fall, and error is
// two low notes. Loudness is measured and set after rendering, so a new recipe can't come out louder than its neighbours.
// The numbers, where they come from and how they're checked: docs/PACKS.md and tests/sounds.test.ts.

export const CUES = ['press', 'release', 'type', 'select', 'on', 'off', 'add', 'delete', 'undo', 'done', 'error', 'start', 'stop', 'clip'] as const
export type Cue = (typeof CUES)[number]
export type Shape = {
  /** When it starts, in ms. */ at?: number
  /** Attack and hold, in ms. */ a?: number; h?: number
  /** Glides to this many Hz, over `gl` ms. */ to?: number; gl?: number
  /** How narrow a band of noise is, and where a low-pass cuts it off. */ q?: number; lp?: number
  /** Noise made of this many tiny impacts a second, like a pencil on paper. */ grain?: number
  /** Falls in a straight line in 16 steps, as old game chips did. */ steps?: boolean
}
/** Source, Hz, gain against the others in the same sound, and how many ms it takes to die away. p25 and p50 are pulse waves. */
export type Note = [wave: 'sine' | 'triangle' | 'p25' | 'p50' | 'noise', hz: number, gain: number, fall: number, shape?: Shape]
/** An empty list is silence. */
export type Voice = Record<Cue, Note[]>

// ---- for writing recipes
type Part = Note | Note[]
const one = (p: Part): p is Note => typeof p[0] === 'string'
export const all = (...parts: Part[]): Note[] => parts.flatMap((p) => (one(p) ? [p] : p))
/** The same, later. */
export const at = (ms: number, ...parts: Part[]): Note[] => all(...parts).map(([w, f, g, d, o]) => [w, f, g, d, { ...o, at: (o?.at ?? 0) + ms }])
/** What struck things are made of: each partial's ratio to the note, and its gain. Higher ones die away sooner, and how fast is what says "glass" or "wood". */
export type Body = readonly (readonly [ratio: number, gain: number])[]
export const WINE_GLASS: Body = [[1, 1], [2.32, 0.2], [4.25, 0.05]]
export const PLATE: Body = [[1, 1], [1.47, 0.55], [2.09, 0.35], [2.56, 0.2]] // a wooden plate
export const BAR: Body = [[1, 1], [3.93, 0.16], [9.54, 0.03]] // tuned, like a marimba's
export const POT: Body = [[1, 1], [2.572, 0.22], [4.644, 0.06]] // an untuned bar, close enough to fired clay
export const hit = (body: Body, f: number, g: number, d: number, o?: Shape): Note[] => body.map(([r, k]) => ['sine', f * r, g * k, d / r, o])

// ---- levels
/** Where each sound's loudest moment ends up: A-weighted over 125 ms, in dB below full scale. Windows' own clicks measure -42, its alerts -24 to -31. */
export const LEVEL: Record<Cue, number> = { press: -42, release: -47, type: -45, select: -44, on: -40, off: -40, add: -38, delete: -38, undo: -38, done: -34, error: -34, start: -34, stop: -34, clip: -31 }
/** The ones heard over and over come in slightly different versions, or they wear people out. */
const VERSIONS: Partial<Record<Cue, number>> = { press: 4, release: 4, type: 4, select: 3, on: 2, off: 2 }
const CENTS = [0, -30, 25, -14]
const PEAK = 0.3 // -10.5 dB
export const RATE = 48000

type Bank = { noise: Map<number, AudioBuffer>; pulse: Map<string, PeriodicWave> }
/** The same noise on every PC. */
function random(seed: number) {
  return () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296 }
}
function noise(ac: BaseAudioContext, grain: number) {
  const b = ac.createBuffer(1, RATE, RATE), x = b.getChannelData(0), r = random(7)
  if (grain) for (let n = grain; n--;) x[(r() * RATE) | 0] += (r() < 0.5 ? -1 : 1) * Math.sqrt(RATE / (3 * grain))
  else for (let i = 0; i < RATE; i++) x[i] = r() * 2 - 1
  return b
}
function pulse(ac: BaseAudioContext, duty: number) {
  const n = 25, re = new Float32Array(n), im = new Float32Array(n)
  for (let k = 1; k < n; k++) {
    const g = Math.sin((Math.PI * k) / n) / ((Math.PI * k) / n) / (Math.PI * k), w = 2 * Math.PI * k * duty // the first factor rounds the corners
    re[k] = g * Math.sin(w); im[k] = g * (1 - Math.cos(w))
  }
  return ac.createPeriodicWave(re, im)
}
function play(ac: OfflineAudioContext, bank: Bank, [w, f, g, d, o = {}]: Note, t: number, k: number) {
  const tune = 2 ** (CENTS[k] / 1200), a = (o.a ?? 2) / 1000, h = (o.h ?? 0) / 1000, fall = d / 1000
  t += (o.at ?? 0) / 1000
  if (w === 'noise') g *= 150 * Math.sqrt((o.q ?? 1) / f) // so a gain means the same for noise as for a tone
  const env = ac.createGain(), end = t + a + h
  env.gain.value = 0 // it's 1 until its first event, which would let a click through
  env.gain.setValueAtTime(0, t)
  env.gain.linearRampToValueAtTime(g, t + a)
  if (o.steps) for (let i = 0, n = Math.round(fall * 240); i <= n; i++) env.gain.setValueAtTime((g * Math.round(15 * (1 - i / n))) / 15, end + i / 240)
  else env.gain.setTargetAtTime(0, end, fall / 6.91) // 60 dB down after `fall`
  const filter = (type: BiquadFilterType, hz: number, q: number) => { const n = ac.createBiquadFilter(); n.type = type; n.frequency.value = hz; n.Q.value = q; return n }
  if (o.lp) env.connect(filter('lowpass', o.lp, -3)).connect(ac.destination) // a low-pass's Q is in dB: -3 is flat
  else env.connect(ac.destination)
  let src: AudioScheduledSourceNode, hz: AudioParam
  if (w === 'noise') {
    const s = ac.createBufferSource(), grain = o.grain ?? 0
    if (!bank.noise.has(grain)) bank.noise.set(grain, noise(ac, grain))
    s.buffer = bank.noise.get(grain)!
    const band = filter('bandpass', f, o.q ?? 1)
    hz = band.frequency
    s.connect(band).connect(env)
    s.start(t, (k * 0.11 + f * 0.00037) % 0.5) // every version reads another piece of the noise
    src = s
  } else {
    const s = ac.createOscillator()
    hz = s.frequency
    if (w === 'p25' || w === 'p50') { if (!bank.pulse.has(w)) bank.pulse.set(w, pulse(ac, w === 'p25' ? 0.25 : 0.5)); s.setPeriodicWave(bank.pulse.get(w)!) } else s.type = w
    s.connect(env); s.start(t)
    src = s
  }
  src.stop(end + fall * 1.15)
  hz.setValueAtTime(f * tune, t)
  if (o.to) hz.exponentialRampToValueAtTime(o.to * tune, t + a + (o.gl ?? d / 2) / 1000)
}

// A-weighting at 48 kHz, as three filters: b0, b1, b2, a1, a2.
const A = [[0.99730904, -1.9946181, 0.99730904, -1.9946145, 0.99462171], [0.94725757, -1.8945151, 0.94725757, -1.8938705, 0.89515977], [0.19701204, 0.39402408, 0.19701204, -0.22455846, 0.012606625]]
/** How loud the loudest moment of a sound is to people, in dB below full scale. */
export function loudness(x: ArrayLike<number>) {
  const s = A.map(() => [0, 0, 0, 0]), c = 1 - Math.exp(-1 / (RATE * 0.125))
  let level = 0, max = 0
  for (let i = 0; i < x.length; i++) {
    let v = x[i] * 1.2588819
    for (let n = 0; n < 3; n++) { const [b0, b1, b2, a1, a2] = A[n], z = s[n], y = b0 * v + b1 * z[0] + b2 * z[1] - a1 * z[2] - a2 * z[3]; z[1] = z[0]; z[0] = v; z[3] = z[2]; z[2] = y; v = y }
    level += (v * v - level) * c
    if (level > max) max = level
  }
  return 10 * Math.log10(max + 1e-20)
}

export type Cut = { at: number; dur: number; gain: number }
export type Rendered = { buffer: AudioBuffer; cuts: Partial<Record<Cue, Cut[]>> }
/** Plays a whole voice once into a single buffer, end to end, and works out how loud to play each piece. About 1 MB. */
export async function render(voice: Voice, Offline: new (channels: number, length: number, rate: number) => OfflineAudioContext = OfflineAudioContext): Promise<Rendered> {
  const slots: { cue: Cue; k: number; at: number; dur: number }[] = []
  let t = 0.02
  for (const cue of CUES) if (voice[cue].length) for (let k = 0; k < (VERSIONS[cue] ?? 1); k++) {
    const dur = Math.max(...voice[cue].map(([, , , d, o = {}]) => (o.at ?? 0) + (o.a ?? 2) + (o.h ?? 0) + d * 1.15)) / 1000 + 0.01
    slots.push({ cue, k, at: t, dur }); t += dur + 0.03
  }
  const ac = new Offline(1, Math.ceil(t * RATE), RATE), bank: Bank = { noise: new Map(), pulse: new Map() }
  for (const s of slots) for (const n of voice[s.cue]) play(ac, bank, n, s.at, s.k)
  const buffer = await ac.startRendering(), x = buffer.getChannelData(0), cuts: Rendered['cuts'] = {}
  for (const { cue, at, dur } of slots) {
    const cut = x.subarray(Math.round(at * RATE), Math.round((at + dur) * RATE))
    let peak = 0
    for (const v of cut) peak = Math.max(peak, Math.abs(v))
    ;(cuts[cue] ??= []).push({ at, dur, gain: peak > 1e-9 ? Math.min(10 ** ((LEVEL[cue] - loudness(cut)) / 20), PEAK / peak) : 0 })
  }
  return { buffer, cuts }
}
