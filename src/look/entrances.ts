// How a style comes in when it's chosen: the outline of what can be seen of it so far, from nothing to all of it. A look spreads out from where it was picked,
// and a world arrives in a way of its own. Each step is a list of points, and the browser moves them from one step to the next in straight lines.
import type { LookId } from './looks'

export type Entrance = { /** The outline at each step, as a CSS clip-path. */ steps: string[]; ms: number; easing: string }
type Room = { /** Where it was picked. */ x: number; y: number; /** The size of the window. */ w: number; h: number }
type Comes = (r: Room) => Entrance

const TAU = Math.PI * 2, SMOOTH = 'cubic-bezier(0.35, 0, 0.25, 1)', SETTLE = 'cubic-bezier(0.3, 0.1, 0.15, 1)'
const shape = (p: [x: number, y: number][]) => `polygon(${p.map(([x, y]) => `${x.toFixed(1)}px ${y.toFixed(1)}px`).join(',')})`
/** How far it is from a point to the corner that's furthest away. */
const reach = ({ w, h }: Room, x: number, y: number) => Math.hypot(Math.max(x, w - x), Math.max(y, h - y))

/** Grows from where it was picked. `far` is how long it is in each direction, and `least` the shortest of those: that one has to reach the corner too. */
const grows = (points: number, least: number, far: (turn: number, i: number) => number, ms = 480): Comes => (r) => {
  const all = (size: number) => shape(Array.from({ length: points }, (_, i) => { const a = (i / points) * TAU - TAU / 4, d = size * far(i / points, i); return [r.x + Math.cos(a) * d, r.y + Math.sin(a) * d] }))
  return { steps: [all(0), all(reach(r, r.x, r.y) / least)], ms, easing: SMOOTH }
}
/** Comes up from the bottom, or down from the top, with an edge that's never still. `edge` says how high it is at a place, from -1 to 1. */
const fills = (from: 'below' | 'above', high: number, edge: (x: number, t: number) => number, ms = 620): Comes => ({ w, h }) => {
  const N = 96, T = 8, up = from === 'below'
  const steps = Array.from({ length: T + 1 }, (_, k) => {
    const t = k / T, y = (up ? 1 - t : t) * (h + 2 * high) - high
    return shape([...Array.from({ length: N + 1 }, (_, i): [number, number] => [(i / N) * w, y + high * edge(i / N, t)]), [w, up ? h : 0], [0, up ? h : 0]])
  })
  return { steps, ms, easing: SETTLE }
}
/** A page turned over from the right: its edge leans, and stands up straight by the time it lies flat. */
const turns: Comes = ({ w, h }) => ({ steps: [[1, 1], [0.52, 0.72], [0.12, 0.3], [0, 0]].map(([top, foot]) => shape([[w * top, 0], [w, 0], [w, h], [w * foot, h]])), ms: 520, easing: SETTLE })
/** Doors that open in the middle. */
const opens: Comes = () => ({ steps: ['inset(0 50%)', 'inset(0 47%)', 'inset(0 0%)'], ms: 560, easing: 'cubic-bezier(0.5, 0, 0.15, 1)' })
/** A fan, unfolded from the bottom. */
const fans: Comes = (r) => {
  const { w, h } = r, far = reach(r, w / 2, h) * 1.08, N = 24
  const open = (t: number) => shape([[w / 2, h], ...Array.from({ length: N + 1 }, (_, i): [number, number] => { const a = -TAU / 4 + (i / N - 0.5) * (TAU / 2) * t; return [w / 2 + Math.cos(a) * far, h + Math.sin(a) * far] })])
  return { steps: [0, 0.14, 0.28, 0.42, 0.56, 0.7, 0.85, 1].map(open), ms: 560, easing: SETTLE }
}
/** From the middle, like an eclipse that's ending. */
const dawns: Comes = (r) => ({ steps: [`circle(0 at 50% 50%)`, `circle(${reach(r, r.w / 2, r.h / 2).toFixed()}px at 50% 50%)`], ms: 520, easing: SMOOTH })
/** Line by line, the way such a screen is redrawn. */
const redraws: Comes = () => ({ steps: ['inset(0 0 100%)', 'inset(0 0 0%)'], ms: 420, easing: 'steps(8)' })
const spreads = (easing = SMOOTH): Comes => (r) => ({ steps: [`circle(0 at ${r.x}px ${r.y}px)`, `circle(${reach(r, r.x, r.y).toFixed()}px at ${r.x}px ${r.y}px)`], ms: 380, easing })

/** Two swells of different lengths, moving against each other. */
const sea = (x: number, t: number) => 0.62 * Math.sin(TAU * (1.5 * x + 0.9 * t)) + 0.38 * Math.sin(TAU * (3.1 * x - 1.3 * t))
/** Tongues of fire: each with a point at its tip, some long and some short, licking from side to side. */
const flames = (x: number, t: number) => 1 - 2 * (1 - Math.abs(Math.sin(TAU * (4 * x + 0.07 * Math.sin(TAU * (t + 1.3 * x))))) ** 0.55) * (0.58 + 0.42 * Math.sin(TAU * (2.3 * x - 0.6 * t)))
/** Folds of a curtain. */
const folds = (x: number, t: number) => 0.7 * Math.sin(TAU * (2 * x + 0.35 * t)) + 0.3 * Math.sin(TAU * (5 * x - 0.5 * t))

const COMES: Partial<Record<LookId, Comes>> = {
  pixel: spreads('steps(9)'),
  // Five petals, each with the small notch at its tip that a cherry blossom has.
  sakura: grows(120, 0.5, (turn) => { const p = Math.abs(((turn * 5) % 1) - 0.5) * 2; return 0.5 + 0.5 * Math.sin((1 - p) * (Math.PI / 2) * 1.25) ** 0.8 - 0.12 * Math.max(0, 1 - p * 6) }),
  ocean: fills('below', 46, sea),
  parchment: turns,
  // A lozenge, the shape small panes are cut in.
  stained: grows(4, 0.5, (_, i) => (i % 2 ? 0.72 : 1)),
  atlas: dawns,
  comic: grows(28, 0.66, (_, i) => (i % 2 ? 0.66 : 0.9 + 0.1 * ((i / 2) % 2)), 420),
  metro: opens,
  deco: fans,
  campfire: fills('below', 84, flames),
  polar: fills('above', 54, folds, 680),
  eink: redraws,
  decord: (r) => ({ steps: [`circle(0 at ${r.x}px ${r.y}px)`, `circle(${reach(r, r.x, r.y).toFixed()}px at ${r.x}px ${r.y}px)`], ms: 340, easing: 'cubic-bezier(0.2, 0.9, 0.25, 1)' }),
}
export const comesIn = (look: LookId, room: Room): Entrance => (COMES[look] ?? spreads())(room)
