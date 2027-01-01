import type { Keep, Kind, Work } from './api'
import type { Tool } from './settings.svelte'
import { spoken } from './tongues.ts'

/** One thing Decant has made. `work` lets it be done again, and `back` puts old names back. */
export type Past = { id: number; at: number; tool: Tool; name: string; outputs: string[]; note?: string; work?: Work & Keep; dir?: string | null; back?: [string, string][] }
export const MOST = 300

/** What was saved, as far as it can be read. */
export function list(text: string | null): Past[] {
  try {
    const a: unknown = JSON.parse(text ?? '[]')
    return Array.isArray(a) ? a.filter((p) => p && typeof p === 'object' && Number.isFinite(p.id) && Number.isFinite(p.at) && typeof p.name === 'string' && Array.isArray(p.outputs)) : []
  } catch { return [] }
}
/** Puts lists together, each thing once, the newest first. */
export function joined(...lists: Past[][]): Past[] {
  const all = new Map<number, Past>()
  for (const p of lists.flat()) if (!all.has(p.id)) all.set(p.id, p)
  return [...all.values()].sort((a, b) => b.at - a.at || b.id - a.id).slice(0, MOST)
}
/** What a row on the tool's own page needs to do this again, and to let it be changed and tried once more if that fails. */
export function described(w: Work | undefined, file?: { kind: Kind | null; size: number; targets: string[] }) {
  const path = w && 'src' in w ? w.src : undefined
  const options = w?.kind === 'download' ? w.options : null
  return {
    detail: { path, url: options?.url, ...(w?.kind === 'recipe' ? { recipe: w.name } : {}), ...(path && file ? { kind: file.kind ?? '', size: file.size, targets: w?.kind === 'convert' ? [...file.targets, ...spoken(path, file.kind)] : file.targets } : {}) },
    target: w?.kind === 'convert' ? (w.to ? `${w.target}:${w.to}` : w.target) : w?.kind === 'recipe' ? (w.steps.findLast((s) => s.do === 'convert')?.target ?? path!.split('.').pop()!.toLowerCase()) : w?.kind === 'album' ? 'pdf' : options ? (options.audio ?? 'mp4') : '',
    part: options?.part ?? null,
  }
}
