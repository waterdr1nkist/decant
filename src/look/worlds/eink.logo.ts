// E-Ink's logo. The letters of a book, with thick and thin strokes and feet that grow out of them. The D is the initial of a chapter, cut from one solid piece, and the hole in it is a bottle.
import type { LogoArt } from '../logo'

const D = 'M0 0H150C258 0 314 72 314 172S258 344 150 344H0V330C26 327 34 318 34 296V48C34 26 26 17 0 14Z'
/** The bottle, and the same a hair larger for the liquid. */
const HOLE = 'M140 30V84C140 118 92 118 92 168V272C92 304 108 318 136 318H184C216 318 240 300 240 262V168C240 118 192 118 192 84V30Z'
const WET = 'M138 28H194V84C194 116 242 116 242 168V262C242 302 217 320 184 320H136C107 320 90 305 90 272V168C90 116 138 116 138 84Z'
/** Specks of paper in the liquid: every other one near the top, and every fourth deeper down. */
const specks = (() => {
  let d = ''
  for (let y = 0; y < 21; y++) for (let x = 0; x < 11; x++) if (y < 13 ? (x + y) % 2 === 0 : x % 2 === 0 && y % 2 === 0) d += `M${90 + x * 14} ${28 + y * 14}h14v14h-14z`
  return d
})()
/** e, c, a, n and t, each with where it starts. */
const LETTERS: [number, string][] = [
  [338, 'M188 232C188 158 158 108 102 108C44 108 2 158 2 230C2 302 46 348 108 348C146 348 172 332 190 304L178 294C164 314 146 323 122 323C80 323 52 292 50 232ZM52 214C54 162 72 126 101 126C130 126 146 160 147 214Z'],
  [546, 'M104 108C44 108 0 160 0 230C0 300 42 348 104 348C140 348 166 330 182 302L170 293C157 312 140 322 118 322C78 322 50 286 50 226C50 166 72 125 106 125C118 125 126 130 126 142C126 150 121 156 121 167C121 183 133 193 149 193C165 193 176 182 176 164C176 132 148 108 104 108Z'],
  [744, 'M158 186V294C158 312 163 322 176 322C184 322 190 318 196 312L204 322C194 338 178 348 158 348C134 348 118 336 113 312C98 336 76 348 52 348C20 348 0 328 0 296C0 252 44 230 110 216V182C110 146 98 125 74 125C60 125 51 131 51 142C51 150 55 156 55 167C55 182 44 191 29 191C14 191 4 180 4 164C4 132 38 108 84 108C134 108 158 134 158 186ZM110 234C70 244 48 260 48 290C48 308 58 318 74 318C90 318 104 308 110 294Z'],
  [956, 'M0 128C24 124 50 116 70 106H80V146C98 122 124 108 150 108C186 108 204 130 204 172V300C204 322 212 328 238 330V344H126V330C150 328 158 322 158 300V182C158 152 148 138 126 138C108 138 92 148 80 164V300C80 322 88 328 112 330V344H0V330C26 328 34 322 34 300V168C34 148 26 142 0 142Z'],
  [1202, 'M90 112H146V132H90V284C90 308 98 320 116 320C128 320 138 314 146 304L156 313C144 336 124 348 98 348C62 348 44 328 44 290V132H4V120C34 114 56 88 70 46H90Z'],
]
// As an app icon it's always ink on paper. There, --eink-mark isn't set, and neither is the page's colour.
const INK = 'var(--eink-mark, #1b1b19)'

export default {
  box: [314, 348], wide: 1360, inside: WET, wave: { high: 0, long: 400 },
  front: `<path d="${specks}" fill="var(--bg, #f3f2ec)"/><path d="${D}${HOLE}" fill="${INK}" fill-rule="evenodd"/>`,
  letters: LETTERS.map(([x, d]) => `<path transform="translate(${x} 0)" d="${d}" fill="${INK}" fill-rule="evenodd"/>`).join(''),
  tile: `<path d="M0 0h512v512H0z" fill="#f3f2ec"/><path d="${Array.from({ length: 16 }, (_, y) => Array.from({ length: 32 }, (_, x) => ((x + y) % 2 || (y < 6 && (x % 4 || y % 4)) || (y < 11 && y % 2) ? '' : `M${x * 16} ${256 + y * 16}h16v16h-16z`)).join('')).join('')}" fill="#1b1b19" opacity=".16"/>`,
} satisfies LogoArt
