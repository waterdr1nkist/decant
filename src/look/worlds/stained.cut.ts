// Cuts Stained Glass's window to fit whatever the sidebar holds. StainedFront.svelte measures where the buttons and the strips are, and this works out the
// arch over them, a pane behind each, the lead between them and the light on it all, as SVG. However many tools there are, and however long their names in
// whichever language, the lead goes round them. It's apart from the page so that it can be tried on its own.

export type Pt = readonly [number, number]
export type Box = { x: number; y: number; w: number; h: number }
/** A button. `keep` is its icon and its words, which no lead may cross. */
export type Cell = Box & { id: string; keep: Box }
export type Group = { /** The strip its name is on. */ head: Box | null; cells: Cell[] }
/** Everything is measured from the sidebar's own corner, and what's in the list from the top of the list, as if it hadn't been scrolled. */
export type Plan = {
  w: number; h: number; /** Where the arch springs from the sides. */ head: number; /** The search button, which is the eye of the rose. */ eye: { x: number; y: number; r: number }
  /** Strips of milky glass that go right across, from the top: the name first, then the shortcuts. */ strips: Box[]
  /** Clips and Record, and what's at the bottom. */ top: Cell[]; end: Cell[]
  list: { box: Box; groups: Group[] } | null; slim: boolean
}
/** A pane with something on it, and where its middle is. */
export type Pane = { id: string; d: string; x: number; y: number; w: number; h: number; listed: boolean }
/** What stays put, then what scrolls: first the glass, then the lead that goes over it. */
export type Cut = { glass: string; lead: string; listGlass: string; listLead: string; panes: Pane[]; plan: Plan }

/** What each tool is made of. Warm and cold take turns, so that neighbours never look alike. */
const HUE: Record<string, string> = { clips: 'cobalt', record: 'ruby', convert: 'emerald', download: 'copper', compress: 'plum', clean: 'azure', video: 'amber', sound: 'violet', photo: 'teal', pdf: 'garnet', rename: 'indigo', history: 'moss', settings: 'smoke', help: 'garnet' }
const SPARE = ['cobalt', 'ruby', 'emerald', 'amber', 'violet', 'teal', 'plum', 'azure']
export const hue = (id: string) => HUE[id] ?? SPARE[[...id].reduce((k, c) => k + c.charCodeAt(0), 0) % SPARE.length]

/** How wide the coloured border is, with the lead on both sides of it, and how far the stone reaches past it all. */
export const RIM = 14, STONE = 9
const LEAD = 4.4

const n = (v: number) => +v.toFixed(1)
const line = (pts: readonly Pt[]) => pts.map(([x, y], i) => `${i ? 'L' : 'M'}${n(x)} ${n(y)}`).join('')
const shape = (pts: readonly Pt[]) => `${line(pts)}z`
const rect = (x: number, y: number, w: number, h: number): Pt[] => [[x, y], [x + w, y], [x + w, y + h], [x, y + h]]
const gem = (x: number, y: number, w: number, h: number): Pt[] => [[x, y - h], [x + w, y], [x, y + h], [x - w, y]]
const circle = (x: number, y: number, r: number) => `M${n(x - r)} ${n(y)}a${n(r)} ${n(r)} 0 1 1 ${n(r * 2)} 0a${n(r)} ${n(r)} 0 1 1 ${n(-r * 2)} 0z`
const clamp = (lo: number, v: number, hi: number) => (lo > hi ? (lo + hi) / 2 : Math.min(hi, Math.max(lo, v)))
/** Even, repeatable chance, so that the same window is always cut the same way. */
function chance(seed: string) {
  let a = [...seed].reduce((h, c) => Math.imul(h ^ c.charCodeAt(0), 16777619), 2166136261)
  return (lo: number, hi: number) => { a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return lo + (((t ^ (t >>> 14)) >>> 0) / 4294967296) * (hi - lo) }
}

/** An arch, as rings that share their middles, so it can be drawn again further in and stay just as far from the first all the way round. Higher than half
 *  its width, it's struck from two points like a lancet. Lower, from four, like a Tudor window. */
function arch(w: number, h: number, foot: number) {
  const a = w / 2, turn = h >= a * 1.02 ? 0 : 0.8, r1 = turn ? h * 0.56 : 0, jx = r1 * (1 - Math.cos(turn)), jy = r1 * Math.sin(turn), px = a - jx, py = h - jy
  const r2 = (px * px + py * py) / (2 * (px * Math.cos(turn) - py * Math.sin(turn))), cx = jx + r2 * Math.cos(turn), cy = foot - jy + r2 * Math.sin(turn)
  const end = (d: number) => Math.acos(Math.min(1, (cx - a) / (r2 - d)))
  /** A point `t` of the way round its left half, `d` in from the edge. */
  const at = (t: number, d: number): Pt => (t < turn ? [r1 - (r1 - d) * Math.cos(t), foot - (r1 - d) * Math.sin(t)] : [cx - (r2 - d) * Math.cos(t), cy - (r2 - d) * Math.sin(t)])
  const part = (from: number, to: number, d: number): Pt[] => { const k = Math.max(2, Math.ceil(((to - from) * r2) / 5)); return Array.from({ length: k + 1 }, (_, i) => at(from + ((to - from) * i) / k, d)) }
  /** Its whole edge, from one foot over the top to the other. */
  const whole = (d: number): Pt[] => { const l = part(0, end(d), d); return [...l, ...l.slice(0, -1).reverse().map(([x, y]): Pt => [w - x, y])] }
  /** Where its left side is at a certain height. */
  const left = (y: number, d: number) => (y >= foot ? d : turn && y > foot - (r1 - d) * Math.sin(turn) ? r1 - Math.sqrt((r1 - d) ** 2 - (foot - y) ** 2) : cx - Math.sqrt(Math.max(0, (r2 - d) ** 2 - (cy - y) ** 2)))
  /** The largest circle that fits under it with its middle at this height. */
  const fits = (y: number, d: number) => (y > foot ? a - d : Math.min(a - d, r2 - d - Math.hypot(cx - a, cy - y)))
  return { whole, part, at, end, left, fits, tip: cy - Math.sqrt(r2 * r2 - (cx - a) ** 2), long: r1 * turn + r2 * (end(RIM / 2) - turn) }
}

// ---- what a pane is made of
/** Glass is drawn from the melt as a sheet, which leaves fine ripples all in one direction, and a seed or two: a bubble that was pulled long with it. */
function grain(id: string, seed: string, turn: number) {
  const r = chance(seed), W = 84, H = 240
  let g = ''
  for (let i = 0; i < 17; i++) {
    const x = (i + r(0.1, 0.9)) * (W / 17), a = r(-3, 3), b = r(-3, 3), light = r(0, 1) < 0.84, w = r(0.5, light ? 2.6 : 1.4), o = r(0.05, light ? 0.16 : 0.1)
    const d = (k: number) => `M${n(x + k)} 0C${n(x + k + a)} ${H * 0.2} ${n(x + k + b)} ${H * 0.35} ${n(x + k + (a + b) / 3)} ${H / 2}S${n(x + k - a)} ${H * 0.8} ${n(x + k)} ${H}`
    g += `<path d="${d(0)}${d(-W)}${d(W)}" stroke="${light ? '#fff' : '#000'}" stroke-opacity="${o.toFixed(2)}" stroke-width="${n(w)}"/>`
  }
  for (let i = 0; i < 4; i++) { const x = r(6, W - 6), y = r(10, H - 10), h = r(1.6, 3.4); g += `<ellipse cx="${n(x)}" cy="${n(y)}" rx=".8" ry="${n(h)}" stroke="none" fill="#fff" fill-opacity=".34"/>` }
  return `<pattern id="${id}" width="${W}" height="${H}" patternUnits="userSpaceOnUse" patternTransform="rotate(${turn})"><g fill="none">${g}</g></pattern>`
}
const GRAINS = [[14, 'first'], [-31, 'second'], [71, 'third'], [-64, 'fourth']] as const
/** What every drawing here paints with. The colours themselves are in stained.css. */
export const paints = (u: string) => `<defs>${GRAINS.map(([turn, seed], i) => grain(`${u}g${i}`, seed, turn)).join('')}
<radialGradient id="${u}lit" cx=".3" cy=".12" r="1.05"><stop stop-color="#fff" stop-opacity=".3"/><stop offset=".34" stop-color="#fff" stop-opacity=".07"/><stop offset=".62" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity=".34"/></radialGradient>
<linearGradient id="${u}milk" x2=".25" y2="1"><stop style="stop-color:var(--milk-1)"/><stop offset=".55" style="stop-color:var(--milk-2)"/><stop offset="1" style="stop-color:var(--milk-3)"/></linearGradient></defs>`

/** Draws with the light coming from the upper left: panes, and the lead that goes over them. */
function easel(u: string) {
  let k = 0, glass = ''
  const lines: Record<string, string> = {}, blobs: [number, number, number][] = [], gems: [number, number, number, string][] = []
  return {
    /** Glass, bevelled and rippled. */
    pane(d: string, colour: string) {
      const milk = colour === 'milk', id = `${u}c${k++}`
      glass += `<clipPath id="${id}"><path d="${d}"/></clipPath><g clip-path="url(#${id})"><path d="${d}" ${milk ? `fill="url(#${u}milk)"` : `style="fill:var(--${colour})"`}/>${milk ? '' : `<path d="${d}" fill="url(#${u}lit)"/>`}<path class="${milk ? 'faint' : 'grain'}" d="${d}" fill="url(#${u}g${milk ? 2 : k % 4})"/>`
        + `<path d="${d}" fill="none" stroke="#000" stroke-opacity="${milk ? 0.1 : 0.34}" stroke-width="7" transform="translate(-1.6 -1.9)"/><path d="${d}" fill="none" stroke="#fff" stroke-opacity="${milk ? 0.8 : 0.42}" stroke-width="6.4" transform="translate(1.5 1.7)"/></g>`
    },
    /** One too small for any of that. */
    slip(d: string, colour: string) { glass += `<path d="${d}" style="fill:var(--${colour})"/><path d="${d}" fill="url(#${u}lit)"/>` },
    raw(svg: string) { glass += svg },
    lead(pts: readonly Pt[], w = LEAD, closed = false) { lines[w] = (lines[w] ?? '') + (closed ? shape(pts) : line(pts)) },
    ring(x: number, y: number, r: number, w = LEAD) { lines[w] = (lines[w] ?? '') + circle(x, y, r) },
    joint(x: number, y: number, s = 1) { blobs.push([x, y, s]) },
    /** A round jewel, let in where leads cross. */
    jewel(x: number, y: number, r: number, colour: string) { gems.push([x, y, r, colour]) },
    /** The glass, with the dirt that gathers along the lead however often it's cleaned. */
    glass: () => glass + Object.entries(lines).map(([w, d]) => `<path class="dirt" d="${d}" stroke-width="${n(+w + 7)}"/><path class="dirt" d="${d}" stroke-width="${n(+w + 3)}"/>`).join(''),
    /** A strip of lead is rounded: dark where it meets the glass, and light along the side that's turned to the light. Where two meet, a blob of solder holds them. */
    lines: () => {
      const all = Object.entries(lines), each = (c: string, f: (w: number) => number, more = '') => `<g class="${c}"${more}>${all.map(([w, d]) => `<path d="${d}" stroke-width="${n(f(+w))}"/>`).join('')}</g>`
      const blob = (f: number, dx: number, dy: number) => blobs.map(([x, y, s], i) => `<ellipse cx="${n(x + dx * s)}" cy="${n(y + dy * s)}" rx="${n(3.5 * f * s)}" ry="${n(3 * f * s)}" transform="rotate(${(i * 47) % 180} ${n(x)} ${n(y)})"/>`).join('')
      return each('dark', (w) => w) + each('body', (w) => w * 0.62) + each('glow', (w) => Math.max(0.7, w * 0.2), ' transform="translate(-.55 -.7)"') + `<g class="tin-1">${blob(1, 0, 0)}</g><g class="tin-2">${blob(0.72, -0.1, -0.15)}</g><g class="tin-3">${blob(0.3, -0.9, -1)}</g>`
        + gems.map(([x, y, r, c]) => `<circle class="set" cx="${n(x)}" cy="${n(y)}" r="${n(r + 1.9)}"/><circle class="collar" cx="${n(x)}" cy="${n(y)}" r="${n(r + 1)}"/><circle cx="${n(x)}" cy="${n(y)}" r="${n(r)}" style="fill:var(--${c})"/><circle cx="${n(x)}" cy="${n(y)}" r="${n(r)}" fill="url(#${u}lit)"/><ellipse cx="${n(x - r * 0.3)}" cy="${n(y - r * 0.42)}" rx="${n(r * 0.36)}" ry="${n(r * 0.22)}" fill="#fff" fill-opacity=".8"/>`).join('')
    },
  }
}
type Easel = ReturnType<typeof easel>

// ---- the panes that tools are on
/** The part of a lead between two heights. */
function between(pts: readonly Pt[], from: number, to: number): Pt[] {
  const at = (y: number): Pt => { for (let i = 1; i < pts.length; i++) if (pts[i][1] >= y) { const [a, b] = [pts[i - 1], pts[i]], f = (y - a[1]) / (b[1] - a[1] || 1); return [a[0] + (b[0] - a[0]) * f, y] } return pts.at(-1)! }
  return [at(from), ...pts.filter(([, y]) => y > from + 0.5 && y < to - 0.5), at(to)]
}
/** A strip of lead that sags a little. */
const bow = (a: Pt, b: Pt, sag: number): Pt[] => Array.from({ length: 9 }, (_, i) => { const t = i / 8; return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t + 4 * sag * t * (1 - t)] as Pt })

/** Cuts a group: one stem winds down the middle, and the strips between the rows bend to meet it. One that's alone in its row gets the whole width. */
function cut(e: Easel, cells: Cell[], x0: number, x1: number, seed: string, listed: boolean, out: Pane[], wild = 1) {
  if (!cells.length) return
  const r = chance(seed), rows: Cell[][] = []
  for (const c of cells) { const row = rows.at(-1); if (row && Math.abs(row[0].y - c.y) < 3) row.push(c); else rows.push([c]) }
  for (const row of rows) row.sort((a, b) => a.x - b.x)
  const last = rows.length, edge = [rows[0][0].y, ...rows.map((row) => row[0].y + row[0].h)], flip = r(0, 1) < 0.5 ? 1 : -1, pair = (i: number) => (rows[i]?.length ?? 1) > 1, split = (i: number) => pair(i - 1) || pair(i)
  const mid = (row: Cell[]) => (row.length > 1 ? (row[0].x + row[0].w + row[1].x) / 2 : (x0 + x1) / 2)
  /** What a lead has to stay clear of: the words to its left and right, or above and below. */
  const aside = (row: Cell[] | undefined, by: number) => (row && row.length > 1 ? [Math.max(x0 + 20, row[0].keep.x + row[0].keep.w + by), Math.min(x1 - 20, row[1].keep.x - by)] : [x0 + 20, x1 - 20])
  const clear = (i: number, side: number, y: number) => { const up = rows[i - 1]?.[side] ?? rows[i - 1]?.[0], low = rows[i]?.[side] ?? rows[i]?.[0]; return clamp(up ? up.keep.y + up.keep.h + 3.5 : -1e4, y, low ? low.keep.y - 3.5 : 1e4) }
  // The stem's joints, one at each strip between two rows.
  const knots = edge.map((y, i): Pt => {
    const near = [rows[i - 1], rows[i]].filter((row) => row && row.length > 1), x = mid(near[0] ?? rows[0]) + (i % 2 ? 1 : -1) * flip * r(6, 11) * wild, room = near.map((row) => aside(row, 5))
    return [clamp(Math.max(x0 + 20, ...room.map((v) => v[0])), x, Math.min(x1 - 20, ...room.map((v) => v[1]))), i && i < last ? clear(i, 1, clear(i, 0, y + r(-3, 3) * wild)) : y]
  })
  // Smoothly through all of them, and never over a word.
  const stem: Pt[] = []
  for (let i = 0; i < last; i++) {
    const a = knots[i], b = knots[i + 1], p = knots[i - 1] ?? a, q = knots[i + 2] ?? b, [lo, hi] = aside(rows[i], 4)
    for (let k = i ? 1 : 0; k <= 10; k++) { const t = k / 10, x = 0.5 * (2 * a[0] + (b[0] - p[0]) * t + (2 * p[0] - 5 * a[0] + 4 * b[0] - q[0]) * t * t + (3 * a[0] - p[0] - 3 * b[0] + q[0]) * t * t * t); stem.push([k % 10 ? clamp(lo, x, hi) : x, a[1] + (b[1] - a[1]) * t]) }
  }
  // The strips between rows, left and right of the stem. They don't always meet, as they wouldn't in a real one.
  const arms = edge.map((y, i): { l: Pt[]; r: Pt[] } => {
    const [kx, ky] = knots[i]
    if (!i || i === last) return { l: [[x0, y], [kx, y]], r: [[kx, y], [x1, y]] }
    const apart = split(i) && r(0, 1) < 0.5 ? r(3.5, 6) * wild * (r(0, 1) < 0.5 ? 1 : -1) : 0, on = (side: number, h: number): Pt => (split(i) ? between(stem, clear(i, side, h), 1e4)[0] : [kx, ky])
    return { l: bow([x0, clear(i, 0, y + r(-4, 4) * wild)], on(0, ky + apart / 2), r(-1.6, 1.6) * wild), r: bow(on(1, ky - apart / 2), [x1, clear(i, 1, y + r(-4, 4) * wild)], r(-1.6, 1.6) * wild) }
  })
  rows.forEach((row, i) => {
    const up = arms[i], low = arms[i + 1], [ul, ur, ll, lr] = [up.l.at(-1)![1], up.r[0][1], low.l.at(-1)![1], low.r[0][1]]
    const add = (c: Cell, pts: Pt[]) => { const d = shape(pts); e.pane(d, hue(c.id)); out.push({ id: c.id, d, x: c.x + c.w / 2, y: c.y + c.h / 2, w: c.w, h: c.h, listed }) }
    if (row.length > 1) {
      add(row[0], [...up.l, ...between(stem, ul, ll), ...[...low.l].reverse()])
      add(row[1], [...up.r, ...[...low.r].reverse(), ...between(stem, ur, lr).reverse()])
      e.lead(between(stem, Math.min(ul, ur), Math.max(ll, lr)))
    } else add(row[0], [...up.l, ...up.r, ...[...low.r].reverse(), ...[...low.l].reverse()])
    if (!i) return
    e.lead(up.l); e.lead(up.r); e.joint(...up.l[0], 0.9); e.joint(...up.r.at(-1)!, 0.9)
    if (!split(i)) return
    // A jewel where four panes meet, if the words leave room for it.
    const [kx, ky] = knots[i], near = [...rows[i - 1], ...row].every(({ keep: q }) => Math.hypot(Math.max(q.x - kx, 0, kx - q.x - q.w), Math.max(q.y - ky, 0, ky - q.y - q.h)) > 9.5)
    if (near && pair(i) && pair(i - 1)) e.jewel(kx, ky, 4.4, hue(row[0].id) === 'amber' || hue(row[1].id) === 'amber' ? 'ruby' : 'honey')
    else { e.joint(...up.l.at(-1)!); if (Math.abs(ul - ur) > 2.5) e.joint(...up.r[0]) }
  })
  if (pair(0)) e.joint(knots[0][0], edge[0]); if (pair(last - 1)) e.joint(knots[last][0], edge[last])
}

/** Clear panes set corner to corner, wherever there's nothing to do, and a medallion among them if there's room. */
function spare(e: Easel, u: string, x0: number, y0: number, x1: number, y1: number) {
  const w = x1 - x0, h = y1 - y0, cx = (x0 + x1) / 2, cy = (y0 + y1) / 2, across = Math.max(2, Math.round(w / 34)), dx = w / across, down = Math.max(1, Math.round(h / (dx * 1.45))), dy = h / down, r = chance('quarry'), R = h > 96 && w > 90 ? Math.min(h / 2 - 11, w / 2 - 13, 78) : 0, id = `${u}q`
  let tint = ''
  for (let j = 0; j <= down * 2; j++) for (let i = 0; i <= across; i++) { const o = r(-0.5, 1); if (o > 0) tint += `<path d="${shape(gem(x0 + (i + (j % 2) / 2) * dx, y0 + (j * dy) / 2, dx / 2, dy / 2))}" style="fill:var(--${o > 0.84 ? 'honey' : o > 0.7 ? 'sky' : 'haze'})" fill-opacity="${(o * 0.4).toFixed(2)}"/>` }
  e.pane(shape(rect(x0, y0, w, h)), 'milk'); e.raw(`<clipPath id="${id}"><path d="${shape(rect(x0, y0, w, h))}"/></clipPath><g clip-path="url(#${id})">${tint}</g>`)
  /** The lead of the lozenges stops where the medallion begins. */
  const wire = (a: Pt, b: Pt) => {
    const [vx, vy] = [b[0] - a[0], b[1] - a[1]], [fx, fy] = [a[0] - cx, a[1] - cy], A = vx * vx + vy * vy, B = 2 * (fx * vx + fy * vy), q = B * B - 4 * A * (fx * fx + fy * fy - R * R), at = (t: number): Pt => [a[0] + vx * t, a[1] + vy * t]
    if (!R || q <= 0) return e.lead([a, b], 2.2)
    const s = Math.sqrt(q), t0 = (-B - s) / (2 * A), t1 = (-B + s) / (2 * A)
    if (t0 > 0.02 && t0 < 1) e.lead([a, at(t0)], 2.2); if (t1 > 0 && t1 < 0.98) e.lead([at(t1), b], 2.2); if (t0 >= 1 || t1 <= 0) e.lead([a, b], 2.2)
  }
  for (let i = -down; i < across; i++) { const a = Math.max(0, -i), b = Math.min(down, across - i); if (b > a) wire([x0 + (i + a) * dx, y0 + a * dy], [x0 + (i + b) * dx, y0 + b * dy]) }
  for (let i = 1; i < across + down; i++) { const a = Math.max(0, i - across), b = Math.min(down, i); if (b > a) wire([x0 + (i - a) * dx, y0 + a * dy], [x0 + (i - b) * dx, y0 + b * dy]) }
  if (R) { rose(e, cx, cy, R * 0.36, R, ['cobalt', 'ruby', 'honey']); rose(e, cx, cy, R * 0.14, R * 0.36, ['azure', 'honey', 'emerald'], 6) }
}

/** Petals round an eye, each a lancet with a round head, and slivers of another colour left between them. */
function rose(e: Easel, x: number, y: number, eye: number, R: number, colours: readonly [string, string, string], k = 8) {
  const s = Math.sin(Math.PI / k), head = (R * s) / (1 + s), far = R - head
  e.slip(circle(x, y, R), colours[2])
  for (let i = 0; i < k && R - eye > 8; i++) {
    const a = ((i + 0.5) * Math.PI * 2) / k, foot = eye * Math.sin((Math.PI / k) * 0.86), root = Math.sqrt(eye * eye - foot * foot)
    const petal = [[root, -foot] as Pt, ...Array.from({ length: 13 }, (_, j): Pt => { const t = -Math.PI / 2 + (Math.PI * j) / 12; return [far + Math.cos(t) * head, Math.sin(t) * head * 0.97] }), [root, foot] as Pt].map(([px, py]): Pt => [x + px * Math.cos(a) - py * Math.sin(a), y + px * Math.sin(a) + py * Math.cos(a)])
    e.slip(shape(petal), colours[i % 2]); e.lead(petal, R > 30 ? 2.6 : 1.8, true)
  }
  e.ring(x, y, R, R > 30 ? 3.6 : 2.6); e.ring(x, y, eye, 3)
}

/** The whole window. `u` keeps its pieces apart from those of any other drawing on the page. */
export function glaze(plan: Plan, u: string): Cut {
  const { w, h, head, eye, slim, strips, list } = plan, e = easel(u), o = arch(w, head, head), x0 = RIM, x1 = w - RIM, cx = w / 2, foot = h - RIM, out: Pane[] = []
  const flip = (pts: readonly Pt[]) => pts.map(([x, y]): Pt => [w - x, y]).reverse(), both = (f: (at: (pts: readonly Pt[]) => readonly Pt[]) => void) => { f((p) => p); f(flip) }

  // ---- the stone it's set in: a roll between two hollows, in blocks, on a sill
  const top = o.end(-STONE), many = Math.max(3, Math.round((top * head) / 38)), jamb = h - head, blocks = Math.max(2, Math.round(jamb / 76)), ticks: string[] = []
  both((at) => { for (let i = 1; i < many; i++) ticks.push(line(at([o.at(((i - 0.35) / many) * top, -STONE), o.at(((i - 0.35) / many) * top, -1)]))); for (let i = 0; i < blocks; i++) { const y = head + (jamb * (i + 0.1)) / blocks; ticks.push(line(at([[-STONE, y], [-1, y]]))) } })
  const round = (d: number) => line([[d, h + 1], ...o.whole(d), [w - d, h + 1]]), roll = (c: number, d: number, wide: number) => `<path class="s${c}" d="${round(d)}" stroke-width="${wide}"/>`, sill = (c: number, by: number, y: number, deep: number) => `<path class="f${c}" d="${shape(rect(-STONE - by, y, w + (STONE + by) * 2, deep))}"/>`
  e.raw(`<g fill="none">${roll(0, -STONE / 2, STONE + 2.4)}${roll(1, -STONE / 2, STONE)}${roll(2, -STONE * 0.66, 2.4)}${roll(3, -STONE * 0.3, 1.8)}${roll(2, -STONE + 0.5, 1)}<path class="s4" d="${ticks.join('')}" stroke-width=".9"/></g>${sill(0, 4, h - 1, 11)}${sill(1, 3, h, 9)}${sill(2, 3, h, 2.2)}`)

  // ---- a border of long slips with a small square between each two, the same on both sides
  const A = 3, B = RIM - 3, sq = B - A, slip = (pts: readonly Pt[], c: string) => both((at) => e.slip(shape(at(pts)), c)), tie = (a: Pt, b: Pt) => both((at) => e.lead(at([a, b]), 2.4))
  const run = (long: number, piece: (from: number, to: number) => Pt[], cross: (at: number) => [Pt, Pt], odd = 0) => {
    const k = Math.max(1, Math.round(long / (slim ? 40 : 54))), step = long / k
    for (let i = 0; i < k; i++) { slip(piece(i * step, i * step + sq), 'honey'); slip(piece(i * step + sq, (i + 1) * step), (i + odd) % 2 ? 'cobalt' : 'ruby'); tie(...cross(i * step + sq)); if (i) tie(...cross(i * step)) }
    return k + odd
  }
  const t = (at: number) => (at / o.long) * Math.min(o.end(A), o.end(B)), odd = run(foot - head, (a, b) => rect(A, foot - b, sq, b - a), (at) => [[A, foot - at], [B, foot - at]])
  tie([A, head], [B, head])
  run(o.long, (a, b) => { const up = b > o.long - 1; return [...o.part(t(a), up ? o.end(A) : t(b), A), ...o.part(t(a), up ? o.end(B) : t(b), B).reverse()] }, (at) => [o.at(t(at), A), o.at(t(at), B)], odd)
  run((x1 - x0) / 2, (a, b) => rect(cx - b, h - B, b - a, sq), (at) => [[cx - at, h - B], [cx - at, h - A]], 1)
  slip(rect(A, h - B, sq, sq), 'emerald'); tie([x0, h - B], [x0, h - A]); tie([A, foot], [B, foot])

  // ---- under the arch: the rose, with rays from it out to the lead
  const name = strips[0], under = name.y, l = o.left(under, RIM - 1), over = o.whole(RIM - 1).filter(([, y]) => y < under), R = clamp(eye.r + 4, Math.min(o.fits(eye.y, RIM - 1), under - eye.y), 200)
  const rays = slim ? [0.5, 1.5] : [0.5, 1.22, 1.86], colours = slim ? ['violet', 'emerald', 'cobalt'] : ['violet', 'cobalt', 'teal', 'plum'], ray = (a: number, far: number): Pt => [cx + Math.sin(a) * far, eye.y - Math.cos(a) * far]
  e.raw(`<clipPath id="${u}arch"><path d="${shape([[l, under], ...over, [w - l, under]])}"/></clipPath><g clip-path="url(#${u}arch)">`)
  colours.forEach((c, i) => { const a = i ? rays[i - 1] : 0, b = rays[i] ?? Math.PI, fan = (s: number): Pt[] => [[cx, eye.y], ray(a * s, 400), ray(((a + b) / 2) * s, 500), ray(b * s, 400)]; if (i) both((at) => e.pane(shape(at(fan(1))), c)); else e.pane(shape([[cx, eye.y], ray(-b, 400), ray(0, 500), ray(b, 400)]), c) })
  e.raw('</g>')
  for (const s of strips) { const edge = [...o.whole(RIM - 1).filter(([x, y]) => x < cx && y > s.y + 1 && y < s.y + s.h - 1), [o.left(s.y, RIM - 1), s.y] as Pt]; e.pane(shape(s === name ? [[x0 - 1, s.y + s.h], ...edge, ...flip(edge), [x1 + 1, s.y + s.h]] : rect(x0 - 1, s.y, x1 - x0 + 2, s.h)), 'milk') }
  rose(e, cx, eye.y, eye.r + 2.5, R, ['ruby', 'azure', 'honey'])
  for (const a of rays) { let far = R; for (; far < 400; far++) { const [x, y] = ray(a, far); if (y > under || x > w - o.left(y, RIM - 2)) break } if (far > R + 2) both((at) => { const [p, q] = at([ray(a, R), ray(a, far)]); e.lead([p, q], 3); e.joint(...p, 0.72); e.joint(...q, 0.72) }) }

  // ---- what's fixed, clear panes wherever there's room, and the bars that carry it all
  const bars: number[] = strips.flatMap((s) => [s.y, s.y + s.h])
  cut(e, plan.top, x0, x1, 'top', false, out); cut(e, plan.end, x0, x1, 'end', false, out, 0.45)
  for (const cells of [plan.top, plan.end]) if (cells.length) bars.push(cells[0].y, Math.max(...cells.map((c) => c.y + c.h)))
  if (list) { const from = list.box.y + list.box.h, to = Math.min(foot, ...[...strips, ...plan.end].map((s) => s.y).filter((y) => y > from - 2)); bars.push(list.box.y, from); if (to - from > 14) { bars.push(to); spare(e, u, x0, from, x1, to) } }
  // Two bars that nearly touch are one.
  for (const y of bars.sort((a, b) => a - b).filter((y, i, all) => (!i || y - all[i - 1] > 3) && y < foot - 3)) { const x = o.left(y, RIM - 1); e.lead([[x, y], [w - x, y]]); e.joint(x + 0.5, y, 1.05); e.joint(w - x - 0.5, y, 1.05) }
  const frame = (d: number): Pt[] => [[d, h - d], ...o.whole(d), [w - d, h - d]]
  e.lead(frame(RIM - 1.5), LEAD, true); e.lead(frame(1.2), LEAD + 0.6, true); e.joint(cx, o.tip + 1.4, 1.1); both((at) => e.joint(...at([[x0 - 1, foot + 1]])[0]))

  // ---- what scrolls
  const f = easel(`${u}l`), across = (y: number) => { f.lead([[x0 - 1, y], [x1 + 1, y]]); f.joint(x0, y, 1.05); f.joint(x1, y, 1.05) }
  list?.groups.forEach(({ head: s, cells }, i) => {
    if (s && s.h > 8) {
      // Its name, on a strip between two slips of another colour.
      const c = ['ruby', 'cobalt', 'emerald', 'violet'][i % 4], k = 13, y = s.y + s.h / 2
      f.pane(shape(rect(x0 + k, s.y, x1 - x0 - k * 2, s.h)), 'milk')
      for (const x of [x0, x1 - k]) { f.pane(shape(rect(x - 1, s.y, k + 1, s.h)), c); f.slip(shape(gem(x + k / 2, y, 3.4, 5)), 'honey') }
      for (const x of [x0 + k, x1 - k]) f.lead([[x, s.y], [x, s.y + s.h]], 2.8)
      if (s.y > 1) across(s.y); across(s.y + s.h)
    } else if (i && s && s.h > 2) { f.slip(shape(rect(x0, s.y, x1 - x0, s.h)), 'honey'); across(s.y); across(s.y + s.h) }
    else if (i && cells.length) across(cells[0].y)
    cut(f, cells, x0, x1, `${i}${cells.length}`, true, out)
  })
  return { glass: paints(u) + e.glass(), lead: paints(`${u}x`) + e.lines().replaceAll(`url(#${u}lit)`, `url(#${u}xlit)`), listGlass: paints(`${u}l`) + f.glass(), listLead: f.lines(), panes: out, plan }
}
