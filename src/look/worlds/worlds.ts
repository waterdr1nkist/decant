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
  parchment: {
    name: 'Parchment', round: 3, layout: 'side', icons: 'pen',
    display: "'Segoe Script', 'Segoe Print', var(--cjk), cursive", ui: "'Segoe Print', var(--cjk), 'Segoe UI', cursive",
    // An apothecary's bottle, drawn by hand.
    vessel: { d: 'M13.800 3.300C17.900 2.700 22 3.400 26.300 3.100 27.700 3.100 28.100 4.400 27.800 5.500 27.500 6.700 26 6.800 25.400 7.700 24.700 9.500 25.300 11.400 25 13.400 30.200 14.900 34.900 17.200 35.100 22.800 35.500 28.700 34.800 34.800 35.300 40.800 35.300 43.900 33.300 45.700 30.200 45.600 23.500 45.900 16.700 45.400 10 45.800 6.800 45.800 4.900 44 4.900 40.900 5.200 34.700 4.600 28.600 4.900 22.500 5.300 17 10.200 15 15 13.500 14.700 11.500 15.200 9.500 14.600 7.800 14 6.800 12.500 6.800 12.200 5.600 11.900 4.400 12.500 3.500 13.800 3.300z', surface: 'wave' },
  },
} satisfies Record<string, World>
export type WorldId = keyof typeof WORLDS
export const WORLD_IDS = Object.keys(WORLDS) as WorldId[]
export const isWorld = (id: string): id is WorldId => Object.hasOwn(WORLDS, id)
