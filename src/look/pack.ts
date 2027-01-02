// Reads a style pack: docs/PACKS.md. What's in one came from somebody else, so nothing of it reaches the page as it was written. Its style sheet is
// read into colours and two curves, its drawing into one outline, its sounds into numbers, and whatever can't be read that way turns the pack down.
// Then every colour is checked on every theme, in every mode: a pack that somebody couldn't read isn't put on. src-tauri/src/looks.rs has looked at the
// zip before this. Apart from the page so it can be tested.
import { fit, hex } from './colour.ts'
import { faults, OWN, palette, type Owned, type Tone } from './palette.ts'
import { THEMES, type ThemeId } from './themes.ts'
import { CUES, type Cue, type Note, type Shape, type Voice } from './voice.ts'
import { HANDS, WORLD_IDS } from './worlds/worlds.ts'

/** As the engine hands it over. */
export type Raw = { id: string; own: boolean; installed: boolean; bytes: number; font: boolean; text: Record<string, string> }
/** Kept in step with looks.ts, which this can't import: it comes with every voice. */
export const BASES = ['glass', 'plain', 'paper', 'deck', 'clay', 'pixel', 'glow'] as const
export const ICONS = ['lucide', 'plain', 'pixel', 'paper', 'deck', 'clay'] as const
/** What format 2 can also be based on, and draw its icons with: whole worlds, with a layout and scenery of their own. An older Decant doesn't know them, and says so. */
export const BASES_2 = [...BASES, ...WORLD_IDS] as const, ICONS_2 = [...ICONS, ...HANDS] as const
/** Letters every copy of Windows has, for packs that don't bring their own. */
export const LETTERS = {
  narrow: "Bahnschrift, 'Segoe UI', var(--cjk), sans-serif", mono: "'Cascadia Mono', Consolas, var(--cjk), monospace",
  serif: "'Literata Variable', Georgia, var(--cjk), serif", sans: "'Segoe UI Variable Display', 'Segoe UI', var(--cjk), sans-serif",
}
export const PAGES = ['grid', 'dots', 'scan', 'plain'] as const
export type Pack = {
  id: string; name: string; about: string; author: string; license: string
  /** The look it changes, for everything it says nothing about. */
  base: (typeof BASES_2)[number]
  round: number; icons: (typeof ICONS_2)[number] | null; letters: keyof typeof LETTERS | null; page: (typeof PAGES)[number] | null
  /** The liquid, unless somebody has picked a colour. */
  pour: string | null
  colours: Partial<Record<Tone, Owned>>; motion: { spring?: string; settle?: string }
  vessel: { d: string; surface: 'wave' | 'flat' | 'step' } | null
  voice: Partial<Voice>
  /** Only its titles, or everything. Its letters are fetched apart. */
  font: 'titles' | 'all' | null
}
export const TONES: Tone[] = ['light', 'slate', 'dark', 'oled']

/** Thrown with what's wrong, and caught below. */
class Wrong extends Error {}
const no = (why: string): never => { throw new Wrong(why) }
const odd = (file: string, what: string): never => no(`${file} in this style has something in it that isn’t allowed: ${what.trim().replace(/\s+/g, ' ').slice(0, 40)}`)
const record = (v: unknown): v is Record<string, unknown> => !!v && typeof v === 'object' && !Array.isArray(v)
function json(text: string, file: string): Record<string, unknown> {
  let v: unknown
  try { v = JSON.parse(text) } catch { v = null }
  return record(v) ? v : no(`${file} in this style can’t be read.`)
}
const HEX = /^#[\da-f]{6}$/i

// ---------------------------------------------------------------- the manifest

const KNOWN = ['format', 'id', 'name', 'about', 'author', 'license', 'base', 'round', 'icons', 'letters', 'page', 'surface', 'pour', 'font']
function manifest(text: string) {
  const m = json(text, 'manifest.json')
  if (typeof m.format === 'number' && m.format > 2) no('This style was made for a newer version of Decant.')
  if (m.format !== 1 && m.format !== 2) no('This isn’t a Decant style.')
  const two = m.format === 2
  const unknown = Object.keys(m).find((k) => !KNOWN.includes(k))
  if (unknown !== undefined) odd('manifest.json', unknown)
  const bad = (k: string) => odd('manifest.json', `${k}: ${JSON.stringify(m[k])}`)
  const line = (k: string, most: number, must = false): string => {
    const v = m[k] ?? (must ? null : '')
    return typeof v === 'string' && v.length <= most && (!must || v.trim()) && !/[\p{Cc}\p{Cf}<>]/u.test(v) ? v.trim() : bad(k)
  }
  const pick = <T extends string>(k: string, of: readonly T[]): T | null => (m[k] === undefined ? null : of.includes(m[k] as T) ? (m[k] as T) : bad(k))
  const id = line('id', 32, true)
  if (!/^[a-z0-9][a-z0-9-]{1,31}$/.test(id)) bad('id')
  if (m.round !== undefined && !(typeof m.round === 'number' && Number.isInteger(m.round) && m.round >= 0 && m.round <= 18)) bad('round')
  if (m.pour !== undefined && !HEX.test(String(m.pour))) bad('pour')
  return {
    id, name: line('name', 30, true), about: line('about', 80), author: line('author', 60), license: line('license', 40),
    base: pick('base', two ? BASES_2 : BASES) ?? 'glass' as const, round: (m.round as number | undefined) ?? 10, icons: pick('icons', two ? ICONS_2 : ICONS), letters: pick('letters', Object.keys(LETTERS) as (keyof typeof LETTERS)[]),
    page: pick('page', PAGES), surface: pick('surface', ['wave', 'flat', 'step']) ?? 'wave' as const, pour: (m.pour as string | undefined)?.toLowerCase() ?? null, font: pick('font', ['titles', 'all']),
  }
}

// ---------------------------------------------------------------- its colours

/** A colour the way packs may write one, as #rrggbb. */
function colour(v: string): string | null {
  if (/^#[\da-f]{3}$/i.test(v)) return `#${v.slice(1).replace(/./g, '$&$&')}`.toLowerCase()
  if (HEX.test(v)) return v.toLowerCase()
  const [, l, pc, c, h] = /^oklch\(\s*(\d*\.?\d+)(%?)\s+(\d*\.?\d+)\s+(\d*\.?\d+)\s*\)$/.exec(v) ?? []
  const [L, C, H] = [Number(l) / (pc ? 100 : 1), Number(c), Number(h)]
  return l !== undefined && L <= 1 && C <= 0.4 && H <= 360 ? hex(fit([L, C, H])) : null
}
/** A curve, or steps. Nothing longer, and nothing that would swing far past where it's going. */
function curve(v: string): string | null {
  const [, a] = /^cubic-bezier\(([\d\s.,-]{7,60})\)$/.exec(v) ?? []
  if (a) { const n = a.split(',').map((x) => (x.trim() ? Number(x) : NaN)); return n.length === 4 && n.every((x, i) => (i % 2 ? x >= -1 && x <= 2.5 : x >= 0 && x <= 1)) ? `cubic-bezier(${n.join(', ')})` : null }
  return /^steps\(([1-9]|1\d|20), ?(start|end)\)$/.test(v) ? v : null
}
/** Only `:root { --token: value }`, for every mode or one. Any other rule, selector or property turns the pack down. */
export function sheet(text: string): Pick<Pack, 'colours' | 'motion'> {
  const colours: Pack['colours'] = {}, motion: Pack['motion'] = {}
  const css = text.replace(/\/\*[^]*?\*\//g, ' ')
  const never = (what: string): never => odd('look.css', what)
  const [bad] = /[\\@<>]|url|var\s*\(|expression|javascript/i.exec(css) ?? []
  if (bad) never(bad)
  const rule = /\s*([^{}]*)\{([^{}]*)\}/y
  let at = 0
  for (let m; (rule.lastIndex = at), (m = rule.exec(css)); at = rule.lastIndex) {
    const on = /^:root(?:\[data-tone=(['"]?)(light|slate|dark|oled)\1\])?$/.exec(m[1].trim()) ?? never(m[1])
    const tone = on[2] as Tone | undefined
    for (const line of m[2].split(';')) {
      if (!line.trim()) continue
      const [, name, value] = /^\s*--([a-z-]+)\s*:\s*([^:]+?)\s*$/.exec(line) ?? []
      const key = name as (typeof OWN)[number]
      if (name === 'spring' || name === 'settle') { const c = !tone && curve(value); if (!c) never(line); motion[name] = c as string; continue }
      if (!OWN.includes(key)) never(line)
      const c = colour(value) ?? never(line)
      for (const t of tone ? [tone] : TONES) colours[t] = { ...colours[t], ...(tone || colours[t]?.[key] === undefined ? { [key]: c } : {}) }
    }
  }
  if (css.slice(at).trim()) no(`${'look.css'} in this style can’t be read.`)
  return { colours, motion }
}

// ---------------------------------------------------------------- its jar

/** One closed outline in 40 × 48 and nothing around it: no script, no style, no link, no picture. */
export function outline(text: string): string {
  const svg = text.replace(/<!--[^]*?-->/g, '').replace(/^\s*<\?xml[^<>]*\?>/, '').trim()
  const [, attrs, d] = /^<svg((?:\s+(?:xmlns="http:\/\/www\.w3\.org\/2000\/svg"|viewBox="0 0 40 48"))+)\s*>\s*<path\s+d="([^"<>&]*)"\s*(?:\/>|>\s*<\/path>)\s*<\/svg>$/.exec(svg) ?? []
  if (d === undefined || !attrs.includes('viewBox')) no('vessel.svg in this style has to be a single path in a 40 × 48 picture, and nothing else.')
  const path = d.trim().replace(/\s+/g, ' ')
  if (path.length > 4000 || !/^[Mm][\dMmLlHhVvCcSsQqTtAaZz\s,.-]+[Zz]$/.test(path) || (path.match(/-?\d*\.?\d+/g) ?? []).some((n) => Math.abs(Number(n)) > 100)) odd('vessel.svg', path)
  return path
}

// ---------------------------------------------------------------- its sounds

const WAVES = ['sine', 'triangle', 'p25', 'p50', 'noise']
/** The least and the most each part of a sound can be. Loudness isn't here: every sound is measured and set to the same as the other looks'. */
const SHAPE: Record<Exclude<keyof Shape, 'steps'>, [number, number]> = { at: [0, 1000], a: [0.5, 300], h: [0, 400], to: [40, 8000], gl: [1, 600], q: [0.1, 20], lp: [200, 8000], grain: [100, 10_000] }
const within = (v: unknown, [a, b]: readonly [number, number]) => typeof v === 'number' && v >= a && v <= b
function note(n: unknown): n is Note {
  if (!Array.isArray(n) || n.length < 4 || n.length > 5 || !WAVES.includes(n[0]) || !within(n[1], [40, 8000]) || !within(n[2], [0.001, 2]) || !within(n[3], [1, 1200])) return false
  return n[4] === undefined || (record(n[4]) && Object.entries(n[4]).every(([k, v]) => (k === 'steps' ? typeof v === 'boolean' : Object.hasOwn(SHAPE, k) && within(v, SHAPE[k as keyof typeof SHAPE]))))
}
export function voiceOf(text: string): Partial<Voice> {
  const v = json(text, 'voice.json')
  for (const [cue, notes] of Object.entries(v)) {
    if (!CUES.includes(cue as Cue)) odd('voice.json', cue)
    if (!Array.isArray(notes) || notes.length > 16 || !notes.every(note)) odd('voice.json', cue)
  }
  return v as Partial<Voice>
}

// ---------------------------------------------------------------- all of it

/** What can't be read well enough, in any theme and mode. Nothing, for a pack that can be put on. */
export function dim(p: Pick<Pack, 'colours' | 'pour'>): { tone: Tone; what: string } | null {
  for (const tone of TONES) for (const id of Object.keys(THEMES) as ThemeId[]) {
    const [what] = faults(palette(THEMES[id], tone, { frame: 'deep', accent: p.pour, own: p.colours[tone] }))
    if (what) return { tone, what }
  }
  return null
}
const MODE: Record<Tone, string> = { light: 'Light', slate: 'Ash', dark: 'Dark', oled: 'Onyx' }

/** The pack, or why it can't be put on. */
export function readPack(raw: Raw): Pack | { trouble: string } {
  try {
    const { surface, ...m } = manifest(raw.text['manifest.json'] ?? '')
    if (m.id !== raw.id) no('This isn’t a Decant style.')
    const css = raw.text['look.css'], svg = raw.text['vessel.svg'], voice = raw.text['voice.json']
    const p: Pack = { ...m, ...(css === undefined ? { colours: {}, motion: {} } : sheet(css)), vessel: svg === undefined ? null : { d: outline(svg), surface }, voice: voice === undefined ? {} : voiceOf(voice), font: raw.font ? (m.font ?? 'titles') : null }
    const bad = dim(p)
    if (bad) no(`Parts of this style would be too hard to read in ${MODE[bad.tone]} (${bad.what}), so it wasn’t used.`)
    return p
  } catch (e) { if (e instanceof Wrong) return { trouble: e.message }; throw e }
}
