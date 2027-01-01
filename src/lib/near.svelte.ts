// Sending files to phones and PCs nearby, and receiving from them, the way LocalSend does it.
// Receiving is off each time Decant starts, and nothing listens until somebody turns it on. What's being asked is shown by Incoming, and SendTo sends.
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow, UserAttentionType } from '@tauri-apps/api/window'
import { api, type Ask, type LanEvent, type LanStatus } from './api'
import { say } from './app.svelte'
import { share } from './near'
import { settings } from './settings.svelte'

class Near {
  status = $state.raw<LanStatus | null>(null)
  /** It's being turned on or off. */
  turning = $state(false)
  /** Somebody waits for a yes or a no. */
  ask = $state.raw<Ask | null>(null)
  /** Files on their way here. */
  coming = $state.raw<{ id: string; from: string; progress: number; stopping: boolean } | null>(null)
  /** What's about to be sent. SendTo opens for it. */
  sending = $state.raw<string[] | null>(null)
  /** What receiving was turned on with. */
  #with = ''
  get on() { return !!this.status?.on }
  get #wanted() { return JSON.stringify([settings.lanPin, settings.downloadDir]) }

  async receive(on: boolean) {
    if (this.turning) return
    this.turning = true
    this.#with = this.#wanted
    try { this.status = await api.lan.receive(on, settings.lanPin, settings.downloadDir) } catch (e) {
      say(String(e), true)
      this.status = await api.lan.status().catch(() => null)
    } finally { this.turning = false }
  }
  /** Starts over when what it was turned on with has changed. Not while something is on its way: then it's done afterwards. */
  keepUp = () => { if (this.on && !this.turning && !this.ask && !this.coming && this.#wanted !== this.#with) void this.receive(true) }
  send(paths: string[]) { if (paths.length) this.sending = paths }
  answer(a: Ask, yes: boolean) {
    if (this.ask?.id !== a.id) return // they gave up just before
    this.ask = null
    if (yes) this.coming = { id: a.id, from: a.from, progress: 0, stopping: false }
    void api.lan.answer(a.id, yes)
  }
  stop() { if (this.coming) { this.coming = { ...this.coming, stopping: true }; void api.lan.refuse(this.coming.id) } }

  hear(e: LanEvent) {
    if (e.what === 'ask') {
      this.ask = e
      getCurrentWindow().requestUserAttention(UserAttentionType.Critical).catch(() => {})
    } else if (e.what === 'gone') { if (this.ask?.id === e.id) this.ask = null; if (this.coming?.id === e.id) this.coming = null }
    else if (e.what === 'going') { if (this.coming?.id === e.id) this.coming = { ...this.coming, progress: share(e.done, e.of) } }
    else if (e.what === 'trouble') say(e.text, true)
    else {
      if (this.coming?.id === e.id) this.coming = null
      const n = e.files.length, show = n ? { label: 'Show in folder', go: () => void api.reveal(e.files[0]).catch((x) => say(String(x), true)) } : undefined
      if (e.missing) say(`${n} of ${n + e.missing} files arrived from ${e.from}.`, true, show)
      else if (e.stopped) say('The transfer was stopped.', false, show)
      else say(n === 1 ? `1 file received from ${e.from}.` : `${n} files received from ${e.from}.`, false, show)
    }
  }
}
export const near = new Near()
// The page may have been loaded again while it was on.
api.lan.status().then((s) => { if (!near.turning) near.status = s }, () => {})
listen<LanEvent>('lan', (e) => near.hear(e.payload))
