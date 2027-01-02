// The heavy parts of a world: its style sheet, its scenery, its icons and its logo. They're fetched when it's put on, and are there before anything of it is shown.
// Files are found by their names, so a world is added by adding them: `atlas.css`, `Atlas.svelte` behind the page, `AtlasFront.svelte` in the sidebar
// behind its buttons, and `atlas.logo.ts`. Only the css has to be there.
import type { Component } from 'svelte'
import type { LogoArt } from '../logo'
import type { Hand, WorldId } from './worlds'
import { isWorld } from './worlds'

export type Drawings = { box: number; draw: Record<string, string> }
type Scene = { default: Component }
const SHEETS = import.meta.glob(['./*.css', '!./*.art.css', '!./flat.css']), SCENES = import.meta.glob<Scene>('./*.svelte')
const LOGOS = import.meta.glob<{ default: LogoArt }>('./*.logo.ts'), ICONS = import.meta.glob<{ default: unknown }>('./icons/*.json')

class Kit {
  back = $state.raw<Partial<Record<WorldId, Component>>>({})
  front = $state.raw<Partial<Record<WorldId, Component>>>({})
  logos = $state.raw<Partial<Record<WorldId, LogoArt>>>({})
  icons = $state.raw<Partial<Record<Hand, Drawings>>>({})
  /** Goes up by one whenever a job has finished well. See ondone in moves.svelte.ts. */
  done = $state(0)
  async logo(look: WorldId) { const get = LOGOS[`./${look}.logo.ts`]; if (get && !this.logos[look]) { const m = await get(); this.logos = { ...this.logos, [look]: m.default } } }
  /** Fetches what a look and a family of icons need. Whatever doesn't arrive is left out, so this never fails. */
  async get(look: string, hand?: string | null) {
    const has: Promise<unknown>[] = [], drawn = ICONS[`./icons/${hand}.json`]
    if (drawn && !this.icons[hand as Hand]) has.push(drawn().then((m) => { this.icons = { ...this.icons, [hand as Hand]: m.default as Drawings } }))
    if (isWorld(look)) {
      const name = look[0].toUpperCase() + look.slice(1), back = SCENES[`./${name}.svelte`], front = SCENES[`./${name}Front.svelte`]
      has.push(SHEETS[`./${look}.css`]?.(), this.logo(look))
      if (back && !this.back[look]) has.push(back().then((m) => { this.back = { ...this.back, [look]: m.default } }))
      if (front && !this.front[look]) has.push(front().then((m) => { this.front = { ...this.front, [look]: m.default } }))
    }
    await Promise.allSettled(has)
  }
}
export const kit = new Kit()
