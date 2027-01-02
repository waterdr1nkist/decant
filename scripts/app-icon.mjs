// Writes the logo's files from the same drawing the app uses: node scripts/app-icon.mjs <empty folder>
// Leaves src/assets/logo.svg and wordmark.svg here, and one page per size in the folder, to be photographed by a browser and packed into src-tauri/icons.
import { writeFileSync } from 'node:fs'
import { nameOf } from '../src/look/logo.ts'
import { CLEAR, TILES } from '../src/look/tiles.ts'

const to = process.argv[2], { art } = CLEAR
const svg = TILES.clear.draw('a', {})
writeFileSync('src/assets/logo.svg', svg + '\n')
// The name for the project page: dark on a light page and light on a dark one, in the colours of Clear.
writeFileSync('src/assets/wordmark.svg', `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${art.wide} ${art.box[1]}" role="img" aria-label="Decant"><style>svg{color:#1d1e23}@media(prefers-color-scheme:dark){svg{color:#eceef2}}</style>${nameOf('w', { ...CLEAR, glass: 'currentColor' }, art)}</svg>\n`)
// At 16 pixels the mark needs all the room it can get.
const grown = (k) => svg.replace('<g transform="translate(104 84)">', `<g transform="translate(256 256) scale(${k}) translate(-152 -172)">`)
if (to) for (const [n, k] of [[1024, 1], [256, 1], [64, 1.08], [48, 1.12], [32, 1.2], [24, 1.26], [16, 1.32]]) writeFileSync(`${to}/${n}.html`, `<!doctype html><style>html,body{margin:0;background:transparent}svg{display:block;width:${n}px;height:${n}px}</style>${k === 1 ? svg : grown(k)}`)
