// Writes the logo's files from the same drawing the app uses: node scripts/app-icon.mjs <empty folder>
// Leaves src/assets/logo.svg and wordmark.svg here, and one page per size in the folder, to be photographed by a browser and packed into src-tauri/icons.
import { writeFileSync } from 'node:fs'
import { FAR, FILLED, LETTERS, NEAR, RIM, WIDE } from '../src/look/logo.ts'
import { TILES } from '../src/look/tiles.ts'

const to = process.argv[2]
const svg = TILES.clear.draw('a', {})
writeFileSync('src/assets/logo.svg', svg + '\n')
// The name for the project page: dark on a light page and light on a dark one, in the colours of Clear.
const ink = '<style>.w{fill:none;stroke:#1d1e23;stroke-linejoin:round}.g{fill:#1d1e23}@media(prefers-color-scheme:dark){.w{stroke:#eceef2}.g{fill:#eceef2}}</style>'
const stops = '<stop stop-color="#a4bdff"/><stop offset=".42" stop-color="#5063ec"/><stop offset="1" stop-color="#3735ba"/>'
writeFileSync('src/assets/wordmark.svg', `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${WIDE} 344" role="img" aria-label="Decant">${ink}<defs><clipPath id="v"><path d="${FILLED}"/></clipPath><linearGradient id="l" x1="0" y1="140" x2="0" y2="344" gradientUnits="userSpaceOnUse">${stops}</linearGradient></defs><path class="g" d="${RIM}" fill-rule="evenodd"/><g clip-path="url(#v)"><path d="${FAR}" fill="#3735ba" opacity=".78"/><path d="${NEAR}" fill="url(#l)"/></g>${LETTERS.map((l) => `<path class="w" stroke-width="${l.w}" d="${l.d}"/>`).join('')}</svg>\n`)
// At 16 pixels the mark needs all the room it can get.
const grown = (k) => svg.replace('<g transform="translate(104 84)">', `<g transform="translate(256 256) scale(${k}) translate(-152 -172)">`)
if (to) for (const [n, k] of [[1024, 1], [256, 1], [64, 1.08], [48, 1.12], [32, 1.2], [24, 1.26], [16, 1.32]]) writeFileSync(`${to}/${n}.html`, `<!doctype html><style>html,body{margin:0;background:transparent}svg{display:block;width:${n}px;height:${n}px}</style>${k === 1 ? svg : grown(k)}`)
