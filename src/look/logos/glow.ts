import type { LogoArt } from '../logo.ts'

// Bent from glass tube, each letter in one length where a hand could do it. Where a tube runs on behind itself it's painted out, and where it ends it has a cap.
const D = 'M20 72V276a48 48 0 0 0 48 48h66a154 152 0 0 0 0-304H72', NAME = 'M396 231c21-14 43-14 64-5s44 9 62 2c16-6 23-16 19-32A98 98 0 1 0 517 295.6M762 153.8A98 98 0 1 0 762 298.2M1012 327V226A98 98 0 1 0 962 311.4M1078 327V170a42 42 0 0 1 42-42h34a74 74 0 0 1 74 74V327M1336 68V276a48 48 0 0 0 48 48h14M1279 130h23M1370 130h32'
const OUT_D = 'M72 20a52 52 0 0 0-52 52', OUT = 'M396 231c-18 12-34 8-46-8M962 311.4c24-13 42-36 50-60M1302 130h68', CAPS = 'M517 295.6l11.7-10.9M762 153.8l11.5 11.1M762 298.2l11.5-11.1M1012 327v16M1078 327v16M1228 327v16M1336 68V52M1398 324h16M1279 130h-15M1402 130h15'
const ROOM = 'M56 56H134a118 116 0 0 1 0 232H76a20 20 0 0 1-20-20z', RING = 'M36 186C36 80 80 36 186 36h140c106 0 150 44 150 150v140c0 106-44 150-150 150H186C80 476 36 432 36 326z'
const GAS = 'var(--gas,currentColor)'
/** What a tube throws on the wall: wide, faint strokes on top of one another, so that nothing has to be blurred. Dark ink on a pale wall throws hardly any. */
const halo = (d: string) => [[176, 0.018, 0], [154, 0.022, 0], [132, 0.03, 0], [112, 0.042, 0], [94, 0.055, 0], [76, 0.08, 0.2], [58, 0.15, 0.35]].map(([w, o, least]) => `<path stroke="oklch(from ${GAS} l c h/calc(${o}*clamp(${least},(l - .5)*4,1)))" stroke-width="${w}" d="${d}"/>`).join('')
/** A tube that's lit: its light, the gas, and the hottest part of it, which is white unless the gas is dark. */
const lit = (d: string, out: string, caps = '') => `<g fill="none" stroke-linejoin="round"><path stroke="currentColor" opacity=".17" stroke-width="28" d="${out}"/><g stroke-linecap="round">${halo(d)}</g><path stroke="${GAS}" stroke-width="38" d="${d}"/><path stroke="oklch(from ${GAS} min(1,l + .22) calc(c*.4) h)" stroke-width="17" d="${d}"/><path stroke="currentColor" opacity=".55" stroke-width="40" d="${caps}"/></g>`

export default {
  box: [308, 344], wide: 1428, wave: { high: 30, long: 300 }, inside: ROOM,
  back: `<path fill="currentColor" opacity=".05" d="${ROOM}"/>`, front: lit(D, OUT_D), letters: lit(NAME, OUT, CAPS),
  tile: `<radialGradient id="{id}b" cx=".48" cy=".5" r=".62"><stop stop-color="{tile2}"/><stop offset="1" stop-color="color-mix(in oklab,{tile} 62%,#000)"/></radialGradient><path fill="url(#{id}b)" d="M0 0h512v512H0z"/><g fill="none" stroke="color-mix(in oklab,{tile2},#fff 34%)">${[[54, 0.06], [38, 0.09], [24, 0.16], [9, 0.9]].map(([w, o]) => `<path stroke-width="${w}" opacity="${o}" d="${RING}"/>`).join('')}</g>`,
} satisfies LogoArt
