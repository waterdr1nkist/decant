// An edit as a file of its own. It holds what was done and where the files are, never the files themselves.
import type { Word } from '../lib/api'
import type { Data } from './edit.svelte'
import { SPEEDS } from './cuts.ts'
import { isLut, styleOf } from './style.ts'
import { CLEAN } from './voice.ts'

export type Project = {
  kind: 'video' | 'sound'; name: string; data: Data
  /** What the files are called, by path, and what was found out about them that took a while. */
  names: Record<string, string>; words: Record<string, Word[]>; split: Record<string, Record<string, string>>
  /** The page's own settings that change the result. */
  even?: boolean; fadeIn?: number; fadeOut?: number
}
/** Newer versions of Decant may count on. This one can't know what they mean. */
const VERSION = 1

export const write = (p: Project) => JSON.stringify({ decant: VERSION, ...p }, null, 1)

const number = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v)
const record = (v: unknown): v is Record<string, unknown> => !!v && typeof v === 'object' && !Array.isArray(v)
const piece = (v: unknown): v is Record<string, unknown> & { path: string } => record(v) && typeof v.path === 'string' && number(v.id) && number(v.start) && number(v.end) && v.start >= 0 && v.end > v.start && number(v.gain)
const KEEPS = /^(all|(music|voice)( ai)?)$/
const row = (v: unknown) => record(v) && number(v.gain) && typeof v.mute === 'boolean' && KEEPS.test(String(v.keep)) && (v.clean === undefined || CLEAN.test(String(v.clean)))
const area = (v: unknown) => v === null || (record(v) && number(v.x) && number(v.y) && number(v.w) && number(v.h) && v.w > 0 && v.h > 0)

/** Reads one back. 'newer' if it was made by a later Decant, and nothing if it isn't a project, or is damaged. Files come from anywhere, so nothing is taken on trust. */
export function read(text: string): Project | 'newer' | null {
  let p: unknown
  try { p = JSON.parse(text.replace(/^\uFEFF/, '')) } catch { return null }
  if (!record(p) || !number(p.decant)) return null
  if (p.decant > VERSION) return 'newer'
  const d = p.data
  if ((p.kind !== 'video' && p.kind !== 'sound') || !record(d) || !Array.isArray(d.clips) || !d.clips.length || !Array.isArray(d.rows) || !Array.isArray(d.lanes)) return null
  if (!d.clips.every((c) => piece(c) && typeof c.shape === 'string' && area(c.crop) && (c.speed === undefined || SPEEDS.includes(c.speed as 1))) || !d.rows.every(row)) return null
  if (!d.lanes.every((l) => row(l) && number(l.id) && typeof l.name === 'string' && typeof l.duck === 'boolean' && Array.isArray(l.items) && l.items.every((i: unknown) => piece(i) && number(i.at) && i.at >= 0 && number(i.track)))) return null
  const texts = (v: unknown) => Object.fromEntries(Object.entries(record(v) ? v : {}).filter((e): e is [string, string] => typeof e[1] === 'string'))
  const words = Object.fromEntries(Object.entries(record(p.words) ? p.words : {}).filter(([, w]) => Array.isArray(w) && w.every((x) => record(x) && number(x.from) && number(x.to) && typeof x.text === 'string'))) as Record<string, Word[]>
  // How it's finished. What makes no sense is left out, and the edit still opens.
  const how = (v: unknown) => v === 'ai' || v === 'basic', style = styleOf(d.style)
  const finish = {
    ...(style && { style }), ...(isLut(d.lut) && { lut: d.lut }), ...(how(d.double) && { double: d.double }),
    ...(record(d.enlarge) && (d.enlarge.times === 2 || d.enlarge.times === 4) && how(d.enlarge.how) && { enlarge: { times: d.enlarge.times, how: d.enlarge.how } }),
  }
  return {
    kind: p.kind, name: typeof p.name === 'string' ? p.name : '', data: { clips: d.clips, rows: d.rows, lanes: d.lanes, captions: d.captions === true, ...finish } as Data,
    names: texts(p.names), words, split: Object.fromEntries(Object.entries(record(p.split) ? p.split : {}).map(([k, v]) => [k, texts(v)])),
    ...(typeof p.even === 'boolean' && { even: p.even }), ...(number(p.fadeIn) && { fadeIn: Math.max(0, p.fadeIn) }), ...(number(p.fadeOut) && { fadeOut: Math.max(0, p.fadeOut) }),
  }
}

/** Every file it needs. */
export const files = (p: Pick<Project, 'data'>) => [...new Set([...p.data.clips, ...p.data.lanes.flatMap((l) => l.items)].map((c) => c.path))]

/** The same project with files that are somewhere else now. */
export function relink(p: Project, to: Record<string, string>): Project {
  const at = (path: string) => to[path] ?? path
  const keys = <T>(r: Record<string, T>) => Object.fromEntries(Object.entries(r).map(([k, v]) => [at(k), v]))
  return {
    ...p, names: keys(p.names), words: keys(p.words), split: keys(p.split),
    data: { ...p.data, clips: p.data.clips.map((c) => ({ ...c, path: at(c.path) })), lanes: p.data.lanes.map((l) => ({ ...l, items: l.items.map((i) => ({ ...i, path: at(i.path) })) })) },
  }
}
