// Style packs: what there is, putting one on, and taking it off again. Reading them safely is up to src/look/pack.ts.
import { open as choose } from '@tauri-apps/plugin-dialog'
import { t } from '../lang/index.svelte'
import { ALL, LOOKS, type LookId, type OwnLook } from '../look/looks'
import { LETTERS, readPack, type Pack } from '../look/pack'
import { audition } from '../look/sound'
import { worn } from '../look/worn.svelte'
import { kit } from '../look/worlds/kit.svelte'
import { isWorld, WORLDS } from '../look/worlds/worlds'
import { api } from './api'
import { addons } from './addons.svelte'
import { app, say } from './app.svelte'
import { spread } from './feel'
import { settings } from './settings.svelte'
import { sift } from './sift.svelte'

export type Listed = Pack & { /** Comes with Decant. */ own: boolean; installed: boolean; bytes: number }
/** What Decant's own are called, so the other languages have words for it. */
export const ABOUT: Record<string, [name: string, about: string]> = {
  'sakura': ['Sakura', 'Tools on a shop curtain, brush strokes and falling blossom'], 'ocean': ['Ocean', 'Tools float on the waves above a living reef'], 'parchment': ['Parchment', 'An old book with a map, all drawn by hand'],
  'stained': ['Stained Glass', 'A leaded window that casts coloured light on stone'], 'atlas': ['Star Atlas', 'Your tools form a constellation on an engraved star chart'], 'comic': ['Comic', 'Inked panels, halftone dots and tools that burst out'],
  'metro': ['Metro', 'Every tool is a station, and a train takes you there'], 'deco': ['Art Deco', 'Brass and black lacquer, with a lift’s needle to show where you are'], 'campfire': ['Campfire', 'A signpost in a forest clearing, lit by the fire'],
  'polar': ['Northern Lights', 'Blocks of ice under a moving aurora'], 'e-ink': ['E-Ink', 'Like an e-reader: paper-white, crisp and very still'],
  'decord': ['Decord', 'Server rail, channel list and Blurple buttons'],
}
/** What they were based on before, in versions that had them already. */
const WAS: Record<string, LookId> = { 'e-ink': 'plain' }
/** No longer there. Whoever wore one is told what happened to it. */
const RETIRED: Record<string, string> = { 'blueprint': 'Blueprint', 'crt-terminal': 'CRT Terminal' }
/** What its name is written in: its own letters, or those of the world it's based on. */
export const lettersOf = (p: Pack) => (p.letters ? LETTERS[p.letters] : isWorld(p.base) ? WORLDS[p.base].display : undefined)
/** Everything that has to be fetched before it can be worn. */
const fetched = (p: Pack) => kit.get(p.base, p.icons ?? ALL[p.base].icons)

class Packs {
  all = $state.raw<Listed[]>([])
  /** Being installed, by id. */
  busy = $state<Record<string, boolean>>({})
  get here() { return this.all.filter((p) => p.installed) }
  #faces = new Map<string, FontFace>()
  #pick = 0

  /** `quiet` is for when it was just taken away on purpose. */
  async refresh(quiet = false) {
    let raw
    try { raw = await api.packs.list() } catch { return } // it's asked again later, and until then nothing changes
    this.all = raw.flatMap((r) => { const p = readPack(r); return 'trouble' in p ? [] : [{ ...p, own: r.own, installed: r.installed, bytes: r.bytes }] })
    if (!settings.pack) { worn.pack = null; return }
    const now = this.here.find((p) => p.id === settings.pack)
    if (now) {
      // An older Decant knows nothing about packs. If somebody chose another look there, that's the one they want.
      if (settings.look !== now.base) { if (now.own && WAS[now.id] === settings.look) { settings.look = now.base; settings.round = now.round } else { settings.pack = worn.pack = null; return } }
      await Promise.all([this.#letters(now), fetched(now)])
      if (settings.pack === now.id) worn.pack = now
      return
    }
    // It was deleted, or can't be read any more.
    const gone = RETIRED[settings.pack]
    this.off()
    if (quiet) return
    if (gone) say(`${gone} is no longer part of Decant. There are new styles in Add-ons.`, false, { label: 'See them', go: () => this.show() })
    else say('Your style couldn’t be found, so Decant is back to Glass.')
  }
  async #letters(p: Pack) {
    if (!p.font || this.#faces.has(p.id)) return
    try { const f = await new FontFace(`Decant ${p.id}`, await api.packs.font(p.id)).load(); document.fonts.add(f); this.#faces.set(p.id, f) } catch { /* Windows' own letters are there instead */ }
  }
  /** Puts on one of Decant's seven looks. */
  look(id: OwnLook) { this.#pick++; spread(() => { settings.look = id; settings.round = LOOKS[id].round; settings.pack = worn.pack = null }, id) }
  async wear(p: Listed, turn = ++this.#pick) {
    await Promise.all([this.#letters(p), fetched(p)])
    if (turn !== this.#pick) return
    spread(() => { worn.pack = p; settings.pack = p.id; settings.look = p.base; settings.round = p.round }, p.base)
    if (settings.sounds) void audition()
  }
  /** Where the styles are. */
  show() { addons.filter = 'styles'; sift.typed = ''; sift.tab = 'addons'; app.view = 'settings' }
  off() { this.#pick++; settings.pack = worn.pack = null; settings.look = 'glass'; settings.round = LOOKS.glass.round }

  /** Puts on one that may not be installed yet. Decant's own join the others in Appearance when they're first used. What was on before is one press away, unless it's `quiet`. */
  async use(p: Listed, quiet = false) {
    const turn = ++this.#pick
    const { look, pack, round, pour } = settings, before = worn.pack
    this.busy[p.id] = true
    try {
      if (!p.installed) { await api.packs.install({ id: p.id }); await this.refresh() }
      if (turn !== this.#pick) return
      const now = this.here.find((x) => x.id === p.id)
      if (!now) return
      await this.wear(now, turn)
      if (turn !== this.#pick) return
      if (!quiet) say(`${t(now.name)} is in use.`, false, { label: 'Undo', go: () => { if (settings.pack === now.id) spread(() => { worn.pack = before; Object.assign(settings, { look, pack, round, pour }) }, look) } }, 8000)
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
      const old = this.#faces.get(p.id)
      if (old) { document.fonts.delete(old); this.#faces.delete(p.id) }
      const on = settings.pack === p.id
      if (on) spread(() => this.off())
      await this.refresh(true)
      say(on ? `${p.name} was removed, so Decant is back to Glass.` : `${p.name} was removed.`)
    } catch (e) { say(String(e), true) }
  }
}
export const packs = new Packs()
