// Draws Art Deco: the brass and the stone in src/look/worlds/deco.json, which ink.ts colours, and its icons. Run it with: node scripts/worlds/deco.mjs
import { readFileSync, writeFileSync } from 'node:fs'
import { chance, ribbon, straight, thin, trace } from './pen.mjs'

const n = (v) => String(+v.toFixed(2))
const line = (d, c, w, more = '') => `<path d="${d}" fill="none" stroke="{${c}}" stroke-width="${w}"${more}/>`
const fill = (d, c, more = '') => `<path d="${d}" fill="{${c}}"${more}/>`

/** A box whose corners go in by steps, like the top of a tower. Moved in by the same amount all round, it still fits inside itself. */
function steps(x0, y0, x1, y1, s, times, t = s) {
  const a = s * times, b = t * times, go = (one) => one.repeat(times)
  return `M${n(x0 + a)} ${n(y0)}H${n(x1 - a)}${go(`v${t}h${s}`)}V${n(y1 - b)}${go(`h${-s}v${t}`)}H${n(x0 + a)}${go(`v${-t}h${-s}`)}V${n(y0 + b)}${go(`h${s}v${-t}`)}z`
}
/** The same, open at the foot: a doorway. */
const door = (x0, y0, x1, y1, s, times) => `M${n(x0)} ${n(y1)}V${n(y0 + s * times)}${`h${s}v${-s}`.repeat(times)}H${n(x1 - s * times)}${`v${s}h${s}`.repeat(times)}V${n(y1)}`

const art = {}

// ---- the way in: black lacquer round the page, and the brass that lines it
{
  const w = 104, side = 13, d = steps(side, 1, w - side, w - side, 7, 2)
  art.portal = { w, h: w, slice: [36, 36, 36, 36], body: fill(`M0 0H${w}V${w}H0z${d}`, 'lacquer', ' fill-rule="evenodd"') + line(steps(side + 1.5, 2.5, w - side - 1.5, w - side - 1.5, 7, 2), 'low', 1) + line(d, 'brass', 2) + line(steps(side - 0.6, 0.4, w - side + 0.6, w - side + 0.6, 7, 2), 'high', 0.7) + line(steps(side + 5, 6, w - side - 5, w - side - 5, 7, 2), 'inlay', 0.9, ' opacity=".6"') }
}
// ---- the edge of an empty page, and what floats over one
{
  const w = 120
  art.panel = { w, h: w, slice: [40, 40, 40, 40], body: line(steps(1, 1, w - 1, w - 1, 8, 3), 'inlay', 1.8) + line(steps(6, 6, w - 6, w - 6, 8, 3), 'inlay', 0.8, ' opacity=".6"') }
  const p = 72
  art.plate = { w: p, h: p, slice: [18, 18, 18, 18], body: fill(steps(0.6, 0.6, p - 0.6, p - 0.6, 4, 2), 'surface') + line(steps(0.7, 0.7, p - 0.7, p - 0.7, 4, 2), 'inlay', 1.3) + line(steps(4.2, 4.2, p - 4.2, p - 4.2, 4, 2), 'inlay', 0.7, ' opacity=".55"') }
}
// ---- a pair of lift doors, half of a frozen fountain in brass on each, and the wall they're let into
{
  const w = 300, h = 200, mid = w / 2
  let jets = '', fine = '', rays = '', arcs = ''
  // Jets of water, the highest in the middle. Each rises, turns over and hangs.
  for (const [a, top, r] of [[3.5, 70, 52], [10.500, 82, 38.500], [17.500, 94, 25], [24.500, 106, 11.500]]) for (const s of [-1, 1]) {
    const x = mid + s * a, arc = (by, k) => `M${n(x + s * by)} ${h}V${top}A${r - by} ${r - by} 0 0 ${s > 0 ? 1 : 0} ${n(x + s * (2 * r - by))} ${top}V${top + k}`
    jets += arc(0, 16); fine += arc(3, 9)
  }
  // A half sun behind them.
  for (let i = 0; i <= 18; i++) { const f = Math.PI + (i / 18) * Math.PI, c = Math.cos(f), s = Math.sin(f), long = i % 2 ? 126 : 160; rays += `M${n(mid + 112 * c)} ${n(122 + 112 * s)}L${n(mid + long * c)} ${n(122 + long * s)}` }
  for (const r of [108, 112]) arcs += `M${mid - r} 122A${r} ${r} 0 0 1 ${mid + r} 122V${h}M${mid - r} 122V${h}`
  const body = fill(`M0 0H${w}V${h}H0z`, 'leaf') + `<g clip-path="url(#in)">${line(rays, 'brass', 1, ' opacity=".75"')}</g>` + line(arcs, 'brass', 0.9, ' opacity=".8"') + line(jets, 'brass', 2) + line(fine, 'high', 0.7, ' opacity=".65"') + line(`M9 9H${w - 9}V${h}M9 9V${h}`, 'brass', 1.3) + line(`M13 13H${w - 13}V${h}M13 13V${h}`, 'brass', 0.7, ' opacity=".6"')
  const defs = `<clipPath id="in"><path d="M15 15H${w - 15}V${h}H15z"/></clipPath>`
  art.left = { w: w / 2, h, slice: null, body: `${defs}${body}${line(`M${mid - 0.7} 0V${h}`, 'high', 1.4)}` }
  art.right = { w: w / 2, h, slice: null, body: `${defs}<g transform="translate(${-w / 2})">${body}${line(`M${mid + 0.7} 0V${h}`, 'high', 1.4)}</g>` }
  const W = 396, H = 244, x = (W - w) / 2, way = `M${x} ${H}V${H - h}H${W - x}V${H}z`
  art.stage = { w: W, h: H, slice: null, body: fill(`${door(1, 1, W - 1, H + 4, 12, 2)}z${way}`, 'lacquer', ' fill-rule="evenodd"') + line(door(1, 1, W - 1, H + 4, 12, 2), 'brass', 2) + line(door(5, 5, W - 5, H + 4, 12, 2), 'brass', 0.8, ' opacity=".6"') + line(door(20, 20, W - 20, H + 4, 9, 1), 'brass', 1.1, ' opacity=".8"') + line(door(33, 31, W - 33, H + 4, 0, 0), 'brass', 0.8, ' opacity=".55"') + line(`M${x - 1} ${H}V${H - h - 1}H${W - x + 1}V${H}`, 'high', 2) }
}
// ---- veins in the marble: cracks that filled up. Each is broken over and over at its middle, so it's rough at every size, and throws off thinner ones.
{
  const w = 1600, h = 1000, r = chance('a quarry in Portoro')
  const crack = (a, b, rough) => { let pts = [a, b]; for (let k = 0, by = rough; k < 7; k++, by *= 0.52) pts = pts.flatMap((p, i) => { if (!i) return [p]; const q = pts[i - 1], dx = p[0] - q[0], dy = p[1] - q[1], f = r.from(-by, by); return [[(p[0] + q[0]) / 2 - dy * f, (p[1] + q[1]) / 2 + dx * f], p] }); return pts }
  const out = [[], [], []]
  const vein = (a, b, wide, deep) => {
    const pts = crack(a, b, 0.2), fat = pts.map(() => r.from(0.35, 1.25))
    out[deep].push(straight(thin(ribbon(pts, (t) => wide * fat[Math.round(t * (pts.length - 1))] * Math.min(1, 0.25 + t * 6, 0.1 + (1 - t) * 4)), 0.22), true, 1))
    if (deep < 2) for (let k = 0; k < [5, 2][deep]; k++) {
      const from = pts[Math.floor(r.from(0.06, 0.9) * pts.length)], turn = Math.atan2(b[1] - a[1], b[0] - a[0]) + r.sign() * r.from(0.2, 0.62), far = Math.hypot(b[0] - a[0], b[1] - a[1]) * r.from(0.1, 0.34)
      vein(from, [from[0] + Math.cos(turn) * far, from[1] + Math.sin(turn) * far], wide * 0.5, deep + 1)
    }
  }
  for (const [x0, y0, x1, y1, wide] of [[-40, 90, 1000, 1060, 3.4], [420, -40, 1660, 820, 2.6], [1040, -40, 1660, 330, 2], [-40, 640, 430, 1040, 2.2], [-40, 360, 620, 1040, 1.3]]) vein([x0, y0], [x1, y1], wide, 0)
  art.veins = { w, h, slice: null, body: out.map((d, k) => fill(d.join(''), 'vein', ` opacity="${[1, 0.8, 0.6][k]}"`)).join('') }
}

writeFileSync('src/look/worlds/deco.json', JSON.stringify({ art }))
for (const [k, a] of Object.entries(art)) console.log(k.padEnd(8), `${a.w} x ${a.h}`, `${(a.body.length / 1024).toFixed(1)} KB`)

// ---- the icons: Lucide's shapes, lettered like a theatre's front. Small round corners are cut straight across, lines are thick going down and thin going across,
// and whatever has an inside is lit from the left, so its right half is in shade.
const names = [...readFileSync('src/look/icons.ts', 'utf8').matchAll(/(\w+) as _\w+/g)].map((m) => m[1])
const kebab = (v) => v.replace(/([a-z])([A-Z])/g, '$1-$2').replace(/([A-Z])([A-Z][a-z])/g, '$1-$2').replace(/([a-zA-Z])(\d)/g, '$1-$2').toLowerCase()
/** A path as absolute steps, so that single corners can be changed. */
function parse(d) {
  const out = []; let p = 0, x = 0, y = 0, sx = 0, sy = 0, cmd = '', px = 0, py = 0
  const skip = () => { while (p < d.length && /[\s,]/.test(d[p])) p++ }
  const num = () => { skip(); const m = /^[-+]?(?:\d*\.\d+|\d+\.?)(?:e[-+]?\d+)?/i.exec(d.slice(p)); p += m[0].length; return +m[0] }
  const flag = () => { skip(); return +d[p++] }
  while (skip(), p < d.length) {
    if (/[a-zA-Z]/.test(d[p])) cmd = d[p++]; else if (cmd === 'M') cmd = 'L'; else if (cmd === 'm') cmd = 'l'
    const rel = cmd === cmd.toLowerCase(), ox = rel ? x : 0, oy = rel ? y : 0, to = () => [num() + ox, num() + oy]
    switch (cmd.toUpperCase()) {
      case 'M': [x, y] = to(); sx = x; sy = y; out.push(['M', x, y]); break
      case 'L': [x, y] = to(); out.push(['L', x, y]); break
      case 'H': x = num() + ox; out.push(['L', x, y]); break
      case 'V': y = num() + oy; out.push(['L', x, y]); break
      case 'C': case 'S': { const a = /c/i.test(cmd) ? to() : [2 * x - px, 2 * y - py], b = to(), e = to(); out.push(['C', ...a, ...b, ...e]); [px, py] = b; [x, y] = e; break }
      case 'Q': { const q = to(), e = to(); out.push(['C', x + (2 / 3) * (q[0] - x), y + (2 / 3) * (q[1] - y), e[0] + (2 / 3) * (q[0] - e[0]), e[1] + (2 / 3) * (q[1] - e[1]), ...e]); [x, y] = e; break }
      case 'A': { const a = [num(), num(), num(), flag(), flag()], e = to(); out.push(['A', ...a, ...e]); [x, y] = e; break }
      case 'Z': out.push(['Z']); x = sx; y = sy; break
      default: throw new Error(`unknown command ${cmd}`)
    }
  }
  return out
}
function cut(segs) {
  let x = 0, y = 0, sx = 0, sy = 0
  return segs.map((s) => {
    const c = s[0], far = c === 'Z' ? 0 : Math.hypot(s.at(-2) - x, s.at(-1) - y), small = (c === 'A' && s[1] <= 2.6 && far < 1.96 * s[1]) || (c === 'C' && far < 3.1)
    if (c === 'Z') { x = sx; y = sy } else { x = s.at(-2); y = s.at(-1); if (c === 'M') { sx = x; sy = y } }
    return small ? ['L', x, y] : s
  })
}
/** Written for a pen that's wider than it's tall: the numbers are squashed here, and the drawing is stretched back by its transform. */
const write = (segs, kx = 1, ky = 1) => segs.map(([c, ...v]) => (c === 'Z' ? 'z' : c === 'A' ? `A${n(v[0] / kx)} ${n(v[1] / ky)} ${v[2]} ${v[3]} ${v[4]} ${n(v[5] / kx)} ${n(v[6] / ky)}` : c + v.map((q, i) => n(q / (i % 2 ? ky : kx))).join(' '))).join('')
function shapes(name) {
  // An icon that's had another name is a pointer to the new one.
  const at = 'node_modules/@lucide/svelte/dist/icons/', to = /from ["']\.\/([\w-]+)\.svelte["']/.exec(readFileSync(`${at}${kebab(name)}.js`, 'utf8')), m = /__iconData = (\{[^\n]*\});/.exec(readFileSync(`${at}${to?.[1]}.svelte`, 'utf8'))
  if (!m) throw new Error(`no drawing for ${name}`)
  return JSON.parse(m[1]).node.map(([tag, a]) => {
    if (/h0?\.01$/.test(a.d ?? '')) { const [x, y] = a.d.match(/[\d.]+/g).map(Number); return [['M', x - 0.9, y], ['L', x + 0.9, y]] }
    const k = (key) => +(a[key] ?? 0)
    if (tag === 'path') return cut(parse(a.d))
    if (tag === 'circle') return [['M', k('cx') - k('r'), k('cy')], ['A', k('r'), k('r'), 0, 1, 1, k('cx') + k('r'), k('cy')], ['A', k('r'), k('r'), 0, 1, 1, k('cx') - k('r'), k('cy')], ['Z']]
    if (tag === 'line') return [['M', k('x1'), k('y1')], ['L', k('x2'), k('y2')]]
    if (tag === 'rect') return cut(parse(`M${k('x') + 2} ${k('y')}h${k('width') - 4}l2 2v${k('height') - 4}l-2 2h${4 - k('width')}l-2-2v${4 - k('height')}z`))
    throw new Error(`${name} has a ${tag}`)
  })
}
/** The part of a closed shape that's to the right of x. */
const shade = (pts, x) => pts.flatMap((a, i) => { const b = pts[(i + 1) % pts.length], inside = a[0] >= x; return [...(inside ? [a] : []), ...(inside !== b[0] >= x ? [[x, a[1] + ((b[1] - a[1]) * (x - a[0])) / (b[0] - a[0])]] : [])] })
const WIDE = 1.26, TALL = 0.7
const draw = (name) => {
  // A star has ten facets, and every other one is in shade.
  if (name === 'Star') { const p = (i, r) => [12 + r * Math.sin((i * Math.PI) / 5), 12.8 - r * Math.cos((i * Math.PI) / 5)], ring = Array.from({ length: 10 }, (_, i) => p(i, i % 2 ? 4.3 : 10.6)); return `<path d="${[0, 2, 4, 6, 8].map((i) => straight([ring[i], ring[i + 1], [12, 12.8]], true)).join('')}" fill="currentColor" opacity=".36"/><path d="${straight(ring, true)}" stroke="currentColor" stroke-width="1.6"/>` }
  const all = shapes(name), dark = all.flatMap((s) => trace(write(s), 0.4)).flatMap((s) => {
    const xs = s.pts.map((q) => q[0]), ys = s.pts.map((q) => q[1]), [l, r] = [Math.min(...xs), Math.max(...xs)], ends = Math.hypot(s.pts[0][0] - s.pts.at(-1)[0], s.pts[0][1] - s.pts.at(-1)[1])
    return (s.closed || ends < 1) && (r - l) * (Math.max(...ys) - Math.min(...ys)) > 50 ? [straight(thin(shade(s.pts, (l + r) / 2), 0.03), true)] : []
  })
  return (dark.length ? `<path d="${dark.join('')}" fill="currentColor" opacity=".34"/>` : '') + `<path transform="scale(${WIDE} ${TALL})" d="${all.map((s) => write(s, WIDE, TALL)).join('')}" stroke="currentColor" stroke-width="2" stroke-linejoin="miter" stroke-miterlimit="5"/>`
}
const icons = JSON.stringify({ box: 24, draw: Object.fromEntries(names.map((name) => [name, draw(name)])) })
writeFileSync('src/look/worlds/icons/deco.json', icons)
console.log(names.length, 'icons', (icons.length / 1024).toFixed(0), 'KB')
