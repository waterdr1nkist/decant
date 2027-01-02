// What makes Decant feel like something you handle: liquid that sloshes, colours that spread, and quiet clicks.
import { flushSync } from 'svelte'
import { comesIn } from '../look/entrances'
import type { LookId } from '../look/looks'
import { settings } from './settings.svelte'

export const still = () => document.documentElement.hasAttribute('data-still')
/** Nothing that moves the whole window or never stops. */
export const lite = () => document.documentElement.hasAttribute('data-lite')

// ---- liquid with weight. One damped spring tilts the liquid in everything on screen, so it all moves as one.
let angle = 0
let speed = 0
let frame = 0
let last = 0
/** Knocks the liquid sideways. The number is roughly how many pixels its container moved. */
export function knock(px: number) {
  if (still() || lite() || document.hidden) return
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
addEventListener('pointercancel', () => (missed = false), true)
addEventListener('click', (e) => {
  if (!missed || !e.isTrusted) return
  missed = false
  if (e.target !== document.documentElement) return
  requestAnimationFrame(() => document.elementFromPoint(e.clientX, e.clientY)?.closest<HTMLElement>('button, label, a, input, select')?.click())
}, true)
/** Changes what the whole window looks like. `look` is the style that's coming, when that's what changes: each has its own way in. */
export function spread(change: () => void, look: LookId = 'glass') {
  missed = false
  if (still() || lite()) return change()
  pouring?.skipTransition()
  const { x, y } = at
  const t = (pouring = document.startViewTransition(() => { change(); flushSync() }))
  const { steps, ms, easing } = comesIn(look, { x, y, w: innerWidth, h: innerHeight })
  t.ready.then(() => document.documentElement.animate({ clipPath: steps }, { duration: ms, easing, pseudoElement: '::view-transition-new(root)' })).catch(() => {})
  t.finished.catch(() => {}).finally(() => { if (pouring === t) pouring = null })
}
