// Watched folders: what happens to each new file, and how each folder is doing. The looking happens in src-tauri/src/watch.rs.
import { api, fileName } from './api'
import { app, Job, loaded, queue, type JobState } from './app.svelte'
import { recipe, start } from './recipes.svelte'
import { into, reads, type WatchRule } from './rules'
import { compressWith, settings } from './settings.svelte'

/** The last file each folder's rule was for, until Decant closes. `job` is missing if there was nothing it could do with it. */
const last = $state<Record<string, { name: string; at: number; job: Job | null }>>({})
let gone = $state.raw<string[]>([])
export const missing = (ids: string[]) => { gone = ids }

/** Keeps the engine looking in the right places. Call it inside an effect: what's done with the files doesn't matter to it. */
export function keepWatch() { api.watchFolders(settings.watches.filter((w) => w.on).map(({ id, dir }) => ({ id, dir }))) }

export type Badge = { state: 'gone' | 'waiting' | JobState | 'skipped'; name: string; at: number }
/** What to say beside a folder, or null while it's off. */
export function how(w: WatchRule): Badge | null {
  if (!w.on) return null
  const l = last[w.id]
  if (gone.includes(w.id)) return { state: 'gone', name: '', at: 0 }
  return l ? { state: l.job ? l.job.state : 'skipped', name: l.name, at: l.at } : { state: 'ready', name: '', at: 0 }
}

/** A new file has arrived in one of them. */
export async function arrived([id, path]: [string, string]) {
  const [[f]] = await Promise.all([api.inspect([path]), loaded])
  const w = settings.watches.find((w) => w.id === id)
  if (!f || !w?.on) return
  const out = into(w), then = reads(w.then), ending = f.name.split('.').pop()!.toLowerCase(), about = { path, size: f.size, kind: f.kind ?? '' }
  const note = (job: Job | null) => { last[id] = { name: fileName(path), at: Date.now(), job } }
  const begin = (job: Job, work: Parameters<typeof queue.start>[1]) => { queue.add(job); queue.start(job, work, out); note(job) }
  if (then.do === 'recipe') {
    const r = recipe(then.id)
    note(r ? start(r, f, out) : null)
  } else if (then.do === 'clean') {
    if (app.about?.cleanable.includes(ending)) begin(new Job('clean', f.name, about), { kind: 'clean', src: path }); else note(null)
  } else if (then.do === 'compress') {
    const p = settings.presets.find((p) => p.name === then.preset)
    if (p && app.about?.shrinkable.includes(ending)) begin(new Job('compress', f.name, about), { kind: 'compress', src: path, options: compressWith(p, settings.compress.gpu) }); else note(null)
  } else if (f.targets.includes(then.target)) {
    const job = new Job('convert', f.name, { ...about, targets: f.targets })
    job.target = then.target
    begin(job, { kind: 'convert', src: path, target: then.target, quality: settings.imageQuality, model: settings.speech })
  } else note(null)
}
