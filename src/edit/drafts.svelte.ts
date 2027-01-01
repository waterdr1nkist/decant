// Edits that weren't finished. They save themselves as they're made, so closing Decant, or a crash, loses nothing.
import { api, type Word } from '../lib/api'
import { say, show, unsay } from '../lib/app.svelte'
import { settings } from '../lib/settings.svelte'
import { cut, mix, type Data, type Edit } from './edit.svelte'
import { squeeze } from './room'

export type Draft = {
  id: number; kind: 'video' | 'sound'; at: number; name: string; clips: number; length: number; data: Data
  /** What the files are called, by path, and what was found out about them that took a while. */
  names: Record<string, string>; words: Record<string, Word[]>; split: Record<string, Record<string, string>>
}
const KEY = 'decant.edits', MOST = 5

function read(): Draft[] {
  try { const a = JSON.parse(localStorage.getItem(KEY) ?? '[]'); return Array.isArray(a) ? a.filter((d) => d?.data?.clips?.length && d.names) : [] } catch { return [] }
}
class Drafts {
  all = $state.raw<Draft[]>(read())
  #timers = new Map<Edit, { timer: ReturnType<typeof setTimeout>; go: () => void }>()
  #keep(list: Draft[]) {
    // The newest of each kind.
    const n = { video: 0, sound: 0 }
    this.all = squeeze(list.filter((d) => ++n[d.kind] <= MOST))
    try { localStorage.setItem(KEY, JSON.stringify(this.all)) } catch { /* full: the edit is still on screen */ }
  }
  of(edit: Edit) { return this.all.filter((d) => d.kind === edit.kind && d.id !== edit.draft) }
  remove(id: number) { if (this.all.some((d) => d.id === id)) this.#keep(this.all.filter((d) => d.id !== id)) }
  /** Takes edits out of the list because someone asked for it, with a moment to change their mind. */
  discard(gone: Draft[], undone = () => {}) {
    if (!gone.length) return
    const was = this.all
    this.#keep(was.filter((d) => !gone.includes(d)))
    say(gone.length === 1 ? 'Edit discarded.' : `${gone.length} edits discarded.`, false, { label: 'Undo', go: () => {
      undone()
      this.#keep([...this.all.filter((d) => !was.some((w) => w.id === d.id)), ...was])
    } }, 8000)
  }

  /** Call it inside an effect: it runs again whenever the edit changes. */
  follow(edit: Edit) {
    const mark = edit.mark(), job = edit.made?.job.state, worth = settings.drafts && edit.worth, done = job === 'done' && edit.made!.mark === mark
    for (const s of Object.values(edit.sources)) { void s.words; void s.split }
    clearTimeout(this.#timers.get(edit)?.timer)
    const go = () => {
      this.#timers.delete(edit)
      // An edit that's been exported is finished, until it's changed again.
      if (!worth || done) { this.remove(edit.draft); if (edit.empty) edit.draft = 0; return }
      if (!edit.draft) edit.draft = Date.now()
      const data = edit.pack(), used = Object.entries(edit.sources).filter(([p]) => mark.includes(JSON.stringify(p)))
      this.#keep([{
        id: edit.draft, kind: edit.kind, at: Date.now(), name: edit.source(data.clips[0].path).name, clips: data.clips.length, length: edit.length, data,
        names: Object.fromEntries(used.map(([p, s]) => [p, s.name])),
        words: Object.fromEntries(used.filter(([, s]) => s.words).map(([p, s]) => [p, $state.snapshot(s.words)!])),
        split: Object.fromEntries(used.filter(([, s]) => Object.keys(s.split).length).map(([p, s]) => [p, s.split])),
      }, ...this.all.filter((d) => d.id !== edit.draft)])
    }
    this.#timers.set(edit, { timer: setTimeout(go, 400), go })
  }
  /** Saves whatever is still waiting to be. */
  flush() { for (const { timer, go } of [...this.#timers.values()]) { clearTimeout(timer); go() } }

  /** Puts one back on the timeline. What was there is kept as an unfinished edit of its own. */
  async resume(d: Draft) {
    this.flush()
    const edit = d.kind === 'video' ? cut : mix
    show(d.kind)
    if (edit.draft === d.id) return
    const slow = setTimeout(() => say('Opening edit'), 500)
    const lost = await edit.resume(d).finally(() => { clearTimeout(slow); unsay('Opening edit') })
    if (!lost) return
    if (edit.empty || lost.all) say(`Can’t find ${lost.names[0]}. Put it back, or connect the drive it’s on, then try again.`, true)
    // The whole edit stays in the list, in case the files come back.
    else say(`Some files are missing, so they were left out: ${lost.names.join(', ')}`, true)
  }
}
export const drafts = new Drafts()
