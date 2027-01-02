// Draws every icon again for the worlds: with a brush, with a pen, as a chart of stars, in tinted glass, as cut lead and for a printed comic.
// The shapes are Lucide's. Run it after adding an icon: node scripts/worlds/icons.mjs
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { brush, joints, pen, star, trace } from './pen.mjs'
const names = [...readFileSync('src/look/icons.ts', 'utf8').matchAll(/(\w+) as _\w+/g)].map((m) => m[1])
const kebab = (n) => n.replace(/([a-z])([A-Z])/g, '$1-$2').replace(/([A-Z])([A-Z][a-z])/g, '$1-$2').replace(/([a-zA-Z])(\d)/g, '$1-$2').toLowerCase()
/** Everything in an icon as paths. */
function lines(name) {
  // An icon that's had another name is a pointer to the new one.
  const at = 'node_modules/@lucide/svelte/dist/icons/', to = /from ["']\.\/([\w-]+)\.svelte["']/.exec(readFileSync(`${at}${kebab(name)}.js`, 'utf8'))
  const text = to ? readFileSync(`${at}${to[1]}.svelte`, 'utf8') : ''
  const m = /__iconData = (\{[^\n]*\});/.exec(text)
  if (!m) throw new Error(`no drawing for ${name}`)
  return JSON.parse(m[1]).node.map(([tag, a]) => {
    const n = (k) => +(a[k] ?? 0)
    // Starting from a fixed point means the same thing, and goes on meaning it when something is drawn before it.
    if (tag === 'path') return a.d.replace(/^m\s*(-?\d*\.?\d+)[\s,]*(-?\d*\.?\d+)\s*(?=(.?))/, (_, x, y, next) => `M${x} ${y}${/[\d.-]/.test(next) ? 'l' : ''}`)
    if (tag === 'circle') return `M${n('cx') - n('r')} ${n('cy')}a${n('r')} ${n('r')} 0 1 1 ${2 * n('r')} 0a${n('r')} ${n('r')} 0 1 1 ${-2 * n('r')} 0z`
    if (tag === 'ellipse') return `M${n('cx') - n('rx')} ${n('cy')}a${n('rx')} ${n('ry')} 0 1 1 ${2 * n('rx')} 0a${n('rx')} ${n('ry')} 0 1 1 ${-2 * n('rx')} 0z`
    if (tag === 'line') return `M${n('x1')} ${n('y1')}L${n('x2')} ${n('y2')}`
    if (tag === 'polyline' || tag === 'polygon') return `M${a.points.trim().replace(/\s+/g, 'L').replace(/,/g, ' ')}${tag === 'polygon' ? 'z' : ''}`
    if (tag === 'rect') {
      const x = n('x'), y = n('y'), w = n('width'), h = n('height'), r = Math.min(+(a.rx ?? a.ry ?? 0), w / 2, h / 2)
      return r ? `M${x + r} ${y}h${w - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${h - 2 * r}a${r} ${r} 0 0 1-${r} ${r}h-${w - 2 * r}a${r} ${r} 0 0 1-${r}-${r}v-${h - 2 * r}a${r} ${r} 0 0 1 ${r}-${r}z` : `M${x} ${y}h${w}v${h}h-${w}z`
    }
    throw new Error(`${name} has a ${tag}`)
  })
}
const path = (d, more = '') => `<path ${more}d="${d}"/>`
const ink = (d) => path(d, 'fill="currentColor" ')
const line = (d, w, more = '') => path(d, `stroke="currentColor" stroke-width="${w}" ${more}`)
const round = 'stroke-linecap="round" stroke-linejoin="round" '
/** What has an inside worth tinting: closed, or ending close to where it began. */
const whole = (ds) => ds.flatMap((d) => trace(d, 1).map((s, i) => ({ s, d: d.split(/(?=[Mm])/)[i] ?? d }))).filter(({ s }) => {
  const [a, b] = [s.pts[0], s.pts.at(-1)], xs = s.pts.map((p) => p[0]), ys = s.pts.map((p) => p[1])
  return (s.closed || Math.hypot(a[0] - b[0], a[1] - b[1]) < 1) && (Math.max(...xs) - Math.min(...xs)) * (Math.max(...ys) - Math.min(...ys)) > 12
}).map(({ s }) => `M${s.pts.map((p) => p.map((v) => +v.toFixed(1)).join(' ')).join('L')}z`)
const HANDS = {
  brush: (n, ds) => ink(ds.map((d, i) => brush(d, `${n} ${i}`)).join('')),
  pen: (n, ds) => ink(ds.map((d, i) => pen(d, `${n} ${i}`)).join('')),
  /** Thin lines, and a star at a few of their ends: the ones furthest from each other. */
  chart: (n, ds) => {
    const ends = ds.flatMap(joints), at = []
    const far = (p) => Math.min(...at.map((q) => Math.hypot(p[0] - q[0], p[1] - q[1])))
    if (ends.length) at.push(ends.reduce((a, b) => (b[0] - b[1] > a[0] - a[1] ? b : a)))
    while (at.length < 3 && ends.length) { const next = ends.reduce((a, b) => (far(b) > far(a) ? b : a)); if (far(next) < 6) break; at.push(next) }
    return line(ds.join(''), 1.4, round) + ink(at.map(([x, y], i) => star(x, y, [3.1, 2.2, 1.8][i], 0.16)).join(''))
  },
  /** Tinted like a piece of sea glass, with soft thick edges. */
  glass: (n, ds) => whole(ds).map((d) => path(d, 'fill="currentColor" opacity=".26" ')).join('') + line(ds.join(''), 2.1, round),
  /** Cut glass held in lead: solid pieces, square joints. */
  lead: (n, ds) => whole(ds).map((d) => path(d, 'fill="currentColor" opacity=".42" ')).join('') + line(ds.join(''), 2.3, 'stroke-linejoin="bevel" stroke-linecap="square" '),
  /** Printed: a fat black line, and a colour that's slipped a little to one side. */
  print: (n, ds) => whole(ds).map((d) => path(d, 'class="slip" transform="translate(1.700 1.700)" ')).join('') + line(ds.join(''), 2.7, round),
}
const out = {}
for (const [hand, draw] of Object.entries(HANDS)) { out[hand] = { box: 24, draw: Object.fromEntries(names.map((n) => [n, draw(n, lines(n))])) } }
mkdirSync('src/look/worlds', { recursive: true })
for (const [hand, set] of Object.entries(out)) { const s = JSON.stringify(set); writeFileSync(`src/look/worlds/icons/${hand}.json`, s); console.log(hand, names.length, 'icons', (s.length / 1024).toFixed(0), 'KB') }
