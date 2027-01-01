// The looks' own fonts. Glass's is always there, because it's the one Decant starts with. The others come when a look that uses them is put on.
import type { LookId } from './looks'

const FONTS: Partial<Record<LookId, () => Promise<unknown>>> = {
  paper: () => import('@fontsource-variable/literata/index.css'),
  clay: () => import('@fontsource-variable/nunito/index.css'),
  pixel: () => Promise.all([import('@fontsource/jersey-15/index.css'), import('@fontsource-variable/pixelify-sans/index.css')]),
  glow: () => import('@fontsource-variable/exo-2/index.css'),
}
/** Without its font a look is drawn in one from Windows, so this never fails. */
export const fonts = (look: LookId): Promise<unknown> => FONTS[look]?.().catch(() => {}) ?? Promise.resolve()
/** For where every look is shown in its own letters. */
export const everyFont = () => Promise.all((Object.keys(FONTS) as LookId[]).map(fonts))
