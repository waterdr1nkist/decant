// Draws Decant's name dot by dot, for the Pixel look, and writes src/look/logos/pixel.ts: node scripts/logos/pixel.mjs
// All of it is on one grid, 13 and a half dots high: in the sidebar that makes a dot two screen pixels, in both directions.
// The D is a potion: a round flask with its cork in, and the liquid showing through.
import { writeFileSync } from 'node:fs'

const DOT = 20, HIGH = 13.5
// # is a letter, c the cork, d its darker end, and o the room in the flask.
const D = [
  '   cccd',
  '#########',
  '##########',
  '##oooooo###',
  '##ooooooo##',
  '##ooooooo##',
  '##ooooooo##',
  '##ooooooo##',
  '##ooooooo##',
  '##ooooooo##',
  '##oooooo###',
  '##########',
  '#########',
]
const NAME = [
  '',
  '',
  '                                             ##',
  '                                             ##',
  '             #####   #####  #####  ######  #####',
  '            ####### ######  ###### ####### #####',
  '            ##   ## ##          ## ##   ##  ##',
  '            ##   ## ##      ###### ##   ##  ##',
  '            ####### ##     ####### ##   ##  ##',
  '            ####### ##     ##   ## ##   ##  ##',
  '            ##      ##     ##   ## ##   ##  ##',
  '            ######  ###### ####### ##   ##  #####',
  '             #####   #####  ###### ##   ##   ####',
]

const has = (rows, x, y, marks) => marks.includes(rows[y]?.[x] ?? '.')
/** The outline of every dot that `is`, as few corners as there are, each going round with the dots on its right. */
function outline(wide, high, is, size = DOT) {
  const next = new Map(), add = (x, y, a, b) => { const k = `${x},${y}`; next.set(k, [...(next.get(k) ?? []), [a, b]]) }
  for (let y = 0; y < high; y++) for (let x = 0; x < wide; x++) if (is(x, y)) { if (!is(x, y - 1)) add(x, y, 1, 0); if (!is(x + 1, y)) add(x + 1, y, 0, 1); if (!is(x, y + 1)) add(x + 1, y + 1, -1, 0); if (!is(x - 1, y)) add(x, y + 1, 0, -1) }
  let d = ''
  while (next.size) {
    const first = next.keys().next().value; let [x, y] = first.split(',').map(Number), way = null, run = 0
    const put = () => { if (run) d += way[0] ? `h${+(way[0] * run * size).toFixed(1)}` : `v${+(way[1] * run * size).toFixed(1)}`; run = 0 }
    d += `M${+(x * size).toFixed(1)} ${+(y * size).toFixed(1)}`
    do {
      // Where two dots only touch at a corner there are two ways on: keep to the right, so that they stay two.
      const k = `${x},${y}`, ways = next.get(k), [to] = ways.splice(Math.max(0, way ? ways.findIndex(([a, b]) => a === -way[1] && b === way[0]) : 0), 1)
      if (!ways.length) next.delete(k)
      if (!way || to[0] !== way[0] || to[1] !== way[1]) { put(); way = to }
      run++; x += to[0]; y += to[1]
    } while (`${x},${y}` !== first)
    put(); d += 'z'
  }
  return d
}
const draw = (is) => outline(52, 15, is)
const path = (d, fill, more = '') => `<path fill="${fill}"${more} d="${d}"/>`
const letter = (rows, marks) => {
  const face = (x, y) => has(rows, x, y, '#'), any = (x, y) => has(rows, x, y, marks)
  return path(draw((x, y) => any(x - 1, y - 1) && !any(x, y)), '#000', ' opacity=".4"') + path(draw(face), 'currentColor') +
    // Down to the eighth row they're bright and from the eleventh on they're not, with every other dot in between.
    path(draw((x, y) => face(x, y) && (y > 9 || (y > 7 && (x + y) % 2))), 'color-mix(in oklab,currentColor 74%,var(--glass,{tile}))')
}
const ROOM = draw((x, y) => has(D, x, y, 'o'))
const flask = letter(D, '#cdo') + path(draw((x, y) => has(D, x, y, 'c')), 'var(--pour-pale)') + path(draw((x, y) => has(D, x, y, 'd')), 'var(--pour)') +
  // The light on the glass, and the shade at the bottom and on the far side of it.
  path(draw((x, y) => x === 3 && (y === 4 || y === 5)), '#fff', ' opacity=".5"') + path(draw((x, y) => has(D, x, y, 'o') && (y === 10 || !has(D, x + 1, y, 'o'))), '#000', ' opacity=".16"')
// The app's icon: a tile with its corners in steps, and one colour turning into the other in dots as large as the letter's.
const SIDE = 20, CORNER = [5, 3, 2, 1, 1], tile = (x, y) => { const a = Math.min(x, SIDE - 1 - x), b = Math.min(y, SIDE - 1 - y); return a >= 0 && b >= 0 && a >= (CORNER[b] ?? 0) }
const ORDER = [[0, 2], [3, 1]], low = (x, y) => tile(x, y) && y > 7.5 + ORDER[y % 2][x % 2] * 1.5
const TILE = path(outline(SIDE, SIDE, tile, 512 / SIDE), '{tile2}') + path(outline(SIDE, SIDE, low, 512 / SIDE), '{tile}')

// How wide the D's box is decides where the steps of its waves are: this puts one in the middle of the glass, and all of them on the grid.
const text = `import type { LogoArt } from '../logo.ts'

// Placed dot by dot in scripts/logos/pixel.mjs: change that and run it again, not this.
export default {
  box: [650 / 3, ${HIGH * DOT}], wide: ${Math.max(...NAME.map((l) => l.length)) * DOT}, wave: { high: ${DOT}, long: ${DOT * 10}, step: true },
  inside: '${ROOM}',
  back: '${path(ROOM, '#000', ' opacity=".34"')}',
  front: '${flask}',
  letters: '${letter(NAME, '#')}',
  tile: '${TILE}',
} satisfies LogoArt
`
writeFileSync(new URL('../../src/look/logos/pixel.ts', import.meta.url), text)
console.log((text.length / 1024).toFixed(1), 'KB')
