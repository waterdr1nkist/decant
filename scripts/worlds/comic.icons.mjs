// The printed hand, for Comic: every icon inked with a brush, over a colour that's slipped a little to one side.
// The shapes are Lucide's. Run it after adding an icon: node scripts/worlds/comic.icons.mjs
import { readFileSync, writeFileSync } from 'node:fs'
import { bend, length, pack, ribbon, smooth, strokes, thin, trace, wander } from './pen.mjs'

const names = [...readFileSync('src/look/icons.ts', 'utf8').matchAll(/(\w+) as _\w+/g)].map((m) => m[1])
const kebab = (n) => n.replace(/([a-z])([A-Z])/g, '$1-$2').replace(/([A-Z])([A-Z][a-z])/g, '$1-$2').replace(/([a-zA-Z])(\d)/g, '$1-$2').toLowerCase()
/** Everything in an icon as paths. An icon that's had another name is a pointer to the new one. */
function lines(name) {
  const at = 'node_modules/@lucide/svelte/dist/icons/', to = /from ["']\.\/([\w-]+)\.svelte["']/.exec(readFileSync(`${at}${kebab(name)}.js`, 'utf8')), m = /__iconData = (\{[^\n]*\});/.exec(readFileSync(`${at}${to[1]}.svelte`, 'utf8'))
  return JSON.parse(m[1]).node.map(([tag, a]) => {
    const n = (k) => +(a[k] ?? 0)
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
/** A round dab of ink, wound the same way as a ribbon, so that they add up where they overlap. */
const dab = (x, y, r) => `M${pack([x - r, y], 100)}a${pack([r, r], 100)} 0 1 0 ${pack([2 * r, 0], 100)}a${pack([r, r], 100)} 0 1 0 ${pack([-2 * r, 0], 100)}z`
const box = (pts) => { const xs = pts.map((p) => p[0]), ys = pts.map((p) => p[1]); return [Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys)] }
/** A brush that's pressed harder going down and to the right, and that lands and leaves with a rounded tip. */
function stroke(s, seed, wide) {
  const long = length(s.pts), w = wander(seed), [bw, bh] = box(s.pts)
  // A dot, like the eye of a picture's sun.
  if (long < 0.5) return dab(...s.pts[0], wide * 0.6)
  const pts = s.closed ? [...s.pts.slice(0, -1), ...s.pts.slice(0, 4)] : s.pts
  const shape = ribbon(pts, (t, a) => {
    const press = 0.86 + 0.3 * Math.max(0, Math.sin(a + 0.35)) ** 1.2 + 0.07 * Math.abs(Math.sin(a)), at = t * long, end = s.closed ? 1 : Math.min(1, 0.62 + at / 1.2, 0.5 + (long - at) / 1.5)
    return wide * press * (1 + 0.07 * w(at / 4)) * end
  })
  // Round off both ends, which a ribbon leaves cut straight.
  return smooth(thin(shape, 0.07), true, 2) + (s.closed || Math.max(bw, bh) < 0.6 ? '' : dab(...s.pts[0], wide * 0.36) + dab(...s.pts.at(-1), wide * 0.33))
}
/** Where two strokes meet at a corner, the ink fills it. */
const corners = (s, wide) => s.pts.filter((_, i) => i && i < s.pts.length - 1 && bend(s.pts, i) > 0.75).concat(s.closed && bend([s.pts.at(-2), s.pts[0], s.pts[1]], 1) > 0.75 ? [s.pts[0]] : []).map((p) => dab(...p, wide * 0.5)).join('')
const near = (s) => { const [a, b] = [s.pts[0], s.pts.at(-1)]; return s.closed || Math.hypot(a[0] - b[0], a[1] - b[1]) < 1 }
const poly = (pts) => `M${thin(pts, 0.06).map((p) => p.map((v) => +v.toFixed(1)).join(' ')).join('L')}z`

/** Plates of colour for what has no inside of its own to fill, or a better one than the sum of its parts. */
const PLATES = {
  Repeat: 'M3 9a3.500 3.500 0 0 1 3.500-4H17V2.500l4.500 4L17 10.500V8.500H7L3 12zM21 15a3.500 3.500 0 0 1-3.500 4H7v2.500l-4.500-4L7 13.500v2h10L21 12z',
  Download: 'M9.500 3h5v7h3.800L12 16.300 5.700 10h3.800z', Minimize2: 'M14 10V4.200l2.300 2.300L21 2.500 21.500 3l-4 4.700L19.800 10zM10 14v5.800l-2.300-2.300L3 21.500 2.500 21l4-4.700L4.200 14z',
  ShieldCheck: 'M12 2.200l8 3.300v7.300c0 5-3.500 7.700-8 9.200-4.500-1.500-8-4.200-8-9.200V5.500z', AudioLines: 'M1.500 9.500h2v5h-2zM5 5.500h2.500v12.500H5zM8.800 2.500h2.500v19H8.800zM12.800 7.500h2.400v9h-2.400zM16.600 4.500H19v14h-2.400zM20.500 9.500h2v5h-2z',
  History: 'M12 3a9 9 0 1 1-9 9A9 9 0 0 1 12 3z', Scissors: 'M3 6a3.100 3.100 0 1 1 6.200 0A3.100 3.100 0 0 1 3 6zM3 18a3.100 3.100 0 1 1 6.200 0A3.100 3.100 0 0 1 3 18z',
  TextCursorInput: 'M4 7.500h16a1 1 0 0 1 1 1v7a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1v-7a1 1 0 0 1 1-1z', Clapperboard: 'M3.200 11.200h17.600V19a2 2 0 0 1-2 2H5.200a2 2 0 0 1-2-2zM3 8L19.800 3.200l.8 3L3.600 11z',
  FolderOpen: 'M7.300 10.500H21l-2.200 9.500H3.500z', Trash2: 'M5 6.500h14V20a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2z', Eraser: 'M7 21l-4.300-4.300a2 2 0 0 1 0-2.800l9.900-9.900a2 2 0 0 1 2.800 0l5.600 5.600a2 2 0 0 1 0 2.800L13 21z', Flag: 'M4 4c4-2 7 2 11 1 2 0 4-1 5-1v10c-4 2-7-2-11-1-2 0-4 1-5 1z',
  ScanFace: 'M12 5.500a6.500 6.500 0 1 1 0 13 6.500 6.500 0 0 1 0-13z', EyeOff: 'M2 12c3-6 7-7 10-7s7 1 10 7c-3 6-7 7-10 7s-7-1-10-7z', SquareSplitHorizontal: 'M3 5h6v14H3zM15 5h6v14h-6z', ClipboardPaste: 'M4 4h15v9H11v8H4z', FilePlus2: 'M4 3h10l5 5v6h-5v7H4z',
  MonitorDot: 'M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z',
}
/** Small signs that sit inside buttons and menus. They're read, not looked at, so they stay plain ink. */
const PLAIN = new Set(['ArrowDown', 'ArrowLeft', 'ArrowRight', 'ArrowUp', 'Check', 'ChevronDown', 'Minus', 'Plus', 'X', 'Slash', 'LoaderCircle', 'Bold', 'Italic', 'Type', 'Undo2', 'Redo2', 'ZoomIn', 'ZoomOut', 'Maximize', 'Minimize'])
const SLIP = 'transform="translate(1.700 1.600)"'
function print(name) {
  const ds = lines(name), subs = ds.flatMap((d) => trace(d, 0.5)), wide = 2.55
  const whole = PLAIN.has(name) ? '' : PLATES[name] ?? subs.filter((s) => near(s) && box(s.pts)[0] * box(s.pts)[1] > 12).map((s) => poly(s.pts)).join('')
  const ink = subs.map((s, i) => strokes(s, 0.75).map((k, n) => stroke(k, `${name} ${i} ${n}`, wide)).join('') + corners(s, wide * 0.94)).join('')
  return (whole ? `<path class="slip" ${SLIP} d="${whole}"/>` : '') + `<path fill="currentColor" d="${ink}"/>`
}
const out = { box: 24, draw: Object.fromEntries(names.map((n) => [n, print(n)])) }, s = JSON.stringify(out)
writeFileSync('src/look/worlds/icons/print.json', s)
console.log(names.length, 'icons', (s.length / 1024).toFixed(0), 'KB')
