// Worlds: styles that go further than a material. Each one lays out the tools its own way and has its own scenery, frames, icons, letters and logo.
// They come as style packs, and a pack asks for one by name as its `base`. So whatever is drawn or moves was written here, and a pack is still only data.
// This is what's small about them. The rest is fetched by kit.svelte.ts, and only for the one that's worn. Apart from the page so that it can be tested.
import type { Vessel } from '../looks.ts'
import sakura from './sakura.ts'
import ocean from './ocean.ts'
import parchment from './parchment.ts'
import stained from './stained.ts'
import atlas from './atlas.ts'
import comic from './comic.ts'
import metro from './metro.ts'
import deco from './deco.ts'
import campfire from './campfire.ts'
import polar from './polar.ts'
import eink from './eink.ts'
import decord from './decord.ts'

/** Where the tools are: down the side, hanging from the top edge, or along the bottom. */
export type Layout = 'side' | 'top' | 'dock'
/** Who drew the icons: the files in icons/. */
export const HANDS = ['brush', 'pen', 'chart', 'glass', 'lead', 'print', 'line', 'deco', 'carved', 'frost', 'ink', 'cord'] as const
export type Hand = (typeof HANDS)[number]
export type Mark = { /** A line. */ d?: string; /** A filled shape. */ f?: string; /** A line that moves. */ l?: string }
export type World = {
  name: string; round: number; layout: Layout; icons: Hand; vessel: Vessel
  /** What its titles and everything else are written in. Both are in every copy of Windows. */ display: string; ui: string
  /** Its window buttons, in 16 x 16. Left out if they're in marks.json. */ marks?: Record<'min' | 'max' | 'back' | 'shut', Mark>
}

export const WORLDS = { sakura, ocean, parchment, stained, atlas, comic, metro, deco, campfire, polar, eink, decord } satisfies Record<string, World>
export type WorldId = keyof typeof WORLDS
export const WORLD_IDS = Object.keys(WORLDS) as WorldId[]
export const isWorld = (id: string): id is WorldId => Object.hasOwn(WORLDS, id)
