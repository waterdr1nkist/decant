// Reads app.css and looks.css the way a browser does, as far as colours go, so that contrast can be promised for what's really written there.
import { readFileSync } from 'node:fs'
import { fromHex, lch, linear, toHex, type Lch, type Rgb } from '../src/look/colour.ts'

type Rule = { on: string; decls: [string, string][]; inner: Rule[] }
/** Splits at a character, but not inside brackets or quotes. */
function split(s: string, at: string): string[] {
  const out = ['']
  let deep = 0, quote = ''
  for (const c of s) {
    if (quote) { if (c === quote) quote = '' } else if (c === '"' || c === "'") quote = c
    else if (c === '(') deep++
    else if (c === ')') deep--
    if (c === at && !deep && !quote) out.push('')
    else out[out.length - 1] += c
  }
  return out.map((x) => x.trim()).filter(Boolean)
}
function parse(css: string): Rule[] {
  let i = 0
  const s = css.replace(/\/\*[^]*?\*\//g, '')
  const block = (on: string): Rule => {
    const r: Rule = { on, decls: [], inner: [] }
    let text = '', quote = ''
    for (; i < s.length; i++) {
      const c = s[i]
      if (quote) { if (c === quote) quote = '' } else if (c === '"' || c === "'") quote = c
      else if (c === '{') { i++; r.inner.push(block(text.trim().replace(/\s+/g, ' '))); text = ''; continue }
      else if (c === ';' || c === '}') {
        const at = text.indexOf(':')
        if (at > 0) r.decls.push([text.slice(0, at).trim(), text.slice(at + 1).replace('!important', '').trim()])
        text = ''
        if (c === '}') return r
        continue
      }
      text += c
    }
    return r
  }
  return block('').inner
}
const read = (f: string) => readFileSync(new URL(`../src/${f}`, import.meta.url), 'utf8')
const SHEETS = [...parse(read('app.css')), ...parse(read('look/looks.css'))]
/** What a page styles for itself, such as the sidebar in App.svelte. */
export const own = (f: string) => parse(/<style>([^]*)<\/style>/.exec(read(f))![1])

/** Whether a selector for the page as a whole, :root[data-mode='dark'] and the like, applies. Its weight, or -1. */
function weigh(on: string, has: Record<string, string>): number {
  let best = -1
  for (const one of split(on, ',')) {
    if (!/^:root(\[[^\]]*\]|:not\(\[[^\]]*\]\))*$/.test(one)) continue
    const parts = [...one.matchAll(/(:not\()?\[data-(\w+)(?:='(\w+)')?\]/g)]
    if (parts.every(([, not, k, v]) => (k in has && (v === undefined || has[k] === v)) !== !!not)) best = Math.max(best, parts.length)
  }
  return best
}
/** The colour a picture of a page has somewhere: part see-through or not. */
type Paint = { c: Lch; a: number }

export class Sheet {
  vars: Record<string, string> = {}
  private rules: { rule: Rule; weight: number }[]
  constructor(has: Record<string, string>, set: Record<string, string>) {
    this.rules = SHEETS.map((rule) => ({ rule, weight: weigh(rule.on, has) })).filter((r) => r.weight >= 0).sort((a, b) => a.weight - b.weight)
    for (const { rule } of this.rules) for (const [k, v] of rule.decls) if (k.startsWith('--')) this.vars[k] = v
    // What applyLook puts on the page itself beats every sheet.
    Object.assign(this.vars, set)
  }
  /** What a look says about one thing inside it, or what the page says if it says nothing. The last one that isn't `inherit` wins. */
  get(on: string, prop: RegExp, page: Rule[] = []): string | undefined {
    let found: string | undefined
    for (const r of [...page, ...SHEETS.filter((r) => !r.on.startsWith(':root') && !r.on.startsWith('@')), ...this.rules.flatMap(({ rule }) => rule.inner)]) {
      if (split(r.on, ',').includes(on)) for (const [k, v] of r.decls) if (prop.test(k)) found = v
    }
    return found
  }
  private number(s: string, from?: Lch): number {
    const js = this.swap(s).replace(/calc/g, '').replace(/\b(max|min)\(/g, 'Math.$1(').replace(/(\d(?:\.\d+)?|\.\d+)%/g, '($1/100)')
      .replace(/\b([lch])\b/g, (_, k) => `(${from ? from['lch'.indexOf(k)] : NaN})`)
    if (!/^[\d\s.+\-*/(),eE]*$/.test(js.replaceAll('Math.max', '').replaceAll('Math.min', ''))) throw new Error(`not a number: ${s} → ${js}`)
    return Number(new Function(`return ${js}`)())
  }
  /** Fills in var(). */
  private swap(s: string): string {
    for (let n = 0; n < 40 && s.includes('var('); n++) s = s.replace(/var\((--[\w-]+)(?:,\s*([^()]*(?:\([^()]*\)[^()]*)*))?\)/, (_, k, other) => this.vars[k] ?? other ?? '')
    if (s.includes('var(')) throw new Error(`goes round in circles: ${s}`)
    return s.trim()
  }
  colour(raw: string): Paint {
    const s = this.swap(raw)
    if (s === 'transparent' || s === 'none') return { c: [0, 0, 0], a: 0 }
    if (s.startsWith('#')) {
      const long = s.length < 6 ? s.slice(1).replace(/./g, '$&$&') : s.slice(1)
      return { c: lch(`#${long.slice(0, 6)}`), a: long.length === 8 ? parseInt(long.slice(6), 16) / 255 : 1 }
    }
    const [, fn, inner] = /^([\w-]+)\(([^]*)\)$/.exec(s) ?? []
    if (fn === 'oklch') {
      const [main, alpha] = split(inner, '/')
      let parts = split(main, ' '), from: Lch | undefined, a = 1
      if (parts[0] === 'from') { const p = this.colour(parts[1]); from = p.c; a = p.a; parts = parts.slice(2) }
      const [l, c, h] = parts.map((p) => this.number(p, from))
      return { c: [Math.min(1, Math.max(0, l)), Math.max(0, c), ((h % 360) + 360) % 360], a: alpha === undefined ? a : this.number(alpha, from) }
    }
    if (fn === 'color-mix') {
      const [space, ...two] = split(inner, ',')
      const [x, y] = two.map((t) => { const p = split(t, ' '), at = p.findIndex((q) => /^[\d.]+%$/.test(q)); return { paint: this.colour(p.filter((_, i) => i !== at).join(' ')), share: at < 0 ? null : parseFloat(p[at]) / 100 } })
      const t = x.share ?? (y.share === null ? 0.5 : 1 - y.share), u = y.share ?? 1 - t
      const a = (x.paint.a * t + y.paint.a * u) / (t + u), p = (x.paint.a * t) / (x.paint.a * t + y.paint.a * u || 1), q = 1 - p
      const [A, B] = [x.paint, y.paint], flat = (k: Paint) => [k.c[1] * Math.cos((k.c[2] * Math.PI) / 180), k.c[1] * Math.sin((k.c[2] * Math.PI) / 180)]
      const faint = (k: Paint) => k.a === 0 || k.c[1] < 0.0005
      const scale = Math.min(1, t + u)
      if (space.includes('oklab')) {
        const [i, j] = [flat(A), flat(B)], [m, n] = [i[0] * p + j[0] * q, i[1] * p + j[1] * q]
        return { c: [A.c[0] * p + B.c[0] * q, Math.hypot(m, n), ((Math.atan2(n, m) * 180) / Math.PI + 360) % 360], a: a * scale }
      }
      const ha = faint(A) ? B.c[2] : A.c[2], hb = faint(B) ? A.c[2] : B.c[2], turn = ((hb - ha + 540) % 360) - 180
      return { c: [A.c[0] * p + B.c[0] * q, A.c[1] * p + B.c[1] * q, (ha + turn * (u / (t + u)) + 360) % 360], a: a * scale }
    }
    throw new Error(`can't read ${s}`)
  }
  /** Every colour a background can come out as on top of these: each layer is either not there or is one of its own stops. */
  over(background: string, under: string[]): string[] {
    let out = under
    for (const layer of split(this.swap(background), ',').reverse()) {
      // Where a stop is, or how large a layer, comes after its colour.
      const stops = (/gradient\(/.test(layer) ? split(layer.slice(layer.indexOf('(') + 1, layer.lastIndexOf(')')), ',').filter((p) => /^(#|oklch|color-mix|transparent)/.test(p)) : [layer]).map((p) => split(p, ' ')[0])
      out = [...new Set(out.flatMap((b) => stops.map((s) => this.on(s, b))))]
    }
    return out
  }
  /** A colour as it's seen on top of another. */
  on(colour: string, under: string): string {
    const { c, a } = this.colour(colour), top = shown(c), low = fromHex(under)
    return toHex(top.map((v, i) => Math.round(v * a + low[i] * (1 - a))) as unknown as Rgb)
  }
}
/** What a screen makes of it: anything too strong is cut off, as browsers do. */
const shown = (c: Lch): Rgb => linear(c).map((v) => { const x = Math.min(1, Math.max(0, v)); return Math.round(255 * (x <= 0.0031308 ? x * 12.92 : 1.055 * x ** (1 / 2.4) - 0.055)) }) as unknown as Rgb
