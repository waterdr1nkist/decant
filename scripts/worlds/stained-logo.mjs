// Draws Decant's name for Stained Glass and writes it to src/look/worlds/stained.logo.ts. The D is half a rose window held in lead, which fills with light,
// and the other letters are written with a broad pen held at a slant, as the words on old windows are. The app's icon is the whole rose, with the D in it.
// Run it with: node scripts/worlds/stained-logo.mjs
import { writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
const r1 = (v) => +v.toFixed(1), at = (x, y, r, a) => `${r1(x + Math.cos(a) * r)} ${r1(y + Math.sin(a) * r)}`, rad = (deg) => (deg * Math.PI) / 180

// ---- the pen: a flat nib, 44 wide, held at 30 degrees. A line drawn with it is the same line twice, once for each end of the nib, joined up.
const NIB = [Math.cos(rad(30)) * 22, -Math.sin(rad(30)) * 22]
/** `d` is one line: M, then only C and L, all absolute. */
function nib(d, x0) {
  const [[start], ...rest] = [...d.matchAll(/([MCL])([^MCL]+)/g)].map(([, , n]) => { const v = n.trim().split(/[ ,]+/).map(Number), pts = []; for (let i = 0; i < v.length; i += 2) pts.push([v[i] + x0, v[i + 1]]); return pts })
  const line = [start, ...rest.flat()], p = (k, [x, y]) => `${r1(x + NIB[0] * k)} ${r1(y + NIB[1] * k)}`, cmd = (pts) => (pts.length > 1 ? 'C' : 'L')
  let out = `M${p(1, start)}`, i = line.length - 1
  for (const pts of rest) out += cmd(pts) + pts.map((q) => p(1, q)).join(' ')
  out += `L${p(-1, line[i])}`
  for (const pts of [...rest].reverse()) { out += cmd(pts) + pts.map((_, j) => p(-1, line[i - j - 1])).join(' '); i -= pts.length }
  return `${out}z`
}
const LETTERS = [
  /* e */ [194, 'M94 125C42 125 20 176 20 230C20 290 54 327 102 327C130 327 150 315 166 296', 'M94 125C136 125 158 146 156 176C154 206 112 220 22 238'],
  /* c */ [182, 'M152 160C140 137 120 125 96 125C46 125 20 174 20 228C20 290 56 327 104 327C130 327 150 316 164 298'],
  /* a */ [203, 'M38 154C54 134 76 125 98 125C134 125 148 148 148 188L148 290C148 314 158 325 178 317', 'M148 208C92 214 22 222 22 274C22 308 46 327 76 327C110 327 134 306 148 284'],
  /* n */ [203, 'M30 130L30 322', 'M30 180C50 143 82 125 108 125C144 125 158 150 158 190L158 322'],
  /* t */ [160, 'M58 72L58 270C58 308 76 327 104 327C122 327 136 318 148 302', 'M12 136L134 136'],
]
let x = 308 + 30, letters = ''
for (const [wide, ...lines] of LETTERS) { letters += lines.map((d) => `<path d="${nib(d, x)}"/>`).join(''); x += wide }
const wide = Math.ceil(x + 2)

// ---- the D. Its leads spread towards the rim, so that what's between them are petals.
const OUT = 'M0 0H136C244 0 308 76 308 172C308 268 244 344 136 344H0C10 330 12 316 12 300V44C12 28 10 14 0 0z', HOLE = 'M54 36H134C218 36 270 94 270 172C270 250 218 308 134 308H54z', HUB = [52, 172]
const spokes = [[-62, 168], [-21, 218], [21, 218], [62, 168]].map(([deg, long]) => {
  const a = rad(deg), q = (r, off) => r1(HUB[0] + Math.cos(a) * r - Math.sin(a) * off) + ' ' + r1(HUB[1] + Math.sin(a) * r + Math.cos(a) * off), near = long - 62
  return `M${q(36, -6)}L${q(near, -6.5)}Q${q(long - 20, -8)} ${q(long, -27)}L${q(long, 27)}Q${q(long - 20, 8)} ${q(near, 6.5)}L${q(36, 6)}z`
}).join('')
const back = `<path d="${HOLE}" fill="var(--pour-deep)"/><path d="${HOLE}" fill="#0e1322" opacity=".66"/>`
const front = `<path d="M150 30L210 40L96 312H54V262z" fill="#fff" opacity=".15"/><path d="${OUT}${HOLE}${spokes}" fill="currentColor"/>`.replace(`${OUT}${HOLE}${spokes}" fill="currentColor"/>`, `${OUT}${HOLE}" fill="currentColor" fill-rule="evenodd"/><path d="${spokes}" fill="currentColor"/>`)
  + `<path d="M50 124A48 48 0 0 1 50 220z" fill="currentColor"/><path d="M54 142A30 30 0 0 1 54 202z" fill="#c8263f"/><path d="M56 149A22 22 0 0 1 75 165L56 166z" fill="#fff" opacity=".55"/>`

// ---- the icon: a rose of sixteen petals in a square of green glass. The D has lead of its own round it, because it's wider than the eye of the rose.
const petal = (i) => { const a = (i * Math.PI) / 8 + Math.PI / 16, w = 0.15, r0 = 150, r = 216, k = r1(r * Math.sin(w)); return `<path d="M${at(256, 256, r0, a - w)}L${at(256, 256, r, a - w)}A${k} ${k} 0 0 1 ${at(256, 256, r, a + w)}L${at(256, 256, r0, a + w)}z" fill="${i % 2 ? '#c42a45' : '#2a63d8'}"/>` }
const bead = (i) => { const a = (i * Math.PI) / 8, [bx, by] = at(256, 256, 238, a).split(' '); return `<circle cx="${bx}" cy="${by}" r="9.5"/>` }, sixteen = Array.from({ length: 16 }, (_, i) => i)
const tile = `<defs><linearGradient id="{id}sun" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#fff" stop-opacity=".5"/><stop offset=".45" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-opacity=".35"/></linearGradient><radialGradient id="{id}eye"><stop stop-color="#33457e"/><stop offset="1" stop-color="#141b33"/></radialGradient></defs>`
  + `<rect width="512" height="512" rx="114" fill="#14161c"/><rect x="7" y="7" width="498" height="498" rx="107" fill="none" stroke="#6b7180" stroke-width="5"/><rect x="21" y="21" width="470" height="470" rx="94" fill="#138a58"/><circle cx="256" cy="256" r="256" fill="#14161c" clip-path="inset(21px round 94px)"/>`
  + sixteen.map(petal).join('') + `<g fill="#f3bb3c">${sixteen.map(bead).join('')}</g><rect x="21" y="21" width="470" height="470" rx="94" fill="url(#{id}sun)"/><circle cx="256" cy="256" r="160" fill="#14161c"/><circle cx="256" cy="256" r="149" fill="url(#{id}eye)"/>`
  + `<path transform="translate(104 84)" d="${OUT}" fill="#14161c" stroke="#14161c" stroke-width="44" stroke-linejoin="round"/>`

writeFileSync(fileURLToPath(new URL('../../src/look/worlds/stained.logo.ts', import.meta.url)), `// Made by scripts/worlds/stained-logo.mjs. Change it there, then run that again.
import type { LogoArt } from '../logo.ts'

export default {
  box: [308, 344], wide: ${wide}, wave: { high: 22, long: 400 },
  inside: 'M50 32H134C222 32 274 92 274 172C274 252 222 312 134 312H50z',
  back: \`${back}\`,
  front: \`${front}\`,
  letters: \`<g fill="currentColor" stroke="currentColor" stroke-width="12" stroke-linejoin="round">${letters}</g>\`,
  tile: \`${tile}\`,
} satisfies LogoArt
`)
