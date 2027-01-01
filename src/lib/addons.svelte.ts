// The add-ons: what there is, what's here, and what's being fetched. The engine says when something changes, whichever part of Decant did it,
// so a tool that offers a download and the list in Settings always agree.
import { listen } from '@tauri-apps/api/event'
import { t } from '../lang/index.svelte'
import { mb, type Filter } from './addon'
import { api, type Addon, type AddonPlace, type JobUpdate, type SpeechModel } from './api'
import { app, say } from './app.svelte'
import { settings } from './settings.svelte'
import { sift } from './sift.svelte'

type Going = { progress: number | null; text: string }
const MOVE = 'addons-move'

class Addons {
  all = $state.raw<Addon[]>([])
  place = $state.raw<AddonPlace | null>(null)
  /** The list has been read at least once. */
  known = $state(false)
  filter = $state<Filter>('all')
  /** Being installed or repaired, by id. */
  going = $state<Record<string, Going>>({})
  moving = $state<Going | null>(null)
  /** Being checked just now, and found to be damaged when they were. */
  checking = $state<Record<string, boolean>>({})
  broken = $state<Record<string, boolean>>({})
  #asked = 0

  async refresh() {
    const mine = ++this.#asked
    try {
      const [all, place] = await Promise.all([api.addons.list(), api.addons.place()])
      if (mine !== this.#asked) return
      Object.assign(this, { all, place, known: true })
      const dir = place.own ? place.dir : null
      if (settings.addonsDir !== dir) settings.addonsDir = dir
    } catch { /* asked again the next time something changes */ }
  }
  of(id: string) { return this.all.find((a) => a.id === id) }
  has(id: string) { return !!this.of(id)?.installed }
  damaged(a: Addon) { return a.installed && (a.damaged || !!this.broken[a.id]) }
  /** The speech models, the way the tools that use them pick one. */
  get speech(): SpeechModel[] {
    return (['fast', 'accurate'] as const).flatMap((id) => { const a = this.of(`whisper-${id}`); return a ? [{ id, mb: Math.round(a.size / 1e6), ready: a.installed }] : [] })
  }
  /** Whether somebody is looking at the list. If not, what happened is said out loud. */
  get #seen() { return app.view === 'settings' && (sift.tab === 'addons' || !!sift.typed.trim()) }

  async install(a: Addon) {
    if (this.going[a.id]) return
    this.going[a.id] = { progress: null, text: 'Waiting' }
    try {
      await api.addons.install(a.id)
      delete this.broken[a.id]
      await this.refresh()
      const text = `${a.name} is installed.`
      if (this.#seen) app.news = t(text); else say(text)
    } catch (e) { if (String(e) !== 'cancelled') say(String(e), true); await this.refresh() } finally { delete this.going[a.id] }
  }
  cancel(a: Addon) { const g = this.going[a.id]; if (g) { g.text = 'Cancelling'; void api.cancelJob(`addon:${a.id}`) } }
  async verify(a: Addon) {
    this.checking[a.id] = true
    try {
      const good = await api.addons.verify(a.id)
      if (good) { delete this.broken[a.id]; say(`${a.name} checked. Nothing is wrong with it.`) } else { this.broken[a.id] = true; app.news = t('Damaged. Repair downloads it again.') }
    } catch (e) { say(String(e), true) } finally { delete this.checking[a.id] }
  }
  async remove(a: Addon, force = false) {
    try {
      const { unused } = await api.addons.remove(a.id, force)
      delete this.broken[a.id]
      await this.refresh()
      const left = unused.map((id) => this.of(id)).find((x) => x)
      if (left) say(`Nothing needs ${left.name} any more. It takes up ${mb(left.bytes)}.`, false, { label: 'Remove', go: () => void this.remove(left) })
      else say(a.installed ? `${a.name} was removed.` : 'Unfinished download deleted.')
    } catch (e) { say(String(e), true) }
  }
  async move(dir: string | null) {
    if (this.moving) return
    this.moving = { progress: null, text: 'Moving add-ons' }
    try {
      const { dir: to, left } = await api.addons.move(dir)
      await this.refresh()
      say(left ? 'Add-ons moved. Some files in the old folder are still in use, so they’re still there.' : `Add-ons are now in ${to}.`)
    } catch (e) { if (String(e) !== 'cancelled') say(String(e), true) } finally { this.moving = null }
  }
  stopMoving() { if (this.moving) { this.moving.text = 'Cancelling'; void api.cancelJob(MOVE) } }

  receive(u: JobUpdate) {
    if (u.state !== 'running') return
    const g = u.id === MOVE ? this.moving : u.id.startsWith('addon:') ? this.going[u.id.slice(6)] : null
    if (g) { g.progress = u.progress; if (g.text !== 'Cancelling') g.text = u.text }
  }
}
export const addons = new Addons()
void addons.refresh()
listen('addons', () => void addons.refresh())
listen<JobUpdate>('job', (e) => addons.receive(e.payload))
