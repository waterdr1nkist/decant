// Recipes: a few steps that follow one another, as one job. Nothing here draws or asks the engine, so tests/recipes.test.ts can try it.

/** `preset` is one of the compress presets, by name. */
export type Step = { do: 'convert'; target: string } | { do: 'compress'; preset: string } | { do: 'clean' }
export type Recipe = { id: string; name: string; steps: Step[] }
export const MOST = 3

function step(s: unknown): Step | null {
  const o = (s ?? {}) as Record<string, unknown>
  if (o.do === 'convert' && typeof o.target === 'string' && /^[a-z0-9]{1,5}$/.test(o.target)) return { do: 'convert', target: o.target }
  if (o.do === 'compress' && typeof o.preset === 'string') return { do: 'compress', preset: o.preset }
  return o.do === 'clean' ? { do: 'clean' } : null
}
/** What was saved, as far as it can be read. One that lost a step would do something else than it says, so it goes. */
export function recipesFrom(saved: unknown): Recipe[] {
  const ids = new Set<string>()
  return (Array.isArray(saved) ? saved : []).flatMap((r): Recipe[] => {
    if (!r || typeof r.id !== 'string' || !r.id || ids.has(r.id) || typeof r.name !== 'string' || !Array.isArray(r.steps)) return []
    const steps = r.steps.map(step)
    if (!steps.length || steps.length > MOST || steps.includes(null)) return []
    ids.add(r.id)
    return [{ id: r.id, name: r.name, steps }]
  })
}
/** The first step that could never work after the one before it, or -1. What goes in first depends on the file, so the engine says about that. */
export function stuck(steps: Step[], can: { shrinkable: string[]; cleanable: string[] }): number {
  let now = ''
  return steps.findIndex((s) => {
    if (s.do === 'convert') { now = s.target; return false }
    return now !== '' && !(s.do === 'compress' ? can.shrinkable : can.cleanable).includes(now)
  })
}
/** The steps with every setting filled in, or the name of a preset that isn't there any more. */
export function filled<O>(steps: Step[], with_: { quality: number; model: string; preset: (name: string) => O | undefined }): ({ do: 'convert'; target: string; quality: number; model: string } | { do: 'compress'; options: O } | { do: 'clean' })[] | { gone: string } {
  const out = []
  for (const s of steps) {
    if (s.do === 'convert') out.push({ ...s, quality: with_.quality, model: with_.model })
    else if (s.do === 'clean') out.push({ ...s })
    else { const options = with_.preset(s.preset); if (!options) return { gone: s.preset }; out.push({ do: s.do, options }) }
  }
  return out
}
/** A short id that nothing in the list has. */
export function fresh(taken: { id: string }[]) { let n = taken.length + 1; while (taken.some((r) => r.id === String(n))) n++; return String(n) }
/** A name that nothing in the list has: "New recipe", then "New recipe 2". */
export function unnamed(base: string, taken: { name: string }[]) { let n = 1, name = base; while (taken.some((r) => r.name === name)) name = `${base} ${++n}`; return name }
