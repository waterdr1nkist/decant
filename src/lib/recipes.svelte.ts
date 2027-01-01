// Recipes: what they're called, whether one suits a file, and setting it off. The work happens in src-tauri/src/recipe.rs.
import { api, fileName, type Step as Work } from './api'
import { t } from '../lang/index.svelte'
import { Job, queue, say, show } from './app.svelte'
import { compressWith, settings, type Recipe } from './settings.svelte'
import { filled, fresh, MOST, unnamed, type Step } from './steps'

export { MOST }
export const recipe = (id: string) => settings.recipes.find((r) => r.id === id)
/** The one a setting means by "recipe:" and its id. */
export const named = (then: string) => (then.startsWith('recipe:') ? recipe(then.slice(7)) : undefined)

/** The steps as the engine wants them, with the settings as they are now. */
export function ready(r: Recipe) {
  return filled<Extract<Work, { do: 'compress' }>['options']>($state.snapshot(r.steps), {
    quality: settings.imageQuality, model: settings.speech,
    preset: (name) => { const p = settings.presets.find((p) => p.name === name); return p && compressWith(p, settings.compress.gpu) },
  })
}
export const says = (s: Step) => (s.do === 'convert' ? `Convert to ${s.target.toUpperCase()}` : s.do === 'clean' ? 'Remove metadata' : `Compress: ${s.preset}`)
/** Its steps in a few words. */
export const inShort = (r: Recipe) => r.steps.map((s) => t(says(s))).join(' → ')

/** The recipes that can do something with every one of these files. */
export async function suits(paths: string[]): Promise<Recipe[]> {
  const fine = await Promise.all(settings.recipes.map(async (r) => {
    const steps = ready(r)
    if ('gone' in steps) return false
    // A folder of photos is many of the same. Each one is looked at again as its turn comes.
    const kinds = new Map(paths.map((p) => [p.slice(p.lastIndexOf('.')).toLowerCase(), p]))
    return (await Promise.all([...kinds.values()].map((p) => api.recipeTrouble(p, steps)))).every((e) => e === null)
  }))
  return settings.recipes.filter((_, i) => fine[i])
}
/** Starts one on a file. It's in the list on Convert, like anything else that's made. */
export function start(r: Recipe, file: { path: string; size?: number; kind?: string | null }, dir: string | null) {
  const steps = ready(r)
  if ('gone' in steps) { say(`The recipe ${r.name} needs the preset ${steps.gone}, which was deleted. Change it in Settings.`, true); return null }
  const job = new Job('convert', fileName(file.path), { path: file.path, size: file.size, kind: file.kind ?? '', recipe: r.name })
  job.target = steps.findLast((s) => s.do === 'convert')?.target ?? fileName(file.path).split('.').pop()!.toLowerCase()
  queue.add(job)
  queue.start(job, { kind: 'recipe', src: file.path, name: r.name, steps }, dir)
  return job
}
export async function run(r: Recipe, paths: string[]) {
  for (const f of await api.inspect(paths)) if (!start(r, f, settings.convertDir)) return
  show('convert')
}

/** Makes a new one to fill in. */
export function add(): Recipe {
  const r: Recipe = { id: fresh(settings.recipes), name: unnamed(t('New recipe'), settings.recipes), steps: [{ do: 'convert', target: 'mp4' }, settings.presets.length ? { do: 'compress', preset: settings.presets[0].name } : { do: 'clean' }] }
  settings.recipes.push(r)
  return r
}
/** Takes one away, and everything that would have set it off goes quiet with it. */
export function remove(r: Recipe) {
  const was = $state.snapshot({ recipes: settings.recipes, watches: settings.watches, clip: settings.clips.then, record: settings.recordThen }), then = `recipe:${r.id}`
  settings.recipes = settings.recipes.filter((x) => x.id !== r.id)
  for (const w of settings.watches) if (w.then === then) w.on = false
  if (settings.clips.then === then) settings.clips.then = ''
  if (settings.recordThen === then) settings.recordThen = ''
  say('Recipe deleted.', false, { label: 'Undo', go: () => { Object.assign(settings, { recipes: was.recipes, watches: was.watches, recordThen: was.record }); settings.clips.then = was.clip } }, 8000)
}
