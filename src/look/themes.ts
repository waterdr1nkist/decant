// The colour themes. Each is one grey, one pour and one frame, chosen by eye; palette.ts works out the rest and promises the contrast.
// Greys stay close to neutral, so that photos and videos are judged against grey and the colour stays in the sidebar and on buttons.
// The pour is usually from the other side of the colour wheel: near hues for big calm surfaces, an opposite one for the small bright part.
// A blend is a frame whose light comes from a far hue, so the sidebar runs from one colour into another.
import type { Theme } from './palette.ts'

export const THEMES = {
  original: { grey: [262, 0.016], pour: [[0.8, 0.155, 73], [0.815, 0.15, 74]], frame: [264, 252, 0.086] },
  clear: { grey: [270, 0.005], pour: [[0.55, 0.205, 272], [0.565, 0.205, 272]], frame: [272, 272, 0.014] },
  smoke: { grey: [250, 0.014], pour: [[0.53, 0.105, 234], [0.83, 0.085, 222]], frame: [248, 226, 0.04] },
  porcelain: { grey: [70, 0.014], pour: [[0.56, 0.15, 36], [0.77, 0.125, 44]], frame: [62, 44, 0.032] },
  bottle: { grey: [160, 0.012], pour: [[0.81, 0.17, 84], [0.83, 0.165, 86]], frame: [160, 138, 0.084] },
  seaglass: { grey: [190, 0.012], pour: [[0.76, 0.14, 32], [0.785, 0.125, 34]], frame: [194, 174, 0.076] },
  cobalt: { grey: [264, 0.018], pour: [[0.78, 0.14, 215], [0.82, 0.13, 212]], frame: [264, 246, 0.14] },
  amethyst: { grey: [298, 0.016], pour: [[0.88, 0.17, 122], [0.89, 0.155, 121]], frame: [297, 282, 0.13] },
  damson: { grey: [336, 0.013], pour: [[0.84, 0.13, 164], [0.86, 0.12, 164]], frame: [342, 326, 0.105] },
  claret: { grey: [16, 0.012], pour: [[0.84, 0.11, 66], [0.87, 0.095, 70]], frame: [17, 4, 0.118] },
  copper: { grey: [50, 0.014], pour: [[0.78, 0.13, 232], [0.805, 0.12, 230]], frame: [46, 62, 0.092] },
  tonic: { grey: [90, 0.014], pour: [[0.66, 0.19, 28], [0.72, 0.17, 30]], frame: [98, 110, 0.07] },
  olive: { grey: [124, 0.013], pour: [[0.56, 0.18, 300], [0.79, 0.13, 304]], frame: [126, 112, 0.078] },
  aurora: { grey: [280, 0.014], pour: [[0.83, 0.15, 168], [0.86, 0.145, 168]], frame: [290, 196, 0.12] },
  sunset: { grey: [350, 0.012], pour: [[0.8, 0.15, 62], [0.82, 0.145, 64]], frame: [338, 30, 0.13] },
  tide: { grey: [236, 0.014], pour: [[0.86, 0.15, 104], [0.885, 0.15, 104]], frame: [258, 192, 0.11] },
  orchid: { grey: [310, 0.014], pour: [[0.74, 0.17, 352], [0.78, 0.155, 350]], frame: [282, 342, 0.13] },
  noir: { grey: [264, 0], pour: [[0.25, 0, 0], [0.95, 0, 0]], frame: [264, 264, 0] },
  neon: { grey: [220, 0.012], pour: [[0.56, 0.22, 352], [0.765, 0.185, 350]], frame: [196, 196, 0.1] },
} as const satisfies Record<string, Theme>

export type ThemeId = keyof typeof THEMES
export const QUIET: ThemeId[] = ['original', 'clear', 'smoke', 'porcelain']
export const COLOURED: ThemeId[] = ['bottle', 'seaglass', 'cobalt', 'amethyst', 'damson', 'claret', 'copper', 'tonic', 'olive']
/** One colour running into another. */
export const BLENDS: ThemeId[] = ['aurora', 'sunset', 'tide', 'orchid']
/** At their best on a black screen, where only the lit parts show. */
export const FOR_OLED: ThemeId[] = ['noir', 'neon']

/** Themes that have gone, and what comes closest now. Never remove a line: someone may still have it saved. */
export const RETIRED: Record<string, { theme: ThemeId; accent?: string }> = {
  lagoon: { theme: 'seaglass', accent: '#ffd152' },
}
