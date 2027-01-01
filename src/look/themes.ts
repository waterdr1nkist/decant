// The colour themes. Each is one grey, one pour and one frame, chosen by eye; palette.ts works out the rest and promises the contrast.
// Three quiet ones first, because that's what most people keep, then nine with a colour of their own, then two made for black screens.
// The pour is usually from the other side of the colour wheel: near hues for big calm surfaces, an opposite one for the small bright part.
import type { Theme } from './palette.ts'

export const THEMES = {
  clear: { grey: [264, 0.004], pour: [[0.55, 0.2, 259], [0.775, 0.12, 250]], frame: [264, 264, 0.012] },
  smoke: { grey: [248, 0.02], pour: [[0.53, 0.095, 234], [0.83, 0.075, 222]], frame: [246, 224, 0.036] },
  porcelain: { grey: [72, 0.016], pour: [[0.56, 0.14, 38], [0.765, 0.11, 46]], frame: [66, 48, 0.026] },
  bottle: { grey: [158, 0.016], pour: [[0.8, 0.16, 76], [0.81, 0.155, 78]], frame: [158, 130, 0.07] },
  seaglass: { grey: [190, 0.016], pour: [[0.845, 0.115, 84], [0.87, 0.1, 86]], frame: [192, 168, 0.064] },
  cobalt: { grey: [264, 0.024], pour: [[0.8, 0.135, 56], [0.82, 0.125, 60]], frame: [263, 240, 0.12] },
  amethyst: { grey: [298, 0.022], pour: [[0.87, 0.15, 120], [0.885, 0.135, 119]], frame: [298, 275, 0.11] },
  damson: { grey: [334, 0.018], pour: [[0.84, 0.125, 162], [0.86, 0.115, 162]], frame: [338, 318, 0.09] },
  claret: { grey: [16, 0.016], pour: [[0.865, 0.095, 76], [0.885, 0.08, 78]], frame: [14, 350, 0.1] },
  copper: { grey: [54, 0.02], pour: [[0.78, 0.125, 232], [0.8, 0.115, 230]], frame: [44, 62, 0.082] },
  tonic: { grey: [84, 0.02], pour: [[0.79, 0.13, 174], [0.81, 0.125, 174]], frame: [72, 90, 0.066] },
  olive: { grey: [112, 0.02], pour: [[0.55, 0.17, 296], [0.79, 0.12, 300]], frame: [114, 96, 0.064] },
  noir: { grey: [264, 0], pour: [[0.25, 0, 0], [0.95, 0, 0]], frame: [264, 264, 0] },
  neon: { grey: [220, 0.012], pour: [[0.56, 0.22, 352], [0.765, 0.185, 350]], frame: [196, 196, 0.1] },
} as const satisfies Record<string, Theme>

export type ThemeId = keyof typeof THEMES
export const QUIET: ThemeId[] = ['clear', 'smoke', 'porcelain']
export const COLOURED: ThemeId[] = ['bottle', 'seaglass', 'cobalt', 'amethyst', 'damson', 'claret', 'copper', 'tonic', 'olive']
/** At their best on a black screen, where only the lit parts show. */
export const FOR_OLED: ThemeId[] = ['noir', 'neon']

/** Themes that have gone, and what comes closest now. Never remove a line: someone may still have it saved. */
export const RETIRED: Record<string, { theme: ThemeId; accent?: string }> = {
  lagoon: { theme: 'seaglass', accent: '#ffd152' },
}
