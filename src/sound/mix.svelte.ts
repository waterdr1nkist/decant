import { api, type MediaInfo } from '../lib/api'
import { say } from '../lib/app.svelte'
import { Reel } from '../lib/reel.svelte'

let next = 1
export class Piece {
  id = next++
  start = $state(0)
  end = $state(0)
  /** In decibels. */
  gain = $state(0)
  /** How loud each of a thousand moments is, from 0 to 255. */
  wave = $state.raw<Uint8Array | null>(null)
  constructor(public path: string, public name: string, public info: MediaInfo) {
    this.end = info.duration
    api.soundWave(path, info.duration).then((b) => (this.wave = new Uint8Array(b)), () => {})
  }
  get length() { return this.end - this.start }
  setStart(t: number) { this.start = Math.min(Math.max(0, t), this.end - 0.1) }
  setEnd(t: number) { this.end = Math.max(Math.min(this.info.duration, t), this.start + 0.1) }
}
class Mix extends Reel<Piece> {
  async add(files: { path: string; name: string }[]) {
    for (const f of files) {
      try {
        const info = await api.probeMedia(f.path)
        if (!info.audio || !info.duration) throw `${f.name} has no audio track.`
        this.all.push(new Piece(f.path, f.name, info))
      } catch (e) { say(String(e), true) }
    }
  }
}
export const mix = new Mix()
