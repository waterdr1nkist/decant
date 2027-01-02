// Everything a look is, besides its block in looks.css. The seven here change materials, icons, jars, sounds and movement, never layout, wording, sizes
// or shortcuts, and any of them goes with any theme and any mode. The worlds, which come as style packs, go further: see worlds/worlds.ts.
import type { Voice } from './voice'
import { WORLD_IDS, WORLDS, type Hand, type Layout, type WorldId } from './worlds/worlds'
import clay from './voices/clay'
import deck from './voices/deck'
import glass from './voices/glass'
import glow from './voices/glow'
import paper from './voices/paper'
import pixel from './voices/pixel'
import plain from './voices/plain'

export type Vessel = { /** The outline, in 40 x 48. */ d: string; surface: 'wave' | 'flat' | 'step' }
export type Look = { name: string; about: string; /** Corner rounding it's drawn for. */ round: number; voice: Voice; /** Who drew its icons: the families in icons.json, or a world's own. None is Lucide's. */ icons?: 'plain' | 'pixel' | 'paper' | 'deck' | 'clay' | Hand; vessel: Vessel; /** Down the side, if it says nothing. */ layout?: Layout }

const FLASK = 'M13 3h14a2 2 0 0 1 2 2v3.5c0 1-.6 1.6-1.2 2.2C30 13 34 15 34 21v20a5 5 0 0 1-5 5H11a5 5 0 0 1-5-5V21c0-6 4-8 6.2-10.3C11.6 10.100 11 9.500 11 8.500V5a2 2 0 0 1 2-2z'
export const LOOKS = {
  glass: { name: 'Glass', about: 'Coloured glass and liquid', round: 10, voice: glass, vessel: { d: FLASK, surface: 'wave' } },
  plain: { name: 'Plain', about: 'Flat and quiet, like Windows', round: 5, voice: plain, icons: 'plain', vessel: { d: 'M10 7h20a4 4 0 0 1 4 4v31a4 4 0 0 1-4 4H10a4 4 0 0 1-4-4V11a4 4 0 0 1 4-4z', surface: 'flat' } },
  paper: { name: 'Paper', about: 'Ink, pencil and a marker pen', round: 4, voice: paper, icons: 'paper', vessel: { d: 'M13 3.200c4.500-.5 9.500.3 14.200-.1 1.300 0 2 .9 1.900 2.100l-.2 3.400c0 1-.7 1.700-1.100 2.300 2.400 2 6.300 4.300 6.100 10.300.3 6.500-.2 13.200.1 19.700 0 3-2 5.100-5 5.100-6 .3-12-.2-18.100.1-2.900 0-4.900-2.200-4.900-5.100.2-6.600-.3-13.300 0-19.900.1-6.100 4-7.900 6.200-10.300-.5-.7-1.100-1.400-1.200-2.300l.1-3.300c0-1.200.8-1.900 1.900-2z', surface: 'wave' } },
  deck: { name: 'Deck', about: 'Hi-fi keys, metal and lamps', round: 4, voice: deck, icons: 'deck', vessel: { d: 'M8 6h24a2 2 0 0 1 2 2v36a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2z', surface: 'flat' } },
  clay: { name: 'Clay', about: 'Soft, round and squashy', round: 18, voice: clay, icons: 'clay', vessel: { d: 'M13 4h14c2.400 0 3.600 1.500 3.600 3.200 0 1.900-1.300 3-1.300 4 0 2.200 6.700 4.300 6.700 14.800C36 39 30.500 46 20 46S4 39 4 26C4 15.500 10.700 13.400 10.700 11.200c0-1-1.300-2.100-1.300-4C9.400 5.500 10.600 4 13 4z', surface: 'wave' } },
  pixel: { name: 'Pixel', about: 'Square, stepped and beepy', round: 0, voice: pixel, icons: 'pixel', vessel: { d: 'M12 2h16v2h2v6h-2v2h2v2h2v2h2v26h-2v2h-2v2H10v-2H8v-2H6V16h2v-2h2v-2h2v-2h-2V4h2z', surface: 'step' } },
  glow: { name: 'Glow', about: 'Lit tubes in the dark', round: 12, voice: glow, vessel: { d: FLASK, surface: 'wave' } },
} satisfies Record<string, Look>
export type OwnLook = keyof typeof LOOKS
export type LookId = OwnLook | WorldId
/** The seven and the worlds. A world has Glass's sounds wherever its pack brings none. */
export const ALL = { ...LOOKS, ...Object.fromEntries(WORLD_IDS.map((id) => [id, { ...WORLDS[id], about: '', voice: glass }])) } as unknown as Record<LookId, Look>
