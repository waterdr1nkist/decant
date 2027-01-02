import { kit } from '../look/worlds/kit.svelte'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow, ProgressBarStatus, UserAttentionType } from '@tauri-apps/api/window'
import { api, type About, type JobUpdate, type Keep, type Work } from './api'
import { t } from '../lang/index.svelte'
import { sound } from '../look/sound'
import { past } from './history.svelte'
import { settings, type Tool } from './settings.svelte'

export const app = $state({
  view: 'convert' as Tool | 'settings',
  about: null as About | null,
  /** Whether the graphics card can help. null until something has asked. */
  gpu: null as boolean | null,
  dragging: false,
  /** Finished files are being dragged out, so a drop on Decant isn't new files coming in. */
  carrying: false,
  /** Where the files being dragged are, in page pixels. */
  pointer: { x: 0, y: 0 },
  /** Files dropped or opened, waiting for the current tool to take them. */
  incoming: [] as string[],
  /** A link to look up as soon as Download is shown. */
  link: '',
  /** The screen is being recorded. */
  taping: false,
  /** The last thing that finished or went wrong, for people who listen to the page. One voice for every list, so a long one doesn't talk over itself. */
  news: '',
  /** The open PDF has changes that aren't saved. */
  unsaved: false,
})

type Action = { label: string; go: () => void; /** Called when the message goes away, whether it was used or not. */ after?: () => void }
let next = 1
/** Wait for this before judging a file: files can arrive before `app.about` does when Decant is opened with them. */
export const loaded = api.about().then((a) => { app.about = a })

/** Finds out about the graphics card, once, when a page first needs to know. */
let asked = false
export function askGpu() { if (!asked) { asked = true; api.gpuReady().then((yes) => (app.gpu = yes), () => {}) } }

export type Toast = { id: number; text: string; bad: boolean; action?: Action; ms: number }
/** What's on screen now, the newest last. See Toasts.svelte. */
export const toasts = $state<Toast[]>([])
const timers = new Map<number, ReturnType<typeof setTimeout>>()
let held = false
const wait = (m: Toast) => { clearTimeout(timers.get(m.id)); if (!held) timers.set(m.id, setTimeout(() => unsay(m), m.ms)) }
/** Takes a message away, or every message with these words. */
export function unsay(which: Toast | string) {
  for (const m of toasts.filter((m) => (typeof which === 'string' ? m.text === which : m.id === which.id))) {
    clearTimeout(timers.get(m.id))
    timers.delete(m.id)
    toasts.splice(toasts.indexOf(m), 1)
    m.action?.after?.()
  }
  if (!toasts.length) held = false
}
/** They wait while the mouse is over them. */
export function hold(on: boolean) { held = on; for (const m of toasts) { if (on) clearTimeout(timers.get(m.id)); else wait(m) } }
/** For things that aren't about one particular file. Those go on the file's row. */
export function say(text: string, bad = false, action?: Action, ms = action ? 15000 : bad ? 9000 : 4000) {
  // The same thing again, or a remark nobody has to act on, makes way for the new one. An Undo or a problem stays.
  for (const m of [...toasts]) if (m.text === text || (!m.action && !m.bad)) unsay(m)
  while (toasts.length > 2) unsay(toasts[0])
  const m: Toast = { id: next++, text, bad, action, ms }
  toasts.push(m)
  wait(m)
}

export type JobState = 'ready' | 'waiting' | 'running' | 'done' | 'failed' | 'cancelled'
export const NAMES: Record<Tool, string> = { convert: 'Convert', download: 'Download', compress: 'Compress', video: 'Edit video', sound: 'Edit audio', photo: 'Edit photos', pdf: 'Edit PDF', record: 'Record', clips: 'Clips', clean: 'Remove metadata', rename: 'Rename files', history: 'History' }
/** Opens a tool, with files for it if there are any. */
export function show(tool: Tool, files: string[] = []) {
  app.view = settings.last = tool
  if (files.length) app.incoming = [...files]
}

export class Job {
  id = `job${next++}`
  state = $state<JobState>('ready')
  progress = $state<number | null>(0)
  text = $state('')
  target = $state('')
  outputs = $state<string[]>([])
  /** For downloading only part of a video, as typed. */
  part = $state<{ from: string; to: string } | null>(null)
  /** Taken off the list for good. */
  lapsed = false
  before = $state<number | null>(null)
  after = $state<number | null>(null)
  /** Seconds left, once there's enough to go on. */
  left = $state<number | null>(null)
  #mark: { at: number; progress: number } | null = null
  constructor(
    public tool: Tool,
    public name: string,
    public detail: { path?: string; size?: number; kind?: string; targets?: string[]; thumbnail?: string | null; duration?: number | null; url?: string; badge?: string; /** This tool can't take it, so there's no point trying again. */ unfit?: boolean; /** The recipe that's making it. */ recipe?: string } = {},
  ) {}
  /** Works out the time left from how fast it's been going since this stage began. */
  time(progress: number | null) {
    const at = performance.now()
    if (progress === null || !this.#mark || progress < this.#mark.progress) { this.#mark = progress === null ? null : { at, progress }; this.left = null; return }
    const took = (at - this.#mark.at) / 1000, made = progress - this.#mark.progress
    if (took < 3 || made < 0.02) return
    const left = ((1 - progress) * took) / made
    this.left = this.left === null ? left : this.left * 0.8 + left * 0.2
  }
  get busy() { return this.state === 'waiting' || this.state === 'running' }
  get level() { return this.state === 'done' ? 1 : this.state === 'running' ? (this.progress ?? 0.5) : 0 }
}

class Queue {
  jobs = $state<Job[]>([])
  #made = new Map<Tool, number>()
  #plans = new Map<string, { work: Work & Keep; dir: string | null }>()
  #told: ((job: Job) => void)[] = []

  of(tool: Tool) { return this.jobs.filter((j) => j.tool === tool) }
  add(...jobs: Job[]) { this.jobs.push(...jobs) }
  remove(job: Job) { this.jobs = this.jobs.filter((j) => j !== job); this.#forget([job]) }
  /** For what a page keeps about its jobs: called with each one that's gone for good. */
  onGone(tell: (job: Job) => void) { this.#told.push(tell) }
  #forget(gone: Job[]) { for (const j of gone) { j.lapsed = true; this.#plans.delete(j.id); this.#told.forEach((f) => f(j)) } }
  /** Takes jobs off the list, with a moment to change your mind. The files themselves are never touched. */
  #take(gone: Job[], what: string) {
    if (!gone.length) return
    const was = this.jobs
    this.jobs = was.filter((j) => !gone.includes(j))
    let back = false
    say(what, false, { label: 'Undo', go: () => {
      back = true
      // Back where they were, along with anything added since.
      this.jobs = [...was.filter((j) => gone.includes(j) || this.jobs.includes(j)), ...this.jobs.filter((j) => !was.includes(j))]
    },
    // The message goes just before its button does its work, so this waits to see which it was.
    after: () => setTimeout(() => { if (!back) this.#forget(gone) }) }, 6000)
  }
  dismiss(job: Job) { if (job.state === 'ready') this.#take([job], 'Removed from the list.'); else this.remove(job) }
  clear(tool: Tool) {
    const gone = this.jobs.filter((j) => j.tool === tool && !j.busy)
    this.#take(gone, gone.length === 1 ? 'Removed from the list.' : `${gone.length} files removed from the list.`)
  }
  /** How far along everything is, or null when nothing's running. */
  get overall() {
    const busy = this.jobs.filter((j) => j.busy)
    return busy.length ? busy.reduce((a, j) => a + (j.state === 'running' ? (j.progress ?? 0) : 0), 0) / busy.length : null
  }

  start(job: Job, work: Work & Keep, dir: string | null) {
    // Settings are read now, so changing them later doesn't affect jobs already lined up.
    this.#plans.set(job.id, { work: { photoInfo: settings.photoInfo, keepDates: settings.keepDates, ...($state.snapshot(work) as Work & Keep) }, dir })
    Object.assign(job, { state: 'waiting', progress: 0, text: 'Waiting', outputs: [], before: null, after: null, left: null })
    job.time(null)
    this.#pump()
  }
  /** Runs a job again exactly as it was. */
  again(job: Job) { const p = this.#plans.get(job.id); if (p) this.start(job, p.work, p.dir) }
  /** Cancels everything a tool is doing. Those still waiting go first, so none of them starts in the gap. */
  stop(tool: Tool) { const all = this.of(tool).filter((j) => j.busy); for (const j of [...all.filter((j) => j.state === 'waiting'), ...all.filter((j) => j.state === 'running')]) this.cancel(j) }
  cancel(job: Job) {
    if (job.state === 'waiting') job.state = 'cancelled'
    else if (job.state === 'running') { job.text = 'Cancelling'; api.cancelJob(job.id) }
  }
  #pump() {
    let free = settings.parallel - this.jobs.filter((j) => j.state === 'running').length
    for (const job of this.jobs) {
      if (free <= 0) break
      if (job.state !== 'waiting') continue
      const plan = this.#plans.get(job.id)!
      Object.assign(job, { state: 'running', progress: null, text: 'Starting' })
      api.startJob(job.id, plan.work, plan.dir).catch((e) => { Object.assign(job, { state: 'failed', text: String(e) }); this.#pump() })
      free--
    }
    this.taskbar()
  }
  receive(u: JobUpdate) {
    const job = this.jobs.find((j) => j.id === u.id)
    if (!job) return
    if (u.state === 'running') {
      job.progress = u.progress
      job.time(u.progress)
      if (job.text !== 'Cancelling') job.text = u.text
      this.taskbar()
      return
    }
    job.state = u.state
    if (u.state === 'done') {
      Object.assign(job, { outputs: u.outputs, text: u.note, before: u.before, after: u.after })
      const plan = this.#plans.get(job.id)
      if (u.outputs.length) past.add({ tool: job.tool, name: job.name, outputs: u.outputs, note: u.note, work: plan?.work, dir: plan?.dir })
    }
    if (u.state === 'failed') { job.text = u.message; app.news = `${job.name}: ${t(u.message)}` }
    if (u.state === 'cancelled') job.text = ''
    this.#pump()
    if (u.state !== 'cancelled') sound(u.state === 'done' ? 'done' : 'error')
    if (u.state === 'done') kit.done++
    if (u.state === 'done' && u.outputs.length) this.#made.set(job.tool, (this.#made.get(job.tool) ?? 0) + 1)
    if (!this.of(job.tool).some((j) => j.busy)) {
      const made = this.#made.get(job.tool) ?? 0
      this.#made.delete(job.tool)
      const text = made > 1 ? `${NAMES[job.tool]}: ${made} files are ready.` : `${NAMES[job.tool]}: ${job.name} is ready.`
      if (made && app.view !== job.tool) say(text, false, { label: 'Show', go: () => (app.view = job.tool) }, 8000)
      else if (made) app.news = t(text)
    }
    if (!this.jobs.some((j) => j.busy)) {
      const w = getCurrentWindow()
      w.isFocused().then((yes) => { if (!yes) w.requestUserAttention(UserAttentionType.Informational) }).catch(() => {})
    }
  }
  /** Shows overall progress on the Windows taskbar button. It's red while the screen is recorded. */
  taskbar() {
    const all = this.overall
    getCurrentWindow().setProgressBar(app.taping ? { status: ProgressBarStatus.Error, progress: 100 } : { status: all !== null ? ProgressBarStatus.Normal : ProgressBarStatus.None, progress: Math.round((all ?? 0) * 100) }).catch(() => {})
  }
}
export const queue = new Queue()
listen<JobUpdate>('job', (e) => queue.receive(e.payload))
