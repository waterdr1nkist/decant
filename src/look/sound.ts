// Plays the sounds of whichever look is worn. Off until someone switches them on.
// Nothing on screen ever waits for a sound, and no sound is ever the only sign that something happened.
import { pack, settings } from '../lib/settings.svelte'
import { ALL, type LookId } from './looks'
import { render, type Cue, type Rendered, type Voice } from './voice'

/** ms before the same sound may play again. Forty files finishing together make one sound. */
const GAP: Partial<Record<Cue, number>> = { type: 25, select: 60, add: 300, done: 1500, error: 1500 }
const CLICKS = new Set<Cue>(['press', 'release', 'type', 'select', 'on', 'off'])
let ctx: AudioContext | undefined, out: GainNode
let sleep: ReturnType<typeof setTimeout>, playing = 0, hushed = 0, where = 0.5, said = false
const last: Partial<Record<Cue, number>> = {}, used: Partial<Record<Cue, number>> = {}
const made = new Map<Voice, Promise<Rendered>>()
const rendered = (v: Voice) => { let r = made.get(v); if (!r) { made.set(v, (r = render(v))); r.catch(() => made.delete(v)) } return r }

/** A style pack's own sounds, with its look's for the ones it leaves out. The same one each time, so it's only rendered once. */
const mixed = new WeakMap<object, Voice>()
function worn(): Voice {
  const p = pack(), base = ALL[settings.look].voice
  if (!p || !Object.keys(p.voice).length) return base
  let v = mixed.get(p.voice)
  if (!v) mixed.set(p.voice, (v = { ...base, ...p.voice }))
  return v
}
let ready: { voice: Voice; r: Rendered } | null = null
/** Makes the sounds of the look that's worn, if they're going to be needed. Called whenever either changes. */
export async function tune() {
  const voice = worn()
  if (!settings.sounds) { ready = null; return }
  if (ready?.voice === voice) return
  const r = await rendered(voice).catch(() => null)
  if (r && settings.sounds && worn() === voice) ready = { voice, r }
}
/** Opens the sound card a little before it's needed, and lets it go again after a while. */
function wake() {
  if (!ctx) { ctx = new AudioContext({ latencyHint: 'interactive' }); out = new GainNode(ctx); out.connect(ctx.destination) }
  if (ctx.state === 'suspended') ctx.resume()
  clearTimeout(sleep)
  sleep = setTimeout(() => ctx!.suspend(), 8000)
}
function emit(r: Rendered, cue: Cue, since = Infinity, pitch = 1) {
  const list = r.cuts[cue]
  if (!list) return
  wake()
  const often = CLICKS.has(cue)
  out.gain.value = 2 * (settings.volume / 100) ** 2 // 70% is the level they're made for
  let n = Math.floor(Math.random() * list.length) // never the same one twice running
  if (n === used[cue]) n = (n + 1) % list.length
  used[cue] = n
  const s = list[n], rush = often ? Math.min(1, 0.5 + since / 500) : 1 // softer when clicking fast
  const src = new AudioBufferSourceNode(ctx!, { buffer: r.buffer, playbackRate: pitch * (often ? 0.99 + Math.random() * 0.02 : 1) })
  src.connect(new GainNode(ctx!, { gain: s.gain * rush * Math.SQRT2 })) // a panner takes 3 dB off the middle
    .connect(new StereoPannerNode(ctx!, { pan: often ? (where - 0.5) * 0.4 : 0 })).connect(out)
  playing++
  src.onended = () => playing--
  src.start(0, s.at, s.dur)
}
export function sound(cue: Cue, pitch = 1) {
  said = true
  const often = CLICKS.has(cue)
  if (!ready || hushed || !settings.sounds || !settings.volume || (often && playing >= (cue === 'type' ? 8 : 4))) return
  const now = performance.now(), since = now - (last[cue] ?? -1e9)
  if (since < (GAP[cue] ?? 40)) return
  last[cue] = now
  emit(ready.r, cue, since, pitch)
}
/** A clip was saved. It has a switch of its own, since in a game it may be the only thing that gets through. */
export async function captured() {
  if (!settings.clipSound || !settings.volume) return
  emit(await rendered(worn()), 'clip')
}
let preview = 0
let previewTimers: ReturnType<typeof setTimeout>[] = []
/** For Settings: a taste of a look's sounds, or of what's in use. */
export async function audition(id?: LookId) {
  const run = ++preview
  previewTimers.forEach(clearTimeout)
  previewTimers = []
  const r = await rendered(id ? ALL[id].voice : worn())
  if (run !== preview) return
  previewTimers = ([['press', 0], ['release', 110], ['type', 260], ['type', 345], ['type', 455], ['done', 640]] as const).map(([c, t]) => setTimeout(() => { if (run === preview) emit(r, c) }, t))
}
/** No sounds while this is held, for recordings that would catch them. Gives back the way to let go. */
export function hush() { hushed++; return () => { hushed-- } }

// ---- clicks. Down is a press. Up is a release, or whatever came of it if that has a sound of its own, never both.
const KEYS = 'button, select, option, summary, label:has(input[type=radio], input[type=checkbox]), input[type=checkbox]'
const key = (e: Event) => { const k = (e.target as Element | null)?.closest?.<HTMLButtonElement>(KEYS); return !!k && !k.disabled && !k.querySelector('input:disabled') }
const lift = () => { said = false; setTimeout(() => { if (!said) sound('release') }) }
addEventListener('pointerdown', (e) => { where = e.clientX / innerWidth; if (e.button === 0 && key(e)) sound('press') }, true)
addEventListener('pointerup', (e) => { if (e.button === 0 && key(e)) lift() }, true)
addEventListener('keydown', (e) => { if (!e.repeat && (e.key === 'Enter' || e.key === ' ') && key(e)) sound('press') }, true)
addEventListener('keyup', (e) => { if (e.key === ' ' && key(e)) lift() }, true)
// Typing. Only keys that write or take away something, and the wide ones sound a little deeper, as they do on a keyboard.
const writes = (e: Event) => { const t = e.target as HTMLElement | null; return !!t && (t.isContentEditable || t.tagName === 'TEXTAREA' || (t.tagName === 'INPUT' && !/^(checkbox|radio|range|button|submit|color)$/.test((t as HTMLInputElement).type))) }
addEventListener('keydown', (e) => {
  if (!settings.typing || e.repeat || e.ctrlKey || e.metaKey || (e.key.length > 1 && !/^(Backspace|Delete|Enter)$/.test(e.key)) || !writes(e)) return
  sound('type', e.key.length > 1 || e.key === ' ' ? 0.88 : 1)
}, true)
addEventListener('change', (e) => {
  const t = e.target as HTMLInputElement
  if (t.type === 'checkbox') sound(t.checked ? 'on' : 'off')
  else if (t.type === 'radio' || t.tagName === 'SELECT') sound('select')
}, true)
