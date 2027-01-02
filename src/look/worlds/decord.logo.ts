// Decord's mark and wordmark: a Clyde-inspired controller mascot vessel that fills with Blurple liquid, beside chunky geometric Discord-style lettering reading "Decord".
import type { LogoArt } from '../logo.ts'

// Symmetrical Clyde-inspired silhouette in a 330 x 300 box, with smooth closed smile contours and zero intersecting caps.
const OUTER = 'M268 48C249 39 229 33 208 29c-3 5-6 12-8 17a219 219 0 0 0-70 0c-2-5-5-12-8-17-21 4-41 10-60 19C24 105 14 160 19 215c25 19 50 30 74 37 6-8 11-17 16-26 37 13 75 13 112 0 5 9 10 18 16 26 24-7 49-18 74-37 6-63-10-118-39-167z'
const INNER = 'M252 67C237 60 220 55 204 52l-3 6a199 199 0 0 0-72 0l-3-6c-16 3-33 8-48 15C46 115 37 162 41 206c20 14 39 23 58 29 5-8 10-15 14-23 34 12 70 12 104 0 4 8 9 15 14 23 19-6 38-15 58-29 4-44-5-91-37-139z'
// Slightly fuller clip area so the liquid sits flush beneath the Clyde outline.
const FILL = 'M255 64C239 57 221 52 204 49l-3 6a202 202 0 0 0-72 0l-3-6c-17 3-35 8-50 15C43 114 34 162 38 208c21 15 41 24 61 30 5-8 10-16 14-24 34 12 70 12 104 0 4 8 9 16 14 24 20-6 40-15 61-30 4-46-5-94-37-144z'

// Friendly oval Clyde eyes. Plain hex fill works in resvg/<img>; decord.css overrides .dc-eye to match each tone.
const EYES = '<ellipse class="dc-eye" cx="117" cy="146" rx="25" ry="29" fill="#4752c4" stroke="currentColor" stroke-width="8"/><ellipse class="dc-eye" cx="213" cy="146" rx="25" ry="29" fill="#4752c4" stroke="currentColor" stroke-width="8"/>'

// Chunky geometric bold wordmark reading "Decord" (x = 374..1368, baseline y = 240, cap y = 58, x-height y = 100).
const WORD = [
  // D
  'M374 58h80c58 0 96 36 96 91s-38 91-96 91h-80zM419 98v102h34c33 0 51-19 51-51s-18-51-51-51z',
  // e
  'M644 100c45 0 74 30 74 75v12H612c4 14 16 22 36 22 14 0 27-5 39-14l21 26c-15 15-37 23-62 23-47 0-78-30-78-72s32-72 76-72zm-31 58h63c-2-14-14-24-31-24s-29 10-32 24z',
  // c
  'M812 100c26 0 47 10 60 28l-32 24c-7-9-16-14-27-14-19 0-32 14-32 34s13 34 32 34c11 0 21-5 28-14l31 24c-13 18-34 28-60 28-44 0-76-30-76-72s32-72 76-72z',
  // o
  'M968 100c45 0 78 30 78 72s-33 72-78 72-78-30-78-72 33-72 78-72zm0 37c-19 0-33 15-33 35s14 35 33 35 33-15 33-35-14-35-33-35z',
  // r
  'M1068 104h41l2 20c8-15 22-24 41-24h12v42h-16c-23 0-36 12-36 37v61h-44z',
  // d
  'M1310 58h44v182h-41l-2-17c-11 14-28 21-48 21-40 0-70-31-70-72s30-72 70-72c18 0 35 7 47 19zm-38 79c-19 0-34 15-34 35s15 35 34 35 36-15 36-35-16-35-36-35z',
].join('')

export default {
  box: [330, 300],
  wide: 1380,
  inside: FILL,
  wave: { high: 22, long: 340 },
  back: `<path d="${INNER}" fill="currentColor" opacity=".16"/>`,
  front: `<path d="${OUTER}${INNER}" fill="currentColor" fill-rule="evenodd"/>${EYES}`,
  letters: `<path d="${WORD}" fill="currentColor" fill-rule="evenodd"/>`,
  tile: '<linearGradient id="{id}b" x1="0" y1="0" x2=".6" y2="1"><stop stop-color="#6b77ff"/><stop offset=".55" stop-color="#5865f2"/><stop offset="1" stop-color="#4752c4"/></linearGradient><path d="M0 0h512v512H0z" fill="url(#{id}b)"/>',
} satisfies LogoArt
