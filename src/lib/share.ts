// Recipes as a file to pass on: a .decant-recipe, which is plain JSON. A recipe that compresses needs its preset, so that comes along. Whatever is in
// such a file came from somebody else, so it's read strictly: one thing that isn't known, and nothing of it is taken over. Apart from the page so it
// can be tested.
import { MOST, stuck, unnamed, type Recipe, type Step } from './steps.ts'

/** Everything a recipe can convert to. */
export const TARGETS = ['jpg', 'png', 'webp', 'avif', 'pdf', 'docx', 'txt', 'mp4', 'gif', 'mp3', 'm4a', 'wav', 'srt']
type Preset = { name: string; mode: 'size' | 'quality'; mb: number; quality: number; maxHeight: number; hevc: boolean }
export type Bundle = { recipes: Omit<Recipe, 'id'>[]; presets: Preset[] }
const VERSION = 1
/** More than anybody would share at once. */
const MANY = 50

export function pack(recipes: Recipe[], presets: Preset[]): string {
  const used = new Set(recipes.flatMap((r) => r.steps.flatMap((s) => (s.do === 'compress' ? [s.preset] : []))))
  return JSON.stringify({
    decantRecipe: VERSION, recipes: recipes.map((r) => ({ name: r.name, steps: r.steps })),
    presets: presets.filter((p) => used.has(p.name)).map(({ name, mode, mb, quality, maxHeight, hevc }) => ({ name, mode, mb, quality, maxHeight, hevc })),
  }, null, 2)
}

const record = (v: unknown): v is Record<string, unknown> => !!v && typeof v === 'object' && !Array.isArray(v)
/** Exactly these fields, and no others. */
const only = (o: Record<string, unknown>, ...keys: string[]) => Object.keys(o).length === keys.length && keys.every((k) => Object.hasOwn(o, k))
const named = (v: unknown, most: number): v is string => typeof v === 'string' && v.trim() === v && v.length > 0 && v.length <= most && !/[\p{Cc}\p{Cf}]/u.test(v)
const between = (v: unknown, least: number, most: number) => typeof v === 'number' && v >= least && v <= most
/** What somebody typed in a file, short enough to say. */
const short = (v: unknown) => String(typeof v === 'string' ? v : JSON.stringify(v) ?? '').replace(/[\p{Cc}\p{Cf}]/gu, '').slice(0, 30)
const preset = (p: unknown): p is Preset => record(p) && only(p, 'name', 'mode', 'mb', 'quality', 'maxHeight', 'hevc') && named(p.name, 60) && (p.mode === 'size' || p.mode === 'quality')
  && between(p.mb, 0.1, 100_000) && between(p.quality, 0, 100) && between(p.maxHeight, 0, 8192) && Number.isInteger(p.maxHeight) && typeof p.hevc === 'boolean'

/** What's in such a file, or what's wrong with it. */
export function unpack(text: string, can?: { shrinkable: string[]; cleanable: string[] }): Bundle | { trouble: string } {
  const not = { trouble: 'This isn’t a Decant recipe.' }
  let o: unknown
  try { o = JSON.parse(text) } catch { return not }
  if (!record(o) || typeof o.decantRecipe !== 'number') return not
  if (o.decantRecipe > VERSION) return { trouble: 'This recipe was made with a newer version of Decant.' }
  if (o.decantRecipe !== VERSION || !only(o, 'decantRecipe', 'recipes', 'presets') || !Array.isArray(o.recipes) || !Array.isArray(o.presets)) return not
  if (!o.recipes.length || o.recipes.length > MANY || o.presets.length > MANY || !o.presets.every(preset)) return not
  const known = new Set(o.presets.map((p) => p.name)), recipes: Bundle['recipes'] = []
  if (known.size < o.presets.length) return not
  for (const r of o.recipes as unknown[]) {
    if (!record(r) || !only(r, 'name', 'steps') || !named(r.name, 40) || !Array.isArray(r.steps) || !r.steps.length || r.steps.length > MOST) return not
    for (const s of r.steps as unknown[]) {
      if (!record(s)) return not
      if (s.do === 'convert') {
        if (!only(s, 'do', 'target')) return not
        if (!TARGETS.includes(s.target as string)) return { trouble: `This recipe converts to ${short(s.target)}, which Decant can’t make.` }
      } else if (s.do === 'compress') {
        if (!only(s, 'do', 'preset') || !known.has(s.preset as string)) return { trouble: 'This recipe compresses with a preset that isn’t in the file.' }
      } else if (s.do !== 'clean') return { trouble: `This recipe has a step Decant doesn’t know: ${short(s.do)}.` }
      else if (!only(s, 'do')) return not
    }
    const steps = r.steps as Step[], bad = can ? stuck(steps, can) : -1
    if (bad >= 0) return { trouble: `Step ${bad + 1} can’t use what the step before it makes.` }
    recipes.push({ name: r.name, steps })
  }
  return { recipes, presets: o.presets }
}

/**
 * What to add so they work here. A preset that's here already, and does the same, is used as it is. One that only has the same name comes in under
 * another, and its recipes go by that.
 */
export function fitIn(b: Bundle, here: { recipes: Recipe[]; presets: Preset[] }): Bundle {
  const presets: Preset[] = [], names = new Map<string, string>(), same = (a: Preset, b: Preset) => a.mode === b.mode && a.mb === b.mb && a.quality === b.quality && a.maxHeight === b.maxHeight && a.hevc === b.hevc
  for (const p of b.presets) {
    const own = here.presets.find((x) => x.name === p.name)
    if (own && same(own, p)) continue
    const name = unnamed(p.name, [...here.presets, ...presets])
    names.set(p.name, name)
    presets.push({ ...p, name })
  }
  const recipes: Bundle['recipes'] = []
  for (const r of b.recipes) recipes.push({ name: unnamed(r.name, [...here.recipes, ...recipes]), steps: r.steps.map((s) => (s.do === 'compress' ? { ...s, preset: names.get(s.preset) ?? s.preset } : s)) })
  return { recipes, presets }
}
