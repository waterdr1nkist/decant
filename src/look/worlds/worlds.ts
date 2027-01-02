// Worlds: styles that go further than a material. Each one lays out the tools its own way and has its own scenery, frames, icons, letters and logo.
// They come as style packs, and a pack asks for one by name as its `base`. So whatever is drawn or moves was written here, and a pack is still only data.
// This is what's small about them. The rest is fetched by kit.svelte.ts, and only for the one that's worn. Apart from the page so that it can be tested.
import type { Vessel } from '../looks.ts'

/** Where the tools are: down the side, hanging from the top edge, or along the bottom. */
export type Layout = 'side' | 'top' | 'dock'
/** Who drew the icons. scripts/worlds/icons.mjs makes them from Lucide's. */
export const HANDS = ['brush', 'pen', 'chart', 'glass', 'lead', 'print'] as const
export type Hand = (typeof HANDS)[number]
export type World = {
  name: string; round: number; layout: Layout; icons: Hand; vessel: Vessel
  /** What its titles and everything else are written in. Both are in every copy of Windows. */ display: string; ui: string
}

export const WORLDS = {
  sakura: {
    name: 'Sakura', round: 6, layout: 'top', icons: 'brush',
    display: "Gabriola, 'Yu Mincho', var(--cjk), serif", ui: "Corbel, 'Segoe UI', var(--cjk), sans-serif",
    vessel: { d: 'M15.500 3h9c1.300 0 2 .8 1.700 2-.4 1.700-1.700 2.800-1.700 4.600 0 4.600 9.900 8 9.900 19.900C34.400 39.500 29.500 46 20 46S5.600 39.500 5.600 29.500C5.600 17.600 15.500 14.200 15.500 9.600c0-1.800-1.300-2.900-1.700-4.600-.3-1.200.4-2 1.700-2z', surface: 'wave' },
  },
  ocean: {
    name: 'Ocean', round: 16, layout: 'dock', icons: 'glass',
    display: "Candara, 'Segoe UI', var(--cjk), sans-serif", ui: "Candara, 'Segoe UI', var(--cjk), sans-serif",
    // A float from a fishing net: round, with a short neck.
    vessel: { d: 'M15.500 3.500h9c1.200 0 2 .8 1.900 2l-.5 5.100c0 1.200.6 2 1.700 2.600 5.600 2.800 9 8 9 14.800C36.600 38 29.300 46 20 46S3.400 38 3.400 28c0-6.800 3.400-12 9-14.800 1.100-.6 1.700-1.400 1.700-2.600l-.5-5.100c-.1-1.200.7-2 1.900-2z', surface: 'wave' },
  },
} satisfies Record<string, World>
export type WorldId = keyof typeof WORLDS
export const WORLD_IDS = Object.keys(WORLDS) as WorldId[]
export const isWorld = (id: string): id is WorldId => Object.hasOwn(WORLDS, id)
