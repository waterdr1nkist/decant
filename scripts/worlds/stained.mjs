// Draws Stained Glass's loose pieces: the lead round every box, the jewelled border of an empty page, the knobs, the limestone wall and the streaks in the
// glass. The window in the sidebar isn't among them, because it's cut to fit while the app runs: see src/look/worlds/stained.cut.ts.
// Run `node scripts/worlds/stained.mjs` after changing it. {names} are filled in with the colours that are worn: see ink.ts.
import { writeFileSync } from 'node:fs'
import { chance, smooth } from './pen.mjs'

const n = (v) => +v.toFixed(1)
const art = {}
const put = (name, w, h, slice, body) => { art[name] = { w, h, slice, body } }
const line = (pts) => pts.map(([x, y], i) => `${i ? 'L' : 'M'}${n(x)} ${n(y)}`).join(''), poly = (pts) => `${line(pts)}z`
const circle = (x, y, r) => `M${n(x - r)} ${n(y)}a${r} ${r} 0 1 1 ${r * 2} 0a${r} ${r} 0 1 1 ${-r * 2} 0z`
/** Light from the upper left, over anything that's filled. */
const LIT = '<radialGradient id="l" cx=".3" cy=".1" r="1.1"><stop stop-color="#fff" stop-opacity=".36"/><stop offset=".36" stop-color="#fff" stop-opacity=".08"/><stop offset=".62" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity=".36"/></radialGradient>'
let k = 0
/** A pane with a bevel, and the fine ripples glass is drawn with, all in one direction. */
function pane(seed, d, fill, [x, y, w, h], turn = 20) {
  const r = chance(seed), id = `c${k++}`, far = Math.hypot(w, h)
  let g = ''
  for (let i = -far / 2; i < far / 2; i += r.from(3, 8)) g += `<path d="M${n(i)} ${n(-far)}q${n(r.from(-2, 2))} ${n(far)} 0 ${n(far * 2)}" stroke="${r() < 0.85 ? '#fff' : '#000'}" stroke-opacity="${r.from(0.05, 0.17).toFixed(2)}" stroke-width="${n(r.from(0.5, 2.2))}"/>`
  return `<clipPath id="${id}"><path d="${d}"/></clipPath><g clip-path="url(#${id})" fill="none"><path fill="{${fill}}" d="${d}"/><path fill="url(#l)" d="${d}"/><g transform="translate(${n(x + w / 2)} ${n(y + h / 2)}) rotate(${turn})">${g}</g><path d="${d}" stroke="#000" stroke-opacity=".36" stroke-width="6" transform="translate(-1.5 -1.7)"/><path d="${d}" stroke="#fff" stroke-opacity=".44" stroke-width="5.6" transform="translate(1.4 1.6)"/></g>`
}
/** One too small for that. */
const slip = (d, fill) => `<path fill="{${fill}}" d="${d}"/><path fill="url(#l)" d="${d}"/>`
/** A strip of lead: dark at its edges, and a thin light along the side that faces up. */
const lead = (d, w = 4.4) => `<g fill="none" stroke-linejoin="round" stroke-linecap="round"><path d="${d}" stroke="#000" stroke-opacity=".14" stroke-width="${n(w + 4)}"/><path d="${d}" stroke="{lead}" stroke-width="${n(w)}"/><path d="${d}" stroke="{came}" stroke-width="${n(w * 0.62)}"/><path d="${d}" stroke="{shine}" stroke-width="${n(Math.max(0.7, w * 0.2))}" transform="translate(-.5 -.65)"/></g>`
/** Solder, wherever two strips meet. */
const solder = (pts, s = 1) => pts.map(([x, y], i) => `<g transform="translate(${n(x)} ${n(y)}) scale(${s}) rotate(${(i * 47) % 90})"><ellipse rx="3.5" ry="3" fill="{lead}"/><ellipse rx="2.5" ry="2.100" fill="{came}"/></g><ellipse cx="${n(x - 0.9 * s)}" cy="${n(y - s)}" rx="${n(1.100 * s)}" ry="${n(0.9 * s)}" fill="{shine}"/>`).join('')

// ---- lead round a box, with the bevel of the glass just inside it: raised, and pushed in. The thick one is for what floats: two strips, and clear glass between them.
for (const [name, up] of [['came', 1], ['press', 0]]) {
  const S = 60, i = 2.9, e = S - i, a = i + 2.4, b = e - 2.4, at = (c, o, d) => `<path fill="none" stroke="${c}" stroke-opacity="${o}" stroke-width="1.700" d="${d}"/>`
  put(name, S, S, [12, 12, 12, 12], (up ? at('#fff', '{bevel}', `M${a} ${b}V${a}H${b}`) + at('#000', '.16', `M${b} ${a}V${b}H${a}`) : at('#000', '.3', `M${a} ${b}V${a}H${b}`) + at('#fff', '.16', `M${b} ${a}V${b}H${a}`)) + lead(`M${i} ${i}H${e}V${e}H${i}z`, 3.5) + solder([[i, i], [e, i], [e, e], [i, e]], 0.86))
}
{
  const S = 96, o = 2.4, i = 9.6, c = S / 2
  let g = `<defs>${LIT}</defs>`
  for (const turn of [0, 90, 180, 270]) g += `<g transform="rotate(${turn} ${c} ${c})"><path fill="{milk}" d="M${i} ${o}H${S - i}V${i}H${i}z"/><path fill="#fff" fill-opacity="{bevel}" d="M${i} ${o + 1.4}H${S - i}v1.600H${i}z"/></g>`
  for (const [x, y, f] of [[o, o, 'ruby'], [S - i, o, 'cobalt'], [S - i, S - i, 'ruby'], [o, S - i, 'cobalt']]) g += slip(`M${x} ${y}h${i - o}v${i - o}h${o - i}z`, f)
  const ends = [[i, o], [S - i, o], [i, S - o], [S - i, S - o], [o, i], [o, S - i], [S - o, i], [S - o, S - i]]
  put('thick', S, S, [16, 16, 16, 16], g + lead(`M${i} ${o}V${S - o}M${S - i} ${o}V${S - o}M${o} ${i}H${S - o}M${o} ${S - i}H${S - o}`, 2.4) + lead(`M${o} ${o}H${S - o}V${S - o}H${o}z`, 3.8) + solder([...ends, [i, i], [S - i, i], [S - i, S - i], [i, S - i]], 0.66) + solder([[o + 0.4, o + 0.4], [S - o - 0.4, o + 0.4], [S - o - 0.4, S - o - 0.4], [o + 0.4, S - o - 0.4]], 0.9))
}

// ---- the window round an empty page: a flower in every corner, and between them long panes with a jewel in the middle, inside a thin line of small ones
{
  const C = 37, U = 128, A = 4, B = 11, D = C, W = C * 2 + U, c = W / 2, m = (B + D) / 2 - 1, I = D - 2.3
  const turn = (q, [x, y]) => [[x, y], [W - y, x], [W - x, W - y], [y, W - x]][q]
  let g = `<defs>${LIT}</defs>`, thin = '', wide = ''
  const joints = []
  for (let q = 0; q < 4; q++) {
    const at = (pts) => pts.map((p) => turn(q, p)), box = (pts) => { const xs = pts.map((p) => p[0]), ys = pts.map((p) => p[1]), x = Math.min(...xs), y = Math.min(...ys); return [x, y, Math.max(...xs) - x, Math.max(...ys) - y] }, cut = (seed, pts, f) => pane(`${seed}${q}`, poly(at(pts)), f, box(at(pts)), 20 + q * 90)
    // The outer line: small square panes, gold and blue and red.
    const bits = [[A, 'emerald'], [C, 'ruby'], [C + 24, 'honey'], [C + 33, 'azure'], [W - C - 33, 'honey'], [W - C - 24, 'ruby'], [W - C, 'emerald']]
    bits.forEach(([x0, f], i) => { const x1 = bits[i + 1]?.[0] ?? W - A; g += slip(poly(at([[x0, A], [x1, A], [x1, B], [x0, B]])), f); if (i) thin += line(at([[x0, A], [x0, B]])) })
    // The corner: a ruby square with four golden petals.
    g += cut('corner', [[B, B], [D, B], [D, D], [B, D]], 'ruby')
    const [fx, fy] = turn(q, [m, m])
    for (const a of [45, 135, 225, 315]) g += `<path transform="rotate(${a} ${fx} ${fy})" fill="{honey}" d="M${fx} ${fy}c-7.500-4-6.500-12 0-14.500 6.500 2.500 7.500 10.500 0 14.500z"/><path transform="rotate(${a} ${fx} ${fy})" fill="none" stroke="{lead}" stroke-width="1.500" d="M${fx} ${fy}c-7.500-4-6.500-12 0-14.500 6.500 2.500 7.500 10.500 0 14.500z"/>`
    g += `<circle cx="${fx}" cy="${fy}" r="4" fill="{azure}" stroke="{lead}" stroke-width="1.800"/><circle cx="${fx - 1.1}" cy="${fy - 1.3}" r="1.200" fill="#fff" fill-opacity=".75"/>`
    // The long panes, and the jewel between them.
    const p = 17
    g += cut('first', [[D, B], [c - p, B], [c - p - 9, m], [c - p, D], [D, D]], 'cobalt') + cut('second', [[c + p, B], [W - D, B], [W - D, D], [c + p, D], [c + p + 9, m]], 'cobalt')
    g += cut('jewel', [[c - p, B], [c + p, B], [c + p + 9, m], [c + p, D], [c - p, D], [c - p - 9, m]], 'emerald') + cut('eye', [[c, B + 4], [c + 13, m], [c, D - 6], [c - 13, m]], 'violet')
    thin += line(at([[c - p, B], [c - p - 9, m], [c - p, I]])) + line(at([[c + p, B], [c + p + 9, m], [c + p, I]])) + poly(at([[c, B + 4], [c + 13, m], [c, D - 6], [c - 13, m]])) + line(at([[D, B], [D, I]])) + line(at([[W - D, B], [W - D, I]])) + line(at([[A, B], [W - A, B]]))
    wide += line(at([[I, I], [W - I, I]]))
    joints.push(...at([[D, B], [W - D, B], [I, I], [c - p, B], [c - p, I], [c + p, B], [c + p, I], [c - p - 9, m], [c + p + 9, m], [C + 24, B], [C + 33, B], [W - C - 24, B], [W - C - 33, B]]))
  }
  // The middle is left out, so that nothing of the border gets into the page.
  put('window', W, W, [C, C, C, C], `<clipPath id="hole"><path clip-rule="evenodd" d="M0 0H${W}V${W}H0zM${C} ${C}V${W - C}H${W - C}V${C}z"/></clipPath><g clip-path="url(#hole)">${g}${lead(thin, 2.8)}${lead(wide, 4.4)}${lead(`M${A - 1} ${A - 1}H${W - A + 1}V${W - A + 1}H${A - 1}z`, 5.4)}${solder(joints, 0.82)}${solder([[A, A], [W - A, A], [W - A, W - A], [A, W - A]], 1.1)}</g>`)
}

// ---- a round pane with the mark of the iron in its middle, as it's spun: clear, and filled with the light that's poured in
for (const [name, c] of [['knob', 'milk'], ['knob-on', 'pour']]) {
  put(name, 48, 48, null, `<defs>${LIT}</defs><circle cx="24" cy="24" r="21" fill="{${c}}"/><circle cx="24" cy="24" r="21" fill="url(#l)"/>${[16, 11.5, 7.5].map((r, i) => `<path fill="none" stroke="#fff" stroke-opacity="${[0.3, 0.36, 0.5][i]}" stroke-width="1.600" d="M${n(24 - r * 0.94)} ${n(24 + r * 0.34)}A${r} ${r} 0 0 1 ${n(24 + r * 0.5)} ${n(24 - r * 0.866)}"/><path fill="none" stroke="#000" stroke-opacity=".2" stroke-width="1.600" d="M${n(24 + r * 0.94)} ${n(24 - r * 0.34)}A${r} ${r} 0 0 1 ${n(24 - r * 0.5)} ${n(24 + r * 0.866)}"/>`).join('')}<circle cx="24" cy="24" r="3.200" fill="#000" fill-opacity=".24"/><circle cx="23" cy="22.800" r="1.700" fill="#fff" fill-opacity=".8"/>${lead(circle(24, 24, 20.5), 4.6)}${solder([[9.5, 38.5], [38.5, 9.5]], 0.9)}`)
}
// ---- three small lozenges that go after a title, and the one that says a list opens
{
  const gem = (x, y, w, h) => poly([[x, y - h], [x + w, y], [x, y + h], [x - w, y]]), all = [[9, 7, 'cobalt'], [25, 11, 'ruby'], [41, 7, 'cobalt']]
  put('gems', 50, 28, null, `<defs>${LIT}</defs>${all.map(([x, h, f]) => slip(gem(x, 14, h * 0.62 + 1, h), f)).join('')}${lead(all.map(([x, h]) => gem(x, 14, h * 0.62 + 1, h)).join(''), 2.4)}${solder([[16.4, 14], [33.6, 14]], 0.66)}`)
  put('drop', 24, 24, null, `<defs>${LIT}</defs>${slip('M4 7H20L12 19z', 'cobalt')}${lead('M4 7H20L12 19z', 2.6)}`)
}
// ---- the ripples on their own, in white and in shade, for whatever is filled with light. They lean by exactly one width over the height, so they join.
{
  const r = chance('grain'), W = 64, H = 200
  let g = ''
  for (let i = 0; i < 15; i++) { const x = (i + r()) * (W / 15), o = r.from(0.06, 0.2).toFixed(2), c = '#fff', w = n(r.from(0.5, 3)), b = n(r.from(-2, 2)); g += `<path stroke="${c}" stroke-opacity="${o}" stroke-width="${w}" d="${[-2, -1, 0, 1].map((j) => `M${n(x + j * W)} 0q${n(W / 2 + b)} ${H / 2} ${W} ${H}`).join('')}"/>` }
  put('grain', W, H, null, `<g fill="none">${g}</g>`)
}
// ---- milk in the glass: wisps that were stirred in once and stayed
{
  const r = chance('opal'), W = 360, H = 240
  let g = ''
  for (let i = 0; i < 22; i++) { const y = r.from(0, H), x = r.from(0, W), l = r.from(150, 320), s = r.from(2, 9), d = (dx, dy) => smooth([[x + dx, y + dy], [x + l * 0.3 + dx, y - r.from(6, 16) + dy], [x + l * 0.66 + dx, y + r.from(4, 14) + dy], [x + l + dx, y - r.from(2, 12) + dy]], false, 1), c = r() < 0.6 ? 'clear' : 'dim', o = r.from(0.12, 0.36).toFixed(2); for (const dx of [0, -W, W]) for (const dy of [0, -H, H]) g += `<path stroke="{${c}}" stroke-opacity="${o}" stroke-width="${n(s)}" d="${d(dx, dy)}"/>` }
  put('opal', W, H, null, `<filter id="b" filterUnits="userSpaceOnUse" x="-40" y="-40" width="${W + 80}" height="${H + 80}"><feGaussianBlur stdDeviation="2.4"/></filter><g fill="none" stroke-linecap="round" filter="url(#b)">${g}</g>`)
}
// ---- the wall: large blocks of pale stone, dressed smooth, with joints you could miss
{
  const r = chance('ashlar'), W = 1120, H = 624, rows = 4, c = H / rows, cuts = [[40, 420, 790], [210, 560, 940], [90, 480, 830], [300, 640, 1010]]
  let g = '', dark = '', light = ''
  for (let j = 0; j < rows; j++) cuts[j].forEach((x, i) => {
    const next = cuts[j][i + 1] ?? cuts[j][0] + W, y = j * c
    for (const q of [0, -W]) { g += `<path fill="{${r() < 0.5 ? 'rock2' : 'rock1'}}" fill-opacity="${r.from(0.05, 0.42).toFixed(2)}" d="M${x + q} ${y}h${next - x}v${c}h${x - next}z"/>`; const s = smooth([[x + q, y], [x + q + r.from(-0.8, 0.8), y + c / 2], [x + q, y + c]], false, 1); dark += s; light += `M${x + q + 1.3} ${y + 1}v${c - 1}` }
    if (!i) { dark += `M0 ${n(y)}h${W}`; light += `M0 ${n(y + 1.3)}h${W}` }
  })
  put('wall', W, H, null, `${g}<path fill="none" stroke="{joint}" stroke-width="1.300" d="${dark}"/><path fill="none" stroke="{rock1}" stroke-opacity=".75" stroke-width="1" d="${light}"/>`)
}
writeFileSync(new URL('../../src/look/worlds/stained.json', import.meta.url), JSON.stringify({ art }))
console.log(Object.entries(art).map(([name, a]) => `${name} ${a.w}x${a.h} ${(a.body.length / 1024).toFixed(1)} kB`).join(', '))
