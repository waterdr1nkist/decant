// Style packs: what there is, putting one on, and taking it off again. Reading them safely is up to src/look/pack.ts.
import { open as choose } from '@tauri-apps/plugin-dialog'
import { t } from '../lang/index.svelte'
import { ALL, LOOKS, type OwnLook } from '../look/looks'
import { readPack, type Pack } from '../look/pack'
import { audition } from '../look/sound'
import { worn } from '../look/worn.svelte'
import { kit } from '../look/worlds/kit.svelte'
import { api } from './api'
import { say } from './app.svelte'
import { spread } from './feel'
import { settings } from './settings.svelte'

export type Listed = Pack & { /** Comes with Decant. */ own: boolean; installed: boolean; bytes: number }
/** What Decant's own are called, so the other languages have words for it. */
export const ABOUT: Record<string, [name: string, about: string]> = {
  'blueprint': ['Blueprint', 'White ink on drafting paper'], 'crt-terminal': ['CRT Terminal', 'Green phosphor on dark glass'], 'e-ink': ['E-Ink', 'Black on paper white, and very still'],
}
/** Whose icons it has, for showing them: a look's, or a family's. */
export const shownAs = (p: Pack): string => (p.icons === 'lucide' ? 'glass' : p.icons ?? p.base)
/** Everything that has to be fetched before it can be worn. */
const fetched = (p: Pack) => kit.get(p.base, p.icons ?? ALL[p.base].icons)

class Packs {
  all = $state.raw<Listed[]>([])
  /** Being installed, by id. */
  busy = $state<Record<string, boolean>>({})
  get here() { return this.all.filter((p) => p.installed) }
  #faces = new Map<string, FontFace>()

  /** `quiet` is for when it was just taken away on purpose. */
  async refresh(quiet = false) {
    let raw
    try { raw = await api.packs.list() } catch { return } // it's asked again later, and until then nothing changes
    this.all = raw.flatMap((r) => { const p = readPack(r); return 'trouble' in p ? [] : [{ ...p, own: r.own, installed: r.installed, bytes: r.bytes }] })
    if (!settings.pack) { worn.pack = null; return }
    const now = this.here.find((p) => p.id === settings.pack)
    if (now) {
      // An older Decant knows nothing about packs. If somebody chose another look there, that's the one they want.
      if (settings.look !== now.base) { settings.pack = worn.pack = null; return }
      await Promise.all([this.#letters(now), fetched(now)])
      if (settings.pack === now.id) worn.pack = now
      return
    }
    // It was deleted, or can't be read any more.
    this.off()
    if (!quiet) say('Your style couldn’t be found, so Decant is back to Glass.')
  }
  async #letters(p: Pack) {
    if (!p.font || this.#faces.has(p.id)) return
    try { const f = await new FontFace(`Decant ${p.id}`, await api.packs.font(p.id)).load(); document.fonts.add(f); this.#faces.set(p.id, f) } catch { /* Windows' own letters are there instead */ }
  }
  /** Puts on one of Decant's seven looks. */
  look(id: OwnLook) { spread(() => { settings.look = id; settings.round = LOOKS[id].round; settings.pack = worn.pack = null }) }
  async wear(p: Listed) {
    await Promise.all([this.#letters(p), fetched(p)])
    spread(() => { worn.pack = p; settings.pack = p.id; settings.look = p.base; settings.round = p.round })
    if (settings.sounds) void audition()
  }
  off() { settings.pack = worn.pack = null; settings.look = 'glass'; settings.round = LOOKS.glass.round }

  async install(p: Listed) {
    this.busy[p.id] = true
    try {
      await api.packs.install({ id: p.id })
      await this.refresh()
      const now = this.here.find((x) => x.id === p.id)
      if (now) say(`${now.name} is installed.`, false, { label: 'Use', go: () => void this.wear(now) })
    } catch (e) { say(String(e), true) } finally { delete this.busy[p.id] }
  }
  /** Asks for a file, looks into it, and only then keeps it and puts it on. */
  async take() {
    const path = await choose({ title: t('Import a style'), filters: [{ name: t('Styles'), extensions: ['decant-look'] }] })
    if (typeof path !== 'string') return
    try {
      const got = readPack(await api.packs.peek(path))
      if ('trouble' in got) return say(got.trouble, true)
      const id = await api.packs.install({ path })
      // One that takes another's place brings its own letters.
      const old = this.#faces.get(id)
      if (old) { document.fonts.delete(old); this.#faces.delete(id) }
      await this.refresh()
      const now = this.here.find((p) => p.id === id)
      if (!now) return say('This isn’t a Decant style.', true)
      await this.wear(now)
      say(`${now.name} is installed.`)
    } catch (e) { say(String(e), true) }
  }
  async remove(p: Listed) {
    try {
      await api.packs.remove(p.id)
      const on = settings.pack === p.id
      if (on) spread(() => this.off())
      await this.refresh(true)
      say(on ? `${p.name} was removed, so Decant is back to Glass.` : `${p.name} was removed.`)
    } catch (e) { say(String(e), true) }
  }
}
export const packs = new Packs()
