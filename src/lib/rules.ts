// Folders that are watched, and what's done with each new file. Nothing here draws, so tests/rules.test.ts can try it.

/** `then` is a format to convert to, "clean", or "preset:" or "recipe:" and which one. */
export type WatchRule = { id: string; on: boolean; dir: string; then: string }

/** What was saved, as far as it can be read. */
export function rulesFrom(saved: unknown): WatchRule[] {
  const ids = new Set<string>()
  return (Array.isArray(saved) ? saved : []).filter((r): r is WatchRule => {
    const ok = !!r && typeof r.id === 'string' && r.id !== '' && !ids.has(r.id) && typeof r.on === 'boolean' && typeof r.dir === 'string' && r.dir !== '' && typeof r.then === 'string' && r.then !== ''
    if (ok) ids.add(r.id)
    return ok
  }).map(({ id, on, dir, then }) => ({ id, on, dir, then }))
}
/** Until rev 4 there was one folder. It carries on as the first rule, on or off as it was. Without a folder there was nothing to keep. */
export function fromOne(watch: unknown): WatchRule[] {
  const w = (watch ?? {}) as { on?: unknown; dir?: unknown; then?: unknown }
  return rulesFrom([{ id: '1', on: w.on === true, dir: w.dir, then: typeof w.then === 'string' && w.then ? w.then : 'jpg' }])
}
export type Then = { do: 'convert'; target: string } | { do: 'clean' } | { do: 'compress'; preset: string } | { do: 'recipe'; id: string }
export function reads(then: string): Then {
  if (then === 'clean') return { do: 'clean' }
  const at = then.indexOf(':'), what = then.slice(at + 1)
  return at < 0 ? { do: 'convert', target: then } : then.startsWith('recipe:') ? { do: 'recipe', id: what } : { do: 'compress', preset: what }
}
/** What's made goes here, inside the folder itself. The engine doesn't look in there. */
export const into = (r: Pick<WatchRule, 'dir'>) => `${r.dir.replace(/[\\/]+$/, '')}\\Decant`
