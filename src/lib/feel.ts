// What makes Decant feel like something you handle: liquid that sloshes, colours that spread, and quiet clicks.
import { flushSync } from 'svelte'
import { settings } from './settings.svelte'

export const still = () => document.documentElement.hasAttribute('data-still')

// ---- liquid with weight. One damped spring tilts the liquid in everything on screen, so it all moves as one.
let angle = 0
let speed = 0
let frame = 0
let last = 0
/** Knocks the liquid sideways. The number is roughly how many pixels its container moved. */
export function knock(px: number) {
  if (still() || document.hidden) return
  speed -= Math.max(-40, Math.min(40, px)) * 4.5
  if (!frame) { last = performance.now(); frame = requestAnimationFrame(swing) }
}
function swing(now: number) {
  // Small fixed steps, so it behaves the same on any screen.
  for (let left = Math.min(0.05, (now - last) / 1000); left > 0; left -= 0.004) {
    const t = Math.min(left, 0.004)
    speed += (-110 * angle - 3.6 * speed) * t
    angle += speed * t
  }
  last = now
  angle = Math.max(-15, Math.min(15, angle))
  const rest = Math.abs(angle) < 0.08 && Math.abs(speed) < 1.5
  if (rest) angle = speed = 0
  // A screenful is about 40 jars. Any more are scrolled out of sight.
  for (const el of [...document.querySelectorAll<SVGElement>('.liquid')].slice(0, 60)) el.style.rotate = rest ? '' : `${angle.toFixed(2)}deg`
  frame = rest ? 0 : requestAnimationFrame(swing)
}

// ---- a new look pours out from wherever it was picked
let at = { x: 0, y: 0 }
addEventListener('pointerdown', (e) => (at = { x: e.clientX, y: e.clientY }), true)
addEventListener('keydown', () => { const b = document.activeElement?.getBoundingClientRect(); if (b) at = { x: b.x + b.width / 2, y: b.y + b.height / 2 } }, true)
let pouring: ViewTransition | null = null
// The browser gives the page no clicks while it's spreading. So a press ends it at once, and the click is passed on to what was under it.
let missed = false
addEventListener('pointerdown', () => { missed = !!pouring; pouring?.skipTransition() }, true)
addEventListener('click', (e) => {
  if (!missed || !e.isTrusted) return
  missed = false
  if (e.target !== document.documentElement) return
  requestAnimationFrame(() => document.elementFromPoint(e.clientX, e.clientY)?.closest<HTMLElement>('button, label, a, input, select')?.click())
}, true)
export function spread(change: () => void) {
  if (still()) return change()
  pouring?.skipTransition()
  const { x, y } = at
  const t = (pouring = document.startViewTransition(() => { change(); flushSync() }))
  const far = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y))
  t.ready.then(() => document.documentElement.animate({ clipPath: [`circle(0 at ${x}px ${y}px)`, `circle(${far}px at ${x}px ${y}px)`] },
    { duration: 380, easing: 'cubic-bezier(0.35, 0, 0.25, 1)', pseudoElement: '::view-transition-new(root)' })).catch(() => {})
  t.finished.catch(() => {}).finally(() => { if (pouring === t) pouring = null })
}

// ---- sounds, made here rather than played from files. Off unless switched on in Settings.
let ctx: AudioContext | null = null
function tone(from: number, to: number, long: number, loud: number, wait = 0) {
  const t = ctx!.currentTime + wait
  const o = ctx!.createOscillator()
  const g = ctx!.createGain()
  o.frequency.setValueAtTime(from, t)
  o.frequency.exponentialRampToValueAtTime(to, t + long)
  g.gain.setValueAtTime(0.0001, t)
  g.gain.exponentialRampToValueAtTime(loud, t + 0.004)
  g.gain.exponentialRampToValueAtTime(0.0001, t + long)
  o.connect(g).connect(ctx!.destination)
  o.start(t); o.stop(t + long)
}
function tap(loud: number, pitch: number) {
  const n = Math.round(ctx!.sampleRate * 0.012)
  const b = ctx!.createBuffer(1, n, ctx!.sampleRate)
  const d = b.getChannelData(0)
  for (let i = 0; i < n; i++) d[i] = (Math.random() * 2 - 1) * (1 - i / n) ** 3
  const s = new AudioBufferSourceNode(ctx!, { buffer: b })
  s.connect(new BiquadFilterNode(ctx!, { type: 'bandpass', frequency: pitch, Q: 0.9 })).connect(new GainNode(ctx!, { gain: loud })).connect(ctx!.destination)
  s.start()
}
const SOUNDS = {
  down: () => { tap(0.16, 1700); tone(150, 85, 0.05, 0.05) },
  up: () => tap(0.07, 2900),
  /** A drop landing in a full jar. */
  done: () => { tone(330, 780, 0.09, 0.055); tone(520, 1180, 0.08, 0.04, 0.1) },
  bad: () => { tone(190, 130, 0.16, 0.06) },
}
export function sound(which: keyof typeof SOUNDS) {
  if (!settings.sounds) return
  ctx ??= new AudioContext({ latencyHint: 'interactive' })
  if (ctx.state === 'suspended') ctx.resume()
  SOUNDS[which]()
}
const KEYS = 'button, select, option, summary, label:has(input[type=radio], input[type=checkbox]), input[type=checkbox]'
const key = (e: Event) => { const k = (e.target as Element).closest?.<HTMLButtonElement>(KEYS); return !!k && !k.disabled && !k.querySelector('input:disabled') }
addEventListener('pointerdown', (e) => { if (e.button === 0 && key(e)) sound('down') }, true)
addEventListener('pointerup', (e) => { if (e.button === 0 && key(e)) sound('up') }, true)
