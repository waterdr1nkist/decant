// The heavy parts of a world: its style sheet, its scenery and its icons. They're fetched when it's put on, and are there before anything of it is shown.
import type { Component } from 'svelte'
import type { Hand, WorldId } from './worlds'
import { isWorld } from './worlds'

export type Drawings = { box: number; draw: Record<string, string> }
/** `front` is part of the sidebar, behind its buttons. `back` is behind the whole page. */
type Parts = { sheet: () => Promise<unknown>; back?: () => Promise<{ default: Component }>; front?: () => Promise<{ default: Component }> }
const PARTS: Record<WorldId, Parts> = {
  sakura: { sheet: () => import('./sakura.css'), back: () => import('./Sakura.svelte') },
  ocean: { sheet: () => import('./ocean.css'), back: () => import('./Ocean.svelte'), front: () => import('./OceanFront.svelte') },
  parchment: { sheet: () => import('./parchment.css'), back: () => import('./Parchment.svelte') },
}
const ICONS: Record<Hand, () => Promise<{ default: unknown }>> = {
  brush: () => import('./brush.json'), pen: () => import('./pen.json'), chart: () => import('./chart.json'), glass: () => import('./glass.json'), lead: () => import('./lead.json'), print: () => import('./print.json'),
}

class Kit {
  back = $state.raw<Partial<Record<WorldId, Component>>>({})
  front = $state.raw<Partial<Record<WorldId, Component>>>({})
  icons = $state.raw<Partial<Record<Hand, Drawings>>>({})
  /** Fetches what a look and a family of icons need. Whatever doesn't arrive is left out, so this never fails. */
  async get(look: string, hand?: string | null) {
    const has: Promise<unknown>[] = []
    if (hand && Object.hasOwn(ICONS, hand) && !this.icons[hand as Hand]) has.push(ICONS[hand as Hand]().then((m) => { this.icons = { ...this.icons, [hand]: m.default } }))
    if (isWorld(look)) {
      const p = PARTS[look]
      has.push(p.sheet())
      if (p.back && !this.back[look]) has.push(p.back().then((m) => { this.back = { ...this.back, [look]: m.default } }))
      if (p.front && !this.front[look]) has.push(p.front().then((m) => { this.front = { ...this.front, [look]: m.default } }))
    }
    await Promise.allSettled(has)
  }
}
export const kit = new Kit()
