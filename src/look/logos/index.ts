// How each of the seven looks draws Decant's name. The worlds' are with them, in worlds/.
import type { LogoArt } from '../logo.ts'
import type { OwnLook } from '../looks.ts'
import glass from './glass.ts'
import plain from './plain.ts'
import paper from './paper.ts'
import deck from './deck.ts'
import clay from './clay.ts'
import pixel from './pixel.ts'
import glow from './glow.ts'

export const LOGOS: Record<OwnLook, LogoArt> = { glass, plain, paper, deck, clay, pixel, glow }
