// Turns a theme (a grey, two pours and a frame) into every colour the app uses, in any of its four tones.
// Hue and strength are chosen by hand, in themes.ts. Lightness is worked out here, so that text can always be read and edges can
// always be seen, whatever the theme and whatever colour someone picks. The targets and where they come from: docs/DESIGN.md.
import { against, contrast, fit, hex, lch, most, veil, type Lch } from './colour.ts'

/** On screen these are Light, Ash, Dark and Onyx. The names here are older, and people have them saved. */
export type Tone = 'light' | 'slate' | 'dark' | 'oled'
/** How much colour the sidebar has. */
export type Frame = 'quiet' | 'tinted' | 'deep'
export type Theme = {
  /** What the greys lean towards, and how strongly: 0 is a true grey, .02 a clear lean, .035 as far as it should go. */
  grey: readonly [hue: number, strength: number]
  /** The liquid and everything that wears its colour: one for light rooms, one for dark. Bright with a dark label, or deep with a white one: nothing between L .57 and .74. */
  pour: readonly [light: Lch, dark: Lch]
  /** The sidebar: its hue, the hue of the light coming through it, and its strength. */
  frame: readonly [hue: number, light: number, strength: number]
}

type Role = 'bg' | 'sunk' | 'surface' | 'raised' | 'hover' | 'held' | 'line' | 'edge' | 'soft' | 'ink' | 'tint'
/** Lightness of each grey, and how much of the theme's strength it takes. Light comes from above: what's nearer is lighter. */
const GREYS: Record<Tone, Record<Role, readonly [l: number, k: number]>> = {
  light: { bg: [0.968, 0.34], sunk: [0.937, 0.5], surface: [0.995, 0.08], raised: [1, 0], hover: [0.955, 0.45], held: [0.92, 0.6], line: [0.88, 0.62], edge: [0.625, 1], soft: [0.46, 1], ink: [0.235, 0.8], tint: [0.94, 2] },
  slate: { bg: [0.325, 0.85], sunk: [0.287, 0.8], surface: [0.366, 0.9], raised: [0.405, 0.95], hover: [0.392, 0.95], held: [0.425, 1], line: [0.455, 1.1], edge: [0.668, 1.2], soft: [0.835, 0.7], ink: [0.96, 0.3], tint: [0.405, 2.5] },
  dark: { bg: [0.208, 0.5], sunk: [0.176, 0.5], surface: [0.25, 0.6], raised: [0.29, 0.7], hover: [0.284, 0.7], held: [0.314, 0.8], line: [0.348, 0.9], edge: [0.55, 1.2], soft: [0.785, 0.7], ink: [0.94, 0.3], tint: [0.285, 2.5] },
  oled: { bg: [0, 0], sunk: [0, 0], surface: [0.17, 0.5], raised: [0.215, 0.6], hover: [0.21, 0.6], held: [0.245, 0.7], line: [0.31, 0.9], edge: [0.512, 1.2], soft: [0.77, 0.65], ink: [0.905, 0.25], tint: [0.24, 2.3] },
}
/** Contrast aimed for on the page and on cards. The same WCAG number is harder to read in the dark, so dark tones aim higher. */
const AIM = {
  light: { ink: 12, soft: 5.5, word: 4.8, line: 3.1 },
  slate: { ink: 9, soft: 6, word: 5.5, line: 3.3 },
  dark: { ink: 12, soft: 8, word: 7, line: 4.2 },
  oled: { ink: 14, soft: 9, word: 7.5, line: 4.5 },
}
const STATUS = {
  light: { bad: [0.5, 0.19, 27], good: [0.46, 0.1, 165], warn: [0.53, 0.115, 68] },
  other: { bad: [0.74, 0.15, 25], good: [0.85, 0.13, 162], warn: [0.87, 0.14, 88] },
} as const
/** How far a status colour may turn before it stops meaning what it means. */
const TURN = { bad: [14, 32], good: [156, 178], warn: [62, 98] } as const

/** Lightness and strength of the sidebar. The strength is a share of the theme's own. */
const FRAME: Record<Tone, Record<Frame, readonly [l: number, k: number]>> = {
  light: { quiet: [0.94, 0], tinted: [0.908, 0.5], deep: [0.335, 1] },
  slate: { quiet: [0.277, 0], tinted: [0.27, 0.52], deep: [0.25, 1] },
  dark: { quiet: [0.165, 0], tinted: [0.222, 0.5], deep: [0.265, 1] },
  oled: { quiet: [0, 0], tinted: [0, 0], deep: [0.15, 0.6] },
}
/** A pale panel the size of a sidebar turns sugary long before a dark one does, pinks first. */
const MOST = { light: 0.036, other: 0.05 }
/** The ring round whatever the keyboard is on: the sidebar's hue, far from the page. */
const RING: Record<Tone, readonly [l: number, k: number]> = { light: [0.45, 1.36], slate: [0.87, 1.21], dark: [0.82, 1.36], oled: [0.82, 1.36] }

// Greys that lean warm look dirty sooner than greys that lean cool, so they get less.
const WARMTH = [[0, 0.85], [40, 0.65], [75, 0.6], [115, 0.6], [150, 0.75], [200, 1], [330, 1], [360, 0.85]]
const warmth = (h: number) => { const i = WARMTH.findIndex(([a]) => a >= h) || 1, [a, x] = WARMTH[i - 1], [b, y] = WARMTH[i]; return x + ((y - x) * (h - a)) / (b - a) }
// A colour that only gets darker turns muddy. Real pigments turn as they deepen: yellow towards orange, sky towards blue.
const BEND = [[0, 5], [27, 2], [50, -3], [78, -8.5], [100, -7.5], [125, -1], [145, 0], [180, 0], [235, 3], [260, 3], [290, 0], [325, 4], [360, 5]]
const bend = (h: number) => { const i = BEND.findIndex(([a]) => a >= h) || 1, [a, x] = BEND[i - 1], [b, y] = BEND[i]; return x + ((y - x) * (h - a)) / (b - a) }
/** The same paint, lighter or darker. */
export function shade([l, c, h]: Lch, to: number, strength = 1): Lch {
  const turn = bend(h) * Math.max(-2.5, Math.min(3, (l - to) * 10))
  return fit([to, c * strength, (h + turn + 360) % 360])
}

// Ash is a grey of its own, a hair cooler than neutral.
const ASH = [266, 0.011] as const
/** Two greys mixed the way light mixes: opposite ones cancel out. */
function lean([h, c]: readonly [number, number], [H, C]: readonly [number, number], t: number): [number, number] {
  const r = Math.PI / 180, a = c * (1 - t) * Math.cos(h * r) + C * t * Math.cos(H * r), b = c * (1 - t) * Math.sin(h * r) + C * t * Math.sin(H * r)
  return [((Math.atan2(b, a) / r) + 360) % 360, Math.hypot(a, b)]
}
const apart = (a: Lch, b: Lch) => {
  const p = ([l, c, h]: Lch) => [l, c * Math.cos((h * Math.PI) / 180), c * Math.sin((h * Math.PI) / 180)]
  const [x, y] = [p(a), p(b)]
  return Math.hypot(x[0] - y[0], x[1] - y[1], x[2] - y[2])
}

export type Palette = Record<
  | 'bg' | 'sunk' | 'surface' | 'raised' | 'hover' | 'held' | 'line' | 'edge' | 'soft' | 'ink'
  | 'pour' | 'on-pour' | 'pour-hover' | 'pour-held' | 'pour-line' | 'pour-ink' | 'pour-tint' | 'pour-deep' | 'pour-pale'
  | 'nav' | 'nav-light' | 'nav-hover' | 'nav-held' | 'nav-line' | 'nav-ink' | 'nav-soft'
  | 'bad' | 'bad-bg' | 'bad-fill' | 'on-bad' | 'good' | 'good-bg' | 'warn' | 'warn-bg' | 'warn-fill' | 'on-warn' | 'live' | 'focus'
  | 'shade-1' | 'shade-2' | 'shade-3', string>

/** What the stylesheets use, each as --its-name. */
export const WORN = ['bg', 'sunk', 'surface', 'line', 'edge', 'ink', 'soft', 'focus', 'pour', 'on-pour', 'pour-line', 'pour-ink', 'nav', 'nav-light', 'nav-hover', 'nav-held', 'nav-line', 'nav-ink', 'nav-soft', 'bad', 'bad-bg', 'good', 'warn', 'warn-bg'] as const satisfies (keyof Palette)[]

/** What a style pack can bring of its own. The rest is worked out to go with it, so it can be read on that too. */
export const OWN = ['bg', 'sunk', 'surface', 'line', 'edge', 'ink', 'soft', 'focus', 'nav', 'nav-light', 'nav-hover', 'nav-held', 'nav-line', 'nav-ink', 'nav-soft'] as const satisfies (keyof Palette)[]
export type Owned = Partial<Record<(typeof OWN)[number], string>>

export type Options = { /** A style pack's colours for this tone. */ own?: Owned | null; frame?: Frame; /** More contrast than most people need. */ more?: boolean; /** Someone's own accent, instead of the theme's. */ accent?: string | null }

/** A colour someone picked, moved only as far as it takes for a label to be readable on it. */
export function seed(accent: string, tone: Tone): Lch { return settle(lch(accent), tone) }
/** Bright with a dark label, or deep with a white one. In between, neither can be read. Slate can only carry bright ones. */
function settle([l, c, h]: Lch, tone: Tone): Lch {
  if (l >= 0.66 || tone === 'slate') return shade([l, c, h], Math.max(l, 0.76))
  // Deep: as light as a white label allows, and in the dark no deeper than that, or the button sinks into the page.
  const top = against(shade([l, c, h], Math.min(l, 0.57)), ['#ffffff'], 4.6)[0]
  return shade([l, c, h], tone === 'light' ? Math.min(l, top) : top)
}

export function palette(theme: Theme, tone: Tone, { frame = 'tinted', more = false, accent = null, own = null }: Options = {}): Palette {
  const [hue, strength] = tone === 'slate' ? lean(theme.grey, ASH, 0.65) : theme.grey
  const need = (n: number) => (more ? n * 1.3 : n), least = (n: number) => (more ? n * 1.4 : n)
  const grey = (r: Role): Lch => {
    const [l, k] = GREYS[tone][r]
    return [l, Math.min(strength * warmth(hue) * k, 0.96 * most(l, hue)), hue]
  }
  const aim = AIM[tone]
  const [bg, sunk, surface, raised, hover, held] = (['bg', 'sunk', 'surface', 'raised', 'hover', 'held'] as const).map((r) =>
    (r === 'bg' || r === 'sunk' || r === 'surface' ? own?.[r] : own?.[r === 'held' ? 'sunk' : 'surface']) ?? hex(grey(r)))
  const main = [bg, surface], all = [bg, sunk, surface, raised, hover, held]
  /** Readable everywhere, and better than that on the page and on cards. */
  const solve = (c: Lch, good: number, ok: number, extra: string[] = []) => against(against(c, main, need(good)), [...all, ...extra], least(ok))

  // ---- the pour
  const fill = accent ? seed(accent, tone) : settle(theme.pour[tone === 'light' ? 0 : 1], tone)
  const bright = fill[0] > 0.66
  const label: Lch = bright ? [0.2, 0.03, fill[2]] : [1, 0, 0]
  const move = bright ? 0.035 : -0.035
  const pour = hex(fill)
  const tint = (c: Lch): Lch => { const [l, k] = GREYS[tone].tint; return fit([l, Math.min(0.02 * k, c[1]), c[2]]) }
  const pourTint = hex(tint(fill))

  // ---- good, bad and careful. They turn a little if the pour is too much like one of them.
  const say = (which: 'bad' | 'good' | 'warn') => {
    const base = (tone === 'light' ? STATUS.light : STATUS.other)[which] as Lch
    const far = (c: Lch) => apart(c, fill)
    if (far(base) > 0.08) return base
    const [low, high] = TURN[which]
    const tries = [low, base[2], high].flatMap((h) => [0, 0.05, -0.05, 0.08, -0.08].map((d): Lch => [base[0] + d, base[1], h]))
    return tries.find((c) => far(c) > 0.08) ?? tries.reduce((a, b) => (far(b) > far(a) ? b : a))
  }
  const [bad, good, warn] = (['bad', 'good', 'warn'] as const).map(say)
  // Whole rows can wear these, so they're fainter than the pour's.
  const wash = (c: Lch): Lch => { const [l, k] = GREYS[tone].tint; return fit([l + (tone === 'light' ? 0.012 : -0.02), 0.014 * k, c[2]]) }
  const [badBg, goodBg, warnBg] = [bad, good, warn].map((c) => hex(wash(c)))
  const badFill = hex(tone === 'light' ? [0.5, 0.19, 27] : [0.5, 0.185, 26])
  const warnFill = '#fac131'

  // ---- the sidebar
  const [fh, fl, fc] = theme.frame
  const [navL, navK] = FRAME[tone][frame]
  const pale = navL > 0.6
  const navC = frame === 'quiet' ? strength * warmth(hue) * (pale ? 0.5 : 0.6) : frame === 'deep' ? fc * navK : Math.min(fc * navK, pale ? MOST.light : MOST.other)
  const navHue = frame === 'quiet' ? hue : fh
  const nav: Lch = fit([navL, navC, navHue])
  const glow: Lch = navL === 0 ? [0, 0, 0] : frame === 'quiet' ? nav : fit(pale ? [Math.min(0.965, navL + 0.055), navC * 0.9, fl] : [navL + 0.085, navC * 1.35, fl])
  const step = (d: number): Lch => fit([Math.max(0, navL + (pale ? -d : d)), navC * 1.05, navHue])
  const navHover = step(navL === 0 ? 0.17 : 0.035), navHeld = step(navL === 0 ? 0.21 : 0.065)
  const under = ([['nav', nav], ['nav-light', glow], ['nav-hover', navHover], ['nav-held', navHeld]] as const).map(([k, c]) => own?.[k] ?? own?.nav ?? hex(c))
  const navInk = against([pale ? 0.25 : 0.95, pale ? Math.min(0.05, navC) : 0.012, navHue], under, least(7))
  const navSoft = against([pale ? 0.42 : 0.8, pale ? Math.min(0.055, navC) : Math.min(0.035, navC), navHue], under, need(5))

  /** What a pack says, moved on only for somebody who needs more contrast than it was made for. */
  const given = (k: 'edge' | 'soft' | 'ink' | 'nav-ink' | 'nav-soft' | 'focus', backs: string[], ratio: number) => own?.[k] && (more ? hex(against(lch(own[k]), backs, ratio)) : own[k])
  const out: Palette = {
    bg, sunk, surface, raised, hover, held,
    line: (!more && own?.line) || hex(more ? against(grey('edge'), all, 3) : grey('line')), edge: given('edge', all, least(3)) ?? hex(against(grey('edge'), all, least(3))),
    soft: given('soft', all, least(4.5)) ?? hex(solve(grey('soft'), aim.soft, 4.5)), ink: given('ink', all, least(7)) ?? hex(solve(grey('ink'), aim.ink, 7)),
    pour, 'on-pour': hex(label), 'pour-hover': hex(shade(fill, fill[0] + move)), 'pour-held': hex(shade(fill, fill[0] + move * 1.8)),
    'pour-line': hex(solve(fill, aim.line, 3, [pourTint])), 'pour-ink': hex(solve(fill, aim.word, 4.5, [pourTint])),
    'pour-tint': pourTint, 'pour-deep': hex(shade(fill, fill[0] * 0.76, 0.98)), 'pour-pale': hex(shade(fill, fill[0] + (1 - fill[0]) * 0.55, 0.7)),
    nav: under[0], 'nav-light': under[1], 'nav-hover': under[2], 'nav-held': under[3],
    'nav-line': own?.['nav-line'] ?? hex(fit([pale ? navL - 0.09 : navL + (navL ? 0.12 : 0.34), navL ? navC : Math.min(0.07, fc), navHue])), 'nav-ink': given('nav-ink', under, least(7)) ?? hex(navInk), 'nav-soft': given('nav-soft', under, need(5)) ?? hex(navSoft),
    bad: hex(solve(bad, aim.word, 4.5, [badBg])), 'bad-bg': badBg, 'bad-fill': badFill, 'on-bad': '#ffffff',
    good: hex(solve(good, aim.word, 4.5, [goodBg])), 'good-bg': goodBg,
    warn: hex(solve(warn, aim.word, 4.5, [warnBg])), 'warn-bg': warnBg, 'warn-fill': warnFill, 'on-warn': '#231a04',
    live: '#ff4438', focus: given('focus', [...all, pourTint], least(3)) ?? hex(against(fit([RING[tone][0], fc * RING[tone][1] + 0.02, fh]), [...all, pourTint], least(3))),
    ...(tone === 'light'
      ? { 'shade-1': veil(hex([0.3, Math.min(0.03, strength * 1.5), hue]), 0.07), 'shade-2': veil(hex([0.3, Math.min(0.03, strength * 1.5), hue]), 0.12), 'shade-3': veil(hex([0.3, Math.min(0.03, strength * 1.5), hue]), 0.2) }
      : { 'shade-1': veil('#000000', tone === 'slate' ? 0.16 : 0.28), 'shade-2': veil('#000000', tone === 'slate' ? 0.24 : 0.4), 'shade-3': veil('#000000', tone === 'slate' ? 0.36 : 0.56) }),
  }
  return out
}

/** Every pair that has to be readable or visible, and by how much. What tests/themes.test.ts promises. */
export function faults(p: Palette, more = false): string[] {
  const k = more ? 1.4 : 1, wrong: string[] = []
  const want = (front: keyof Palette, ratio: number, ...backs: (keyof Palette)[]) => {
    for (const b of backs) { const got = contrast(p[front], p[b]); if (got < ratio) wrong.push(`${front} on ${b}: ${got.toFixed(2)}, needs ${ratio.toFixed(1)}`) }
  }
  const all = ['bg', 'sunk', 'surface', 'raised', 'hover', 'held'] as const
  want('ink', 7, ...all); want('soft', Math.min(7, 4.5 * k), ...all); want('edge', 3, ...all)
  want('on-pour', 4.5, 'pour', 'pour-hover', 'pour-held'); want('pour-line', 3, ...all, 'pour-tint'); want('pour-ink', 4.5 * k, ...all, 'pour-tint')
  want('ink', 7, 'pour-tint', 'bad-bg', 'good-bg', 'warn-bg')
  want('bad', 4.5 * k, ...all, 'bad-bg'); want('good', 4.5 * k, ...all, 'good-bg'); want('warn', 4.5 * k, ...all, 'warn-bg')
  want('on-bad', 4.5, 'bad-fill'); want('on-warn', 4.5, 'warn-fill')
  want('focus', 3, ...all, 'pour-tint')
  want('nav-ink', 7, 'nav', 'nav-light', 'nav-hover', 'nav-held'); want('nav-soft', 4.5, 'nav', 'nav-light', 'nav-hover', 'nav-held')
  return wrong
}
