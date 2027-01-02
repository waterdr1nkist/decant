// Writes Decant's name with a brush, for Sakura. node scripts/worlds/sakura-logo.mjs writes src/look/worlds/sakura.logo.ts.
// The D is one movement: down its back, round its foot and over the top, where the ink runs out. What it holds is at the foot, where the line is wettest.
import { writeFileSync } from 'node:fs'
import { smooth, thin } from './pen.mjs'
import { line, paper } from './sakura-brush.mjs'

// ---- a blossom, resting on the shoulder of the D
const PETAL = 'M0 2C-9-8-25-17-25.500-33-25.500-43-16-49-7-47.500L0-41 7-47.500C16-49 25.500-43 25.500-33 25-17 9-8 0 2z'
const flower = { x: 277, y: 62, s: 0.9, turn: 14 }
/** How far inside the blossom a place is, with a little air around it. */
const petals = (px, py) => { let most = -9; for (let i = 0; i < 5; i++) { const a = ((flower.turn + i * 72 - 90) * Math.PI) / 180, cx = flower.x + Math.cos(a) * 28 * flower.s, cy = flower.y + Math.sin(a) * 28 * flower.s, u = (px - cx) * Math.cos(a) + (py - cy) * Math.sin(a), v = -(px - cx) * Math.sin(a) + (py - cy) * Math.cos(a); most = Math.max(most, 1 - Math.hypot(u / 31, v / 34)) } return most * 30 }

// ---- the D
const shift = 35
const D = [[20, 48, 6], [40, 62, 36], [62, 88, 56], [67, 136, 50], [63, 200, 46], [61, 256, 46], [68, 300, 50], [108, 320, 44], [166, 317, 39], [226, 294, 46], [270, 244, 55], [286, 178, 58], [272, 110, 52], [226, 62, 45], [160, 38, 38], [92, 34, 33], [28, 50, 29], [-18, 80, 24], [-38, 97, 18]]
const dee = paper(-20, -20, 400, 400).stroke(D, 'D 3', { dry: 0.825, bunches: 5, shift, soonest: 0.55 }).apart(petals).outline()
// The liquid's edge runs under the middle of the line.
const room = (() => { const { pts } = line(D.map(([x, y, b]) => [x + shift, y, b]), 5), a = pts.findIndex(([, y]) => y > 84), b = pts.length - 1 - [...pts].reverse().findIndex(([x]) => x > 78 + shift); return smooth(thin(pts.slice(a, b).map(([x, y]) => [x, y]), 0.3), true, 1) })()

// ---- the letters after it, leaning a little
const L = paper(320, 0, 1000, 400), slant = 0.1
let x = 351
const put = (stops, seed, more = {}) => L.stroke(stops, seed, { slant, shift: x, ...more })
put([[22, 252, 12], [60, 238, 18], [96, 208, 22], [110, 174, 27], [94, 149, 31], [62, 150, 37], [30, 184, 47], [18, 238, 51], [34, 292, 46], [72, 319, 32], [114, 300, 17], [150, 254, 7]], 'e')
x += 134
put([[102, 194, 14], [106, 175, 35], [91, 151, 35], [60, 149, 33], [28, 184, 46], [17, 238, 51], [34, 294, 46], [72, 319, 33], [112, 300, 18], [148, 252, 7]], 'c')
x += 128
put([[132, 178, 16], [100, 150, 27], [58, 160, 38], [27, 206, 48], [23, 264, 48], [48, 314, 35], [86, 302, 22], [118, 250, 14], [136, 190, 10]], 'a')
put([[124, 134, 7], [140, 150, 36], [141, 190, 47], [134, 252, 46], [137, 300, 41], [162, 319, 30], [194, 298, 16], [220, 252, 7]], 'a2')
x += 206
put([[-14, 158, 6], [8, 146, 30], [28, 166, 46], [29, 236, 46], [25, 296, 42], [20, 330, 27], [17, 346, 10]], 'n')
put([[28, 268, 8], [50, 206, 17], [88, 156, 30], [122, 158, 42], [132, 204, 48], [126, 260, 46], [130, 300, 41], [155, 319, 30], [188, 297, 16], [214, 250, 7]], 'n2')
x += 190
put([[34, 46, 6], [56, 62, 34], [64, 98, 48], [57, 180, 46], [51, 256, 46], [59, 304, 41], [90, 320, 29], [126, 300, 15], [154, 258, 6]], 't')
put([[-26, 166, 7], [4, 156, 30], [60, 153, 31], [120, 148, 30], [184, 138, 30], [246, 120, 24]], 't2', { dry: 0.5, bunches: 5, soonest: 0.55 })
const wide = Math.ceil(x + 252)

const ring = (d, more) => [0, 72, 144, 216, 288].map((a) => `<path transform="rotate(${a})" d="${d}"${more}/>`).join('')
/** One blossom. `far` ones are only petals, a shade deeper. */
const bloom = (x, y, s, turn, far = false) => `<g transform="translate(${x} ${y}) scale(${s}) rotate(${turn})">${far ? ring(PETAL, ' fill="#d9789f"') : `${ring(PETAL, ' fill="#f6abc6" stroke="#dd6f97" stroke-width="2.200"')}<circle r="13" fill="#e56a95"/><g stroke="#a8244f" stroke-width="3.400" stroke-linecap="round">${[36, 108, 180, 252, 324].map((a) => `<path transform="rotate(${a})" d="M0-6V-21"/>`).join('')}</g><circle r="6" fill="#a8244f"/>`}</g>`

// ---- the app icon: the hour before the sun is up, one branch, and a mountain far away
const twigs = paper(-40, -40, 600, 420, 1)
twigs.stroke([[-30, 214, 30], [30, 150, 26], [66, 96, 23], [128, 62, 19], [206, 46, 14], [286, 22, 9], [330, 8, 5]], 'branch').stroke([[58, 104, 15], [44, 56, 12], [58, 14, 8], [54, -24, 5]], 'up').stroke([[140, 60, 12], [170, 88, 8], [196, 96, 4]], 'down').stroke([[22, 158, 13], [52, 196, 9], [64, 236, 5]], 'low')
const petal = (x, y, s, turn, paint) => `<path transform="translate(${x} ${y}) rotate(${turn}) scale(${s})" d="M0 0C-9-10-25-19-25.500-35-25.500-45-16-51-7-49.500L0-43 7-49.500C16-51 25.500-45 25.500-35 25-19 9-10 0 0z" fill="${paint}"/>`
const peak = 'M-10 520V482C130 478 250 448 318 398 342 380 362 360 378 342L402 332 426 337 444 331C466 362 492 388 522 408V520z', cap = 'M378 342L402 332 426 337 444 331C452 342 460 352 469 361L456 372 446 361 434 380 420 365 406 386 396 368 380 380 372 366 356 376 350 369C360 360 369 352 378 342z'
const tile = `<linearGradient id="{id}b" x1="0" y1="0" x2="0" y2="1"><stop stop-color="#241f4a"/><stop offset=".42" stop-color="#4f3470"/><stop offset=".74" stop-color="#a5527f"/><stop offset="1" stop-color="#ee9c94"/></linearGradient><path d="M0 0h512v512H0z" fill="url(#{id}b)"/>` +
  `<path d="${peak}" fill="#4a3468"/><path d="${cap}" fill="#c9a3c4" opacity=".7"/><path d="M-10 448C90 420 190 470 300 474S450 452 522 462V522H-10z" fill="#35264f"/>` +
  `<path d="${twigs.outline(0.25)}" fill="#150f26"/>${bloom(206, 50, 0.5, 30, true)}${bloom(40, 150, 0.56, 10, true)}${bloom(66, 86, 1.02, 8)}${bloom(150, 46, 0.74, 40)}${bloom(20, 206, 0.7, 22)}${bloom(284, 24, 0.5, 12)}${petal(430, 150, 0.5, 70, '#f6abc6')}${petal(468, 262, 0.56, 200, '#f6abc6')}${petal(66, 366, 0.6, 130, '#f6abc6')}`

const art = {
  box: [350, 344], wide, inside: room, wave: { high: 30, long: 380 },
  back: `<path d="${room}" fill="currentColor" opacity=".1"/>`,
  front: `<path d="${dee}" fill="currentColor"/>${bloom(flower.x, flower.y, flower.s, flower.turn)}`,
  letters: `<path d="${L.outline()}" fill="currentColor"/>`,
  tile,
}
writeFileSync('src/look/worlds/sakura.logo.ts', `// Written by scripts/worlds/sakura-logo.mjs: the name in brush strokes, with a blossom resting on the D.\nimport type { LogoArt } from '../logo'\nexport default ${JSON.stringify(art, null, 2).replace(/"([a-z]+)":/g, '$1:')} satisfies LogoArt\n`)
console.log('wide', wide, 'D', dee.length, 'letters', art.letters.length, 'room', room.length, 'tile', tile.length)
