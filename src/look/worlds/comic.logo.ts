// The name on the cover: cut letters, leant over, inked all round, with a hard shadow and their lower half in dots. The D's counter is the vessel, and what's in it has splashed over the top.
// The shapes come from scripts/worlds/comic.mjs. Their classes are there so that comic.css can print them in each tone's own inks.
import type { LogoArt } from '../logo'
// The attribute is for Node, which runs the tests.
import drawn from './comic.json' with { type: 'json' }

const { logo } = drawn

const INK = '#17130d', YELLOW = '#ffd21f', RED = '#e02d26'
const drop = (d: string) => `<path class="co-drop" transform="translate(16 18)" fill="${INK}" stroke="${INK}" stroke-width="40" stroke-miterlimit="3" d="${d}"/>`
const line = (d: string, wide: number) => `<path class="co-line" fill="none" stroke="${INK}" stroke-width="${wide}" stroke-miterlimit="3" d="${d}"/>`
/** The face of the letters, and the dots on it. `cut` is the name of the shape that keeps the dots in. */
const face = (d: string, cut: string, dots: string) => `<clipPath id="${cut}"><path clip-rule="evenodd" d="${d}"/></clipPath><path class="co-face" fill="${YELLOW}" fill-rule="evenodd" d="${d}"/><g class="co-dots" clip-path="url(#${cut})" fill="none" stroke="${RED}" stroke-linecap="round">${dots}</g>`
const wet = (d: string) => `<path class="co-line" fill="none" stroke="${INK}" stroke-width="26" stroke-linejoin="round" d="${d}"/><path fill="var(--pour)" d="${d}"/>`

export default {
  box: [330, 344], wide: logo.wide, inside: logo.room, wave: { high: 26, long: 236 },
  back: `${drop(logo.d)}<path class="co-empty" fill="#fffdf6" d="${logo.room}"/>`,
  front: `${line(logo.d, 42)}${line(logo.hole, 26)}${face(logo.d + logo.hole, '{id}d', logo.less)}<path fill="none" stroke="#fff" stroke-width="11" stroke-linecap="round" d="${logo.shine}"/>${wet(logo.first)}`,
  letters: `${wet(logo.splash)}${drop(logo.word)}${line(logo.word, 42)}${face(logo.word, '{id}w', logo.dots)}`,
  tile: logo.tile,
} satisfies LogoArt
