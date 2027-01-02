// Glass: the mark everyone knows, with a wall you can see into. The outside of the D is the same line as the letters. Inside that is a thinner layer of
// clear glass, and the liquid stands behind it, so the glass takes on its colour wherever it's wet.
import { CLASSIC, LETTERS, VESSEL, type LogoArt } from '../logo.ts'

/** The outline of the D, this far in from its edge. */
const wall = (t: number) => `M${t} 58a${58 - t} ${58 - t} 0 0 1 ${58 - t}-${58 - t}h78a${172 - t} ${172 - t} 0 0 1 0 ${344 - 2 * t}h-78a${58 - t} ${58 - t} 0 0 1-${58 - t}-${58 - t}z`
const WALL = 35, HOLE = 47
const ring = (from: number, to: number) => (from ? wall(from) : VESSEL) + wall(to)
/** Light or shade that runs out along a line: each stop is how far along, and how strong. */
const fade = (id: string, [x1, y1, x2, y2]: number[], colour: string, ...stops: [at: number, strong: number][]) =>
  `<linearGradient id="{id}${id}" x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" gradientUnits="userSpaceOnUse">${stops.map(([at, strong]) => `<stop offset="${at}" stop-color="${colour}" stop-opacity="${strong}"/>`).join('')}</linearGradient>`
/** The same light on everything that's solid. It stays thin, because the ink can be dark as well as pale: at its brightest it's a quarter of the way to white,
    so an edge never dissolves into the page. */
const light = (id: string, line: number[]) => fade(`${id}-light`, line, '#fff', [0, 0.24], [0.5, 0]) + fade(`${id}-shade`, line, '#000', [0.5, 0], [1, 0.1])
const STROKES = LETTERS.map((l) => `<path stroke-width="${l.w}" d="${l.d}"/>`).join('')

export default {
  ...CLASSIC,
  inside: wall(WALL - 2),
  back: fade('-air', [60, 30, 220, 314], 'currentColor', [0, 0.24], [1, 0.1]) + `<path d="${wall(WALL - 2)}" fill="url(#{id}-air)"/>`,
  front:
    // The shade the wall throws on what's inside. A few soft lines on top of each other do what a blur would, and cost nothing.
    `<clipPath id="{id}-in"><path d="${wall(HOLE)}"/></clipPath><g clip-path="url(#{id}-in)" fill="none" stroke="#000" stroke-opacity=".05">${[26, 21, 16, 11, 6].map((w) => `<path d="${wall(HOLE)}" stroke-width="${w}"/>`).join('')}</g>` +
    // The clear layer, with a dark hair where the two meet and a bright one on the side away from the light.
    fade('-lip', [90, 60, 250, 300], '#fff', [0, 0.1], [0.5, 0.2], [1, 1]) + `<path d="${ring(WALL, HOLE)}" fill="#fff" fill-opacity=".4" fill-rule="evenodd"/><path d="${ring(WALL, WALL + 3.5)}" fill="#000" fill-opacity=".2" fill-rule="evenodd"/><path d="${ring(HOLE - 4, HOLE)}" fill="url(#{id}-lip)" fill-rule="evenodd"/>` +
    light('-wall', [70, 0, 180, 344]) + ['currentColor', 'url(#{id}-wall-light)', 'url(#{id}-wall-shade)'].map((c) => `<path d="${ring(0, WALL)}" fill="${c}" fill-rule="evenodd"/>`).join('') +
    // The light from a window, down one shoulder.
    fade('-beam', [176, 60, 236, 168], '#fff', [0, 0.95], [1, 0.7]) + '<path d="M156.6 75.2A99 99 0 0 1 227.8 134.9M234.5 161.7A99 99 0 0 1 234.7 164.2" fill="none" stroke="url(#{id}-beam)" stroke-width="12" stroke-linecap="round"/>',
  // Letters are strokes that lie over each other, and light put on one by one would show twice where they meet. So it goes over all of them at once.
  letters: light('-ink', [0, 50, 0, 344]) + `<mask id="{id}-name" maskUnits="userSpaceOnUse" x="320" y="0" width="1120" height="360"><g fill="none" stroke="#fff" stroke-linejoin="round">${STROKES}</g></mask><g fill="none" stroke="currentColor" stroke-linejoin="round">${STROKES}</g>` +
    `<g mask="url(#{id}-name)"><path d="M320 0h1120v360H320z" fill="url(#{id}-ink-light)"/><path d="M320 0h1120v360H320z" fill="url(#{id}-ink-shade)"/></g>`,
  tile: '<linearGradient id="{id}-a" x1="0" y1="0" x2=".7" y2="1"><stop stop-color="{tile2}"/><stop offset="1" stop-color="{tile}"/></linearGradient><radialGradient id="{id}-s" cx=".3" cy="-.1" r=".8"><stop stop-color="#fff" stop-opacity=".2"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient><path d="M0 0h512v512H0z" fill="url(#{id}-a)"/><path d="M0 0h512v512H0z" fill="url(#{id}-s)"/>',
} satisfies LogoArt
