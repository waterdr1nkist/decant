// The screen recorder as the page sees it. The work happens in src-tauri/src/record.
import { listen } from '@tauri-apps/api/event'
import { api, fileName, type Recorder } from './api'
import { app, Job, queue, say, show } from './app.svelte'
import { captured } from '../look/sound'
import { lookAgain } from '../clips/Badge.svelte'
import { gameIn, library } from './clips.svelte'
import { past } from './history.svelte'
import { compressWith, pourColour, settings } from './settings.svelte'

export const rec = $state({ on: false, paused: false, clips: null as number | null, since: 0, starting: false, stopping: false })
/** Which half of the Record page is open. */
export const tab = $state({ now: 'record' as 'record' | 'clips' })
export const clipsTab = () => { tab.now = 'clips' }
function follow(r: Recorder) {
  Object.assign(rec, { on: r.recording !== null, paused: r.paused, clips: r.clips, since: performance.now() - (r.recording ?? 0) * 1000, starting: false, stopping: false })
  app.taping = rec.on
  queue.taskbar()
}
api.record.now().then(follow)
// In case the page went away while a shortcut was being chosen.
api.record.hold(false).catch(() => {})
// Anything a crash or a power cut left unfinished last time.
api.record.rescue(settings.recordDir).then((files) => {
  files.forEach((p) => made(p, false))
  if (files.length) say(files.length === 1 ? 'Recovered a recording that was cut off.' : `Recovered ${files.length} recordings that were cut off.`, false, { label: 'Show', go: () => show('record') })
}, () => {})
listen<Recorder>('recorder', (e) => follow(e.payload))
listen<string>('recorder-problem', (e) => { rec.stopping = false; say(e.payload, true) })
listen('clips-off', () => { settings.clips.on = false })
listen('record-key', () => start())

function made(path: string, clip: boolean) {
  const job = new Job('record', fileName(path), { path, kind: 'video' })
  Object.assign(job, { state: 'done', outputs: [path], text: clip ? 'Clip' : 'Recording' })
  queue.add(job)
  past.add({ tool: 'record', name: job.name, outputs: [path], note: job.text })
  // Its name is the game's, and then the date.
  lookAgain(gameIn(fileName(path).replace(/ \d{4}-\d\d-\d\d \d\d-\d\d-\d\d.*$/, '')))
  library.refresh().catch(() => {})
  return job
}
listen<string[]>('recorded', ({ payload }) => {
  payload.forEach((p) => made(p, false))
  if (app.view !== 'record' && payload.length) say('Recording saved.', false, { label: 'Show', go: () => library.view(payload[0]) })
})
listen<string>('clipped', ({ payload: path }) => {
  made(path, true)
  captured()
  const p = settings.presets.find((p) => p.name === settings.clips.then)
  if (!p) return
  const small = new Job('compress', fileName(path), { path, kind: 'video' })
  queue.add(small)
  queue.start(small, { kind: 'compress', src: path, options: compressWith(p, settings.compress.gpu) }, null)
})

export async function start() {
  if (rec.on || rec.starting) return
  rec.starting = true
  try { await api.record.start($state.snapshot(settings.record), settings.recordDir, settings.recordHide) }
  catch (e) { say(String(e), true) } finally { rec.starting = false }
}
export function stop() { rec.stopping = true; return api.record.stop() }

/** Keeps the recorder in step with the settings. Call it inside an effect. */
let timer: ReturnType<typeof setTimeout>
export function keepUp() {
  const { save, record } = settings.keys
  const colour = parseInt(pourColour().slice(1), 16)
  const c = $state.snapshot(settings.clips), r = $state.snapshot(settings.record), dir = settings.recordDir
  const { on, seconds, onDisk, gamesOnly } = c
  const plan = on ? { seconds, onDisk, gamesOnly, options: { ...r, source: { kind: 'screen' as const, id: c.screen }, area: null, gameOnly: c.gameSound } } : null
  const now = JSON.stringify([plan, dir])
  clearTimeout(timer)
  // Dragging a slider shouldn't start over at every step.
  timer = setTimeout(async () => {
    try {
      // A shortcut that's taken goes back to the last one that worked, rather than sit there doing nothing.
      try { await api.record.look(save, record, colour); worked = { save, record } } catch (e) { if (worked) Object.assign(settings.keys, worked); throw e }
      if (now === last) return
      last = now
      await api.record.clips(plan, dir)
    } catch (e) {
      say(String(e), true)
      if (plan && !(await api.record.now()).clips) settings.clips.on = false
    }
  }, 350)
}
let last = ''
let worked: { save: string; record: string } | undefined
