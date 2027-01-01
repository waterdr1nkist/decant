// The tools' icons, and which of them can take a file.
import type { Choice } from './ContextMenu.svelte'
import { AudioLines, Clapperboard, Download, FileText, History, Image, Minimize2, MonitorDot, Repeat, Scissors, ShieldCheck, Smartphone, TextCursorInput } from '../look/icons'
import { api } from './api'
import { app, Job, NAMES, queue, show } from './app.svelte'
import { near } from './near.svelte'
import { compressWith, settings, type Preset, type Tool } from './settings.svelte'

export const TOOL = {
  convert: Repeat, download: Download, compress: Minimize2, video: Scissors, sound: AudioLines, photo: Image, pdf: FileText,
  record: MonitorDot, clips: Clapperboard, clean: ShieldCheck, rename: TextCursorInput, history: History,
}
const ending = (p: string) => p.slice(p.lastIndexOf('.') + 1).toLowerCase()

/** The tools that can take every one of these files, the likeliest first. */
export function fits(paths: string[]): Tool[] {
  const a = app.about
  if (!a || !paths.length) return []
  const all = (list: string[]) => paths.every((p) => list.includes(ending(p)))
  // Edit audio takes videos as well, for their sound.
  const heard = all(a.sounds.filter((x) => !a.videos.includes(x)))
  const can: [Tool, boolean][] = [
    ['sound', heard], ['video', !heard && all(a.videos)], ['pdf', paths.length === 1 && all(['pdf'])], ['photo', all(a.photos)], ['compress', all(a.shrinkable)], ['convert', all(a.inputs)],
    ['sound', !heard && all(a.sounds)], ['clean', all(a.cleanable)], ['rename', true],
  ]
  return can.filter(([, yes]) => yes).map(([t]) => t)
}
/** Presets that aim for a size, for when it's known where a file is going. */
export const sizes = () => settings.presets.filter((p) => p.mode === 'size')
/** What to do next with finished files: the tools that can take them, a device nearby, then the presets. The button and the context menus have the same. */
export function onward(paths: string[], from: Tool): Choice[] {
  const can = fits(paths).filter((x) => x !== from)
  return [
    ...can.map((x): Choice => ({ label: NAMES[x], icon: TOOL[x], go: () => show(x, paths) })),
    null, { label: 'Send to device…', icon: Smartphone, go: () => near.send(paths) },
    ...(can.includes('compress') && sizes().length ? [null, ...sizes().map((p): Choice => ({ label: p.name, icon: Minimize2, hint: `${p.mb} MB`, go: () => shrink(paths, p) }))] : []),
  ]
}
/** Starts compressing at once, and shows how it's going. */
export async function shrink(paths: string[], p: Preset) {
  for (const f of await api.inspect(paths)) {
    const job = new Job('compress', f.name, { path: f.path, size: f.size, kind: f.kind ?? '' })
    queue.add(job)
    queue.start(job, { kind: 'compress', src: f.path, options: compressWith(p, settings.compress.gpu) }, settings.compressDir)
  }
  show('compress')
}
