import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow, ProgressBarStatus, UserAttentionType } from '@tauri-apps/api/window'
import { api, type About, type JobUpdate, type Work } from './api'
import { settings, type Tool } from './settings.svelte'

export const app = $state({
  view: 'convert' as Tool | 'settings',
  about: null as About | null,
  dragging: false,
  /** Files dropped or opened, waiting for the current tool to take them. */
  incoming: [] as string[],
  /** A link to look up as soon as Download is shown. */
  link: '',
  /** The open PDF has changes that aren't saved. */
  unsaved: false,
  toast: null as { text: string; bad: boolean; action?: Action } | null,
})

type Action = { label: string; go: () => void }
let timer: ReturnType<typeof setTimeout>
/** Wait for this before judging a file: files can arrive before `app.about` does when Decant is opened with them. */
export const loaded = api.about().then((a) => { app.about = a })

/** For things that aren't about one particular file. Those go on the file's row. */
export function say(text: string, bad = false, action?: Action) {
  app.toast = { text, bad, action }
  clearTimeout(timer)
  timer = setTimeout(() => (app.toast = null), action ? 15000 : bad ? 9000 : 4000)
}

export type JobState = 'ready' | 'waiting' | 'running' | 'done' | 'failed' | 'cancelled'
let next = 1

export class Job {
  id = `job${next++}`
  state = $state<JobState>('ready')
  progress = $state<number | null>(0)
  text = $state('')
  target = $state('')
  outputs = $state<string[]>([])
  /** For downloading only part of a video, as typed. */
  part = $state<{ from: string; to: string } | null>(null)
  before = $state<number | null>(null)
  after = $state<number | null>(null)
  constructor(
    public tool: Tool,
    public name: string,
    public detail: { path?: string; size?: number; kind?: string; targets?: string[]; thumbnail?: string | null; duration?: number | null; url?: string; badge?: string } = {},
  ) {}
  get busy() { return this.state === 'waiting' || this.state === 'running' }
  get level() { return this.state === 'done' ? 1 : this.state === 'running' ? (this.progress ?? 0.5) : 0 }
}

class Queue {
  jobs = $state<Job[]>([])
  #plans = new Map<string, { work: Work; dir: string | null }>()

  of(tool: Tool) { return this.jobs.filter((j) => j.tool === tool) }
  add(...jobs: Job[]) { this.jobs.push(...jobs) }
  remove(job: Job) { this.jobs = this.jobs.filter((j) => j !== job) }
  clear(tool: Tool) { this.jobs = this.jobs.filter((j) => j.tool !== tool || j.busy) }

  start(job: Job, work: Work, dir: string | null) {
    // Settings are read now, so changing them later doesn't affect jobs already lined up.
    this.#plans.set(job.id, { work: $state.snapshot(work) as Work, dir })
    Object.assign(job, { state: 'waiting', progress: 0, text: 'Waiting', outputs: [], before: null, after: null })
    this.#pump()
  }
  /** Runs a job again exactly as it was. */
  again(job: Job) { const p = this.#plans.get(job.id); if (p) this.start(job, p.work, p.dir) }
  cancel(job: Job) {
    if (job.state === 'waiting') job.state = 'cancelled'
    else if (job.state === 'running') { job.text = 'Stopping'; api.cancelJob(job.id) }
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
    this.#taskbar()
  }
  receive(u: JobUpdate) {
    const job = this.jobs.find((j) => j.id === u.id)
    if (!job) return
    if (u.state === 'running') {
      job.progress = u.progress
      if (job.text !== 'Stopping') job.text = u.text
      this.#taskbar()
      return
    }
    job.state = u.state
    if (u.state === 'done') Object.assign(job, { outputs: u.outputs, text: u.note, before: u.before, after: u.after })
    if (u.state === 'failed') job.text = u.message
    if (u.state === 'cancelled') job.text = ''
    this.#pump()
    if (!this.jobs.some((j) => j.busy)) {
      const w = getCurrentWindow()
      w.isFocused().then((yes) => { if (!yes) w.requestUserAttention(UserAttentionType.Informational) }).catch(() => {})
    }
  }
  /** Shows overall progress on the Windows taskbar button. */
  #taskbar() {
    const busy = this.jobs.filter((j) => j.busy)
    const progress = busy.length ? Math.round((busy.reduce((a, j) => a + (j.state === 'running' ? (j.progress ?? 0) : 0), 0) / busy.length) * 100) : 0
    getCurrentWindow().setProgressBar({ status: busy.length ? ProgressBarStatus.Normal : ProgressBarStatus.None, progress }).catch(() => {})
  }
}
export const queue = new Queue()
listen<JobUpdate>('job', (e) => queue.receive(e.payload))
