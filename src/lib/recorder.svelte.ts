// The screen recorder as the page sees it. The work happens in src-tauri/src/record.
import { listen } from '@tauri-apps/api/event'
import { api, fileName, type Recorder } from './api'
import { app, Job, queue, say, show } from './app.svelte'
import { captured } from '../look/sound'
import { lookAgain } from '../clips/Badge.svelte'
import { gameIn, library } from './clips.svelte'
import { past } from './history.svelte'
import { tooMuch } from './quota'
import { named, start as begin } from './recipes.svelte'
import { compressWith, pourColour, settings } from './settings.svelte'
import { drafts } from '../edit/drafts.svelte'
import { cut, mix } from '../edit/edit.svelte'

export const rec = $state({ on: false, paused: false, clips: null as number | null, since: 0, starting: false, stopping: false, /** Seconds until it starts, while it's counting down. */ count: 0 })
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
  if (files.length) library.refresh().catch(() => {})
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
  return job
}
/** Shows what's new on the Clips page. If there's a limit to how much they may take, the oldest make room. */
async function shelve(fresh: string[]) {
  await library.refresh()
  const most = settings.clips.most
  if (!most || !fresh.length) return
  // Nothing that's open, being worked on or waiting to be goes, however old it is.
  const edits = [cut, mix].flatMap((e) => Object.keys(e.sources)).concat(drafts.all.flatMap((d) => Object.keys(d.names)))
  const used = new Set([...edits, library.open, ...queue.jobs.filter((j) => j.busy).map((j) => j.detail.path)])
  const gone = tooMuch(library.all, most * 1024 ** 3, (c) => library.starred(c) || used.has(c.path), fresh)
  if (!gone.length) return
  await library.remove(gone)
  say(gone.length === 1 ? `1 old recording went to the Recycle Bin to stay under ${most} GB.` : `${gone.length} old recordings went to the Recycle Bin to stay under ${most} GB.`, false, { label: 'Show', go: () => show('clips') })
}
const room = (fresh: string[]) => void shelve(fresh).catch((e) => say(String(e), true))
listen<string[]>('recorded', ({ payload }) => {
  payload.forEach((p) => made(p, false))
  room(payload)
  payload.forEach((p) => after(p, settings.recordThen))
  if (app.view !== 'record' && payload.length) say('Recording saved.', false, { label: 'Show', go: () => library.view(payload[0]) })
})
listen<string>('clipped', ({ payload: path }) => {
  made(path, true)
  captured()
  room([path])
  after(path, settings.clips.then)
})
/** Makes the copy somebody wants of every recording, beside it: with a recipe, or with a compress preset. */
function after(path: string, then: string) {
  const r = named(then)
  if (r) { begin(r, { path, kind: 'video' }, null); return }
  const p = settings.presets.find((p) => p.name === then)
  if (!p) return
  const small = new Job('compress', fileName(path), { path, kind: 'video' })
  queue.add(small)
  queue.start(small, { kind: 'compress', src: path, options: compressWith(p, settings.compress.gpu) }, null)
}

let ticking: ReturnType<typeof setTimeout> | undefined
/** Counts to three. False if it's called off on the way, by pressing the same key or button again. */
async function countdown() {
  // Somebody in another app can't see the page count.
  if (!document.hasFocus() || app.view !== 'record') api.record.soon().catch(() => {})
  for (rec.count = 3; rec.count > 0; rec.count--) {
    const on = await new Promise<boolean>((done) => { ticking = setTimeout(() => done(true), 1000); stopCounting = () => done(false) })
    if (!on) { rec.count = 0; return false }
  }
  return true
}
let stopCounting = () => {}
export async function start() {
  if (rec.on || rec.starting) return
  if (rec.count) { clearTimeout(ticking); stopCounting(); return }
  if (settings.countdown && !(await countdown())) return
  rec.starting = true
  try { await api.record.start($state.snapshot(settings.record), settings.recordDir, settings.recordHide) }
  catch (e) { say(String(e), true) } finally { rec.starting = false }
}
export function stop() { rec.stopping = true; return api.record.stop() }

/** Keeps the recorder in step with the settings. Call it inside an effect. */
let timer: ReturnType<typeof setTimeout>
export function keepUp() {
  const { save, record, mark } = settings.keys
  const colour = parseInt(pourColour().slice(1), 16)
  const c = $state.snapshot(settings.clips), r = $state.snapshot(settings.record), dir = settings.recordDir
  const { on, seconds, onDisk, gamesOnly } = c, rules = [$state.snapshot(settings.gameAllow), $state.snapshot(settings.gameIgnore)] as const
  const plan = on ? { seconds, onDisk, gamesOnly, options: { ...r, source: { kind: 'screen' as const, id: c.screen }, area: null, gameOnly: c.gameSound && !c.app, app: c.app } } : null
  const now = JSON.stringify([plan, dir])
  clearTimeout(timer)
  // Dragging a slider shouldn't start over at every step.
  timer = setTimeout(async () => {
    try {
      // A shortcut that's taken goes back to the last one that worked, rather than sit there doing nothing.
      try { await api.record.look(save, record, mark, colour); worked = { save, record, mark } } catch (e) { if (worked) Object.assign(settings.keys, worked); throw e }
      if (JSON.stringify(rules) !== ruled) { ruled = JSON.stringify(rules); await api.record.gameRules(...rules) }
      if (now === last) return
      last = now
      await api.record.clips(plan, dir)
    } catch (e) {
      say(String(e), true)
      if (plan && !(await api.record.now()).clips) settings.clips.on = false
    }
  }, 350)
}
let last = '', ruled = '[[],[]]'
let worked: { save: string; record: string; mark: string } | undefined
