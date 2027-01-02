// Draws Stained Glass: the coloured border round an empty page, the lead that holds everything, the clear quarries, the arch over the sidebar and the light it
// throws on the wall. Run `node scripts/worlds/stained.mjs` after changing it. {names} are filled in with the colours that are worn: see ink.ts.
import { writeFileSync } from 'node:fs'
import { chance, trace, smooth } from './pen.mjs'

const out = (f) => new URL(`../../src/look/worlds/${f}`, import.meta.url)
const n = (v) => +v.toFixed(1)
const art = {}
const put = (name, w, h, slice, body) => { art[name] = { w, h, slice, body } }
const poly = (pts) => `M${pts.map((p) => `${n(p[0])} ${n(p[1])}`).join('L')}z`
/** A pane: its colour, deeper towards the edges, with the streaks that are in hand-made glass. */
function pane(seed, pts, fill) {
  const r = chance(seed), xs = pts.map((p) => p[0]), ys = pts.map((p) => p[1]), x = Math.min(...xs), y = Math.min(...ys), w = Math.max(...xs) - x, h = Math.max(...ys) - y
  const id = `c${seed.replace(/\W/g, '')}`
  let body = `<clipPath id="${id}"><path d="${poly(pts)}"/></clipPath><path fill="{${fill}}" d="${poly(pts)}"/><g clip-path="url(#${id})">`
  for (let i = 0; i < 3; i++) { const at = x + r.from(0, w), o = r.from(0.08, 0.26); body += `<path d="${smooth([[at, y - 2], [at + r.from(-6, 6), y + h / 2], [at + r.from(-9, 9), y + h + 2]], false, 1)}" fill="none" stroke="${r.pick([0, 1, 2]) ? '#fff' : '#000'}" stroke-opacity="${n(o * 10) / 10}" stroke-width="${n(r.from(1.5, 6))}"/>` }
  return body + '</g>'
}
/** Lead: dark, with the light running along the middle of it, and a blob of solder wherever two lengths meet. */
const lead = (d, w = 4.5) => `<path d="${d}" fill="none" stroke="{lead}" stroke-width="${w}" stroke-linejoin="round" stroke-linecap="round"/><path d="${d}" fill="none" stroke="{came}" stroke-width="${n(w * 0.26)}" stroke-linejoin="round" stroke-linecap="round"/>`
const solder = (pts, s = 3.1) => pts.map(([x, y], i) => `<ellipse cx="${n(x)}" cy="${n(y)}" rx="${s}" ry="${n(s * 0.86)}" transform="rotate(${(i * 47) % 90} ${n(x)} ${n(y)})" fill="{lead}"/><ellipse cx="${n(x - 0.5)}" cy="${n(y - 0.6)}" rx="${n(s * 0.46)}" ry="${n(s * 0.34)}" fill="{came}"/>`).join('')

// ---- the window round an empty page: a square in each corner with a flower in it, and long panes between them with a lozenge in the middle
{
  const C = 46, U = 104, A = 5, B = 35, W = C * 2 + U
  let g = '', lines = '', joints = []
  const turn = (k, [x, y]) => [[x, y], [W - y, x], [W - x, W - y], [y, W - x]][k]
  for (let k = 0; k < 4; k++) {
    const at = (pts) => pts.map((p) => turn(k, p)), line = (...pts) => at(pts).map((p, i) => `${i ? 'L' : 'M'}${n(p[0])} ${n(p[1])}`).join('')
    g += pane(`corner${k}`, at([[A, A], [B, A], [B, B], [A, B]]), 'g1')
    const m = (A + B) / 2
    g += [0, 90, 180, 270].map((a) => { const [x, y] = turn(k, [m, m]); return `<path transform="rotate(${a} ${x} ${y})" fill="{g8}" d="M${x} ${y}c-6.500-4-5.500-11 0-12.500 5.500 1.500 6.500 8.500 0 12.500z"/>` }).join('') + `<circle cx="${turn(k, [m, m])[0]}" cy="${turn(k, [m, m])[1]}" r="3.6" fill="{g3}"/>`
    const c = W / 2
    g += pane(`long${k}a`, at([[B, A], [c - 15, A], [c - 24, m], [c - 15, B], [B, B]]), 'g2') + pane(`long${k}b`, at([[c + 15, A], [W - B, A], [W - B, B], [c + 15, B], [c + 24, m]]), 'g2')
    g += pane(`gem${k}`, at([[c - 15, A], [c + 15, A], [c + 24, m], [c + 15, B], [c - 15, B], [c - 24, m]]), 'g3')
    g += pane(`eye${k}`, at([[c, A + 6], [c + 11, m], [c, B - 6], [c - 11, m]]), 'g5')
    lines += lead(line([B, A], [B, B]), 4) + lead(line([A, B], [B, B]), 4) + lead(line([c - 15, A], [c - 24, m], [c - 15, B]), 3.4) + lead(line([c + 15, A], [c + 24, m], [c + 15, B]), 3.4) + lead(line([c, A + 6], [c + 11, m], [c, B - 6], [c - 11, m], [c, A + 6]), 2.6)
    lines += lead(line([A - 2, A - 2], [W - A + 2, A - 2]), 6) + lead(line([B, B], [W - B, B]), 5)
    joints.push(...at([[B, A - 1], [B, B], [c - 15, A - 1], [c - 15, B], [c + 15, A - 1], [c + 15, B], [c - 24, m], [c + 24, m]]))
  }
  put('window', W, W, [C, C, C, C], g + lines + solder(joints))
}
// ---- lead round a box. `thick` is for what floats.
for (const [name, w, s] of [['came', 3.4, 2.7], ['thick', 5, 3.7]]) { const i = w / 2 + 1, e = 72 - i; put(name, 72, 72, [12, 12, 12, 12], lead(`M${i} ${i}H${e}V${e}H${i}z`, w) + solder([[i, i], [e, i], [e, e], [i, e]], s)) }
// ---- clear glass in lozenges, no two quite alike
{
  const r = chance('quarry'), w = 30, h = 46, at = (x, y) => poly([[x, y - h / 2], [x + w / 2, y], [x, y + h / 2], [x - w / 2, y]])
  let g = ''; const W = w * 3, H = h * 3
  for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) for (const [dx, dy] of [[0, 0], [w / 2, h / 2]]) {
    const o = r.from(0, 0.34), dark = r.from(0, 1) < 0.3
    for (const [ex, ey] of [[0, 0], [W, 0], [0, H], [W, H]]) { const x = i * w + dx + ex, y = j * h + dy + ey; if (x < W + w && y < H + h) g += `<path d="${at(x, y)}" fill="${dark ? '{dim}' : '{clear}'}" fill-opacity="${n(o * 10) / 10 || 0.1}"/>` }
  }
  let d = ''; for (let i = -3; i <= 6; i++) d += `M${i * w} 0L${i * w + W} ${H}M${i * w} ${H}L${i * w + W} 0`
  put('quarry', W, H, null, `${g}<path d="${d}" stroke="{wire}" stroke-width="2" fill="none"/><path d="${d}" stroke="{came}" stroke-opacity=".5" stroke-width=".6" fill="none"/>`)
}
// ---- the wall: dressed stone, in courses
{
  const r = chance('wall'), W = 420, H = 232, c = H / 4; let g = ''
  for (let j = 0; j < 4; j++) { const cuts = [[0, 150, 290], [70, 205, 350], [20, 170, 300], [95, 240, 375]][j]; cuts.forEach((x, i) => { const next = cuts[i + 1] ?? cuts[0] + W, y = j * c, o = r.from(0.02, 0.12); for (const k of [0, -W]) { g += `<path fill="{${r() < 0.5 ? 'dim' : 'clear'}}" fill-opacity="${n(o * 100) / 100}" d="M${x + k} ${y}h${next - x}v${c}h${x - next}z"/><path fill="none" stroke="{joint}" stroke-width="1.400" d="${smooth([[x + k, y], [x + k + r.from(-0.8, 0.8), y + c / 2], [x + k, y + c]], false, 1)}"/>` } }); g += `<path fill="none" stroke="{joint}" stroke-width="1.400" d="M0 ${j * c}h${W}"/>` }
  put('wall', W, H, null, g)
}
// ---- a roundel, spun on the end of a rod: the knob of a switch or a slider
for (const [name, a] of [['knob', 'clear'], ['knob-on', 'pour']]) put(name, 24, 24, null, `<circle cx="12" cy="12" r="10" fill="{${a}}" stroke="{lead}" stroke-width="2.6"/><circle cx="12" cy="12" r="10" fill="none" stroke="{came}" stroke-width=".7"/><g fill="none" stroke="#fff"><circle cx="12" cy="12" r="6.4" stroke-opacity=".34" stroke-width="1.300"/><circle cx="12" cy="12" r="3.3" stroke-opacity=".5" stroke-width="1.200"/></g><circle cx="12" cy="12" r="6.4" fill="none" stroke="#000" stroke-opacity=".16" stroke-dasharray="14 40" stroke-width="2"/><path d="M6.500 8.500a7 7 0 0 1 4-3" stroke="#fff" stroke-opacity=".85" stroke-width="1.500" stroke-linecap="round" fill="none"/>`)
// ---- three stones, after a title
put('gems', 60, 18, null, [['g1', 11], ['g2', 30], ['g3', 49]].map(([c, x]) => `<path fill="{${c}}" d="M${x} 2.500L${x + 7.5} 9 ${x} 15.500 ${x - 7.5} 9z"/><path fill="#fff" fill-opacity=".3" d="M${x} 2.500L${x + 2} 8 ${x - 7.5} 9z"/>${lead(`M${x} 2.500L${x + 7.5} 9 ${x} 15.500 ${x - 7.5} 9z`, 2.4)}`).join(''))
// ---- the streaks in the sidebar's panes. Made once, as a picture, and laid over every colour.
put('streaks', 260, 260, null, `<filter id="s" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency=".011 .045" numOctaves="3" seed="11" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  2.6 0 0 0 -1.050"/></filter><rect width="260" height="260" filter="url(#s)"/>`)

// ---- the arch over the sidebar: a band of panes that follows the curve, between its own edge and the clear glass the name is written on
const OUT = 'M0 112C2 70 38 52 78 38C98 30 110 18 114 3C118 18 130 30 150 38C190 52 226 70 228 112', IN = 'M11 112C14 88 42 76 74 66C96 60 108 62 114 50C120 62 132 60 154 66C186 76 214 88 217 112'
const arch = (() => {
  const a = trace(OUT, 2)[0].pts, b = trace(IN, 2)[0].pts, at = (pts, t) => Math.round(t * (pts.length - 1)), cuts = [0, 0.1, 0.2, 0.3, 0.395, 0.5, 0.605, 0.7, 0.8, 0.9, 1]
  const order = [3, 2, 7, 1, 2, 2, 1, 7, 2, 3], panes = []
  for (let i = 0; i < 10; i++) panes.push({ c: order[i], d: poly([...a.slice(at(a, cuts[i]), at(a, cuts[i + 1]) + 1), ...b.slice(at(b, cuts[i]), at(b, cuts[i + 1]) + 1).reverse()]) })
  const ribs = cuts.slice(1, -1).filter((t) => t !== 0.5).map((t) => `M${a[at(a, t)].map(n).join(' ')}L${b[at(b, t)].map(n).join(' ')}`).join('')
  const ends = cuts.slice(1, -1).filter((t) => t !== 0.5).flatMap((t) => [a[at(a, t)], b[at(b, t)]]).map((p) => p.map(n))
  return { out: OUT, in: IN, panes, ribs, ends }
})()
// ---- the light it throws: two lancets, leaning, as the sun would lay them on a wall
const cast = (() => {
  const r = chance('sun'), all = []
  for (const [ox, seed] of [[0, 1], [330, 2]]) {
    const cols = 3, rows = 7, w = 96, h = 92, top = (x) => 150 * Math.pow(Math.abs(x - 144) / 144, 1.7)
    const P = Array.from({ length: rows + 1 }, (_, j) => Array.from({ length: cols + 1 }, (_, i) => [i * w + (i && i < cols ? r.from(-16, 16) : 0), j * h + (j && j < rows ? r.from(-14, 14) : 0)]))
    P[0] = P[0].map(([x]) => [x, top(x)]); P[1] = P[1].map(([x, y]) => [x, Math.max(y, top(x) + 20)])
    for (let j = 0; j < rows; j++) for (let i = 0; i < cols; i++) all.push({ c: [1, 2, 3, 2, 5, 8, 7, 4][(i * 3 + j * 5 + seed * 2 + (r.from(0, 1) > 0.7 ? 1 : 0)) % 8], d: poly([P[j][i], P[j][i + 1], P[j + 1][i + 1], P[j + 1][i]].map(([x, y]) => [x + ox + y * 0.62, y * 0.94])) })
  }
  return all
})()
writeFileSync(out('stained.json'), JSON.stringify({ art, arch, cast }))
console.log('stained', Math.round(JSON.stringify({ art, arch, cast }).length / 1024), 'KB', Object.entries(art).map(([k, v]) => `${k} ${(JSON.stringify(v).length / 1024).toFixed(1)}`).join(', '))
