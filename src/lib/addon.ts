// What the Add-ons tab works out from the list. Kept apart from the page, so it can be tested.
import type { Addon } from './api'

export type Filter = 'all' | 'installed' | 'audio' | 'video' | 'photo' | 'pdf' | 'workflow' | 'styles'
export const FILTERS: [Filter, string][] = [['all', 'All'], ['installed', 'Installed'], ['styles', 'Styles'], ['audio', 'Audio & Voice'], ['video', 'Video & Clips'], ['photo', 'Photos'], ['pdf', 'PDF & Text'], ['workflow', 'Workflow']]

export const among = <T extends Pick<Addon, 'category' | 'installed'>>(all: T[], f: Filter) =>
  all.filter((a) => f === 'all' || (f === 'installed' ? a.installed : a.category === (f === 'styles' ? 'looks' : f)))
/** What's installed, and what it takes up together. */
export function total(all: Pick<Addon, 'installed' | 'bytes'>[]) {
  const here = all.filter((a) => a.installed)
  return { count: here.length, bytes: here.reduce((n, a) => n + a.bytes, 0) }
}
/** Download sizes are in millions of bytes, the way websites and the jars count them. */
export const mb = (n: number) => (n >= 1e9 ? `${(n / 1e9).toFixed(1)} GB` : n > 0 && n < 1e6 ? '1 MB' : `${Math.round(n / 1e6)} MB`)
/** Reads text in pictures where Windows can't. */
export const OCR = 'ocr-offline'
/** Whether the engine couldn't read a picture because Windows has nothing to read it with. The rest of that message says what helps. */
export const lacks = (trouble: string) => trouble.startsWith('Windows has no text recognition for your language')
/** What still has to be downloaded for one, along with what it needs that isn't there. */
export function toGet(a: Addon, all: Addon[], seen = new Set<string>()): { size: number; also: Addon[] } {
  seen.add(a.id)
  const also = a.deps.flatMap((id) => { const d = all.find((x) => x.id === id); return !d || d.installed || seen.has(id) ? [] : [d, ...toGet(d, all, seen).also] })
  return { size: a.size + also.reduce((n, d) => n + d.size, 0), also }
}
