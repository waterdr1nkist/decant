// The language Decant is in. English is written in the pages themselves and needs no file. Each other language is one file here,
// from the English to what's shown instead: see docs/TRANSLATING.md.
import { invoke } from '@tauri-apps/api/core'

/** Each in its own words, so people can find theirs even when the app is in one they can't read. */
export const LANGUAGES = {
  'en-GB': 'English (UK)', 'en-US': 'English (US)', de: 'Deutsch', es: 'Español', fr: 'Français', it: 'Italiano', pl: 'Polski', 'pt-BR': 'Português (Brasil)',
  tr: 'Türkçe', ru: 'Русский', uk: 'Українська', ja: '日本語', ko: '한국어', 'zh-CN': '简体中文', 'zh-TW': '繁體中文',
} as const
export type Language = keyof typeof LANGUAGES
/** What's shown instead: one sentence, or one for each way the language counts (see Intl.PluralRules). */
type Words = Record<string, string | Partial<Record<Intl.LDMLPluralRule, string>>>

const files = import.meta.glob<Words>('./*.json', { import: 'default' })

/** The closest language Decant has to the ones somebody reads, best first. */
export function nearest(wanted: readonly string[]): Language {
  const have = Object.keys(LANGUAGES) as Language[]
  for (const w of wanted) {
    const exact = have.find((l) => l.toLowerCase() === w.toLowerCase())
    if (exact) return exact
    const { language, script } = new Intl.Locale(w).maximize()
    // Someone who reads one kind of Chinese may struggle with the other, so the script has to match too.
    const near = have.find((l) => { const m = new Intl.Locale(l).maximize(); return m.language === language && m.script === script })
    if (near) return near
  }
  return 'en-GB'
}

let code = $state<Language>('en-GB')
let words = $state.raw<Words | null>(null)
let sentences: { is: RegExp; say: Words[string] }[] = []
const known = new Map<string, string>()

/** Numbers are written the way Windows is set up, when that's for the same language. */
const region = $derived(navigator.languages.find((l) => l.split('-')[0] === code.split('-')[0]) ?? code)
const point = $derived(new Intl.NumberFormat(region).format(1.5)[1])
const count = $derived(new Intl.PluralRules(code))
export const lang = { get code() { return code }, get region() { return region }, get point() { return point } }

let asked = 0
/** null follows Windows. */
export async function speak(choice: Language | null) {
  const to = choice && choice in LANGUAGES ? choice : nearest(navigator.languages), mine = ++asked
  const next = (await files[`./${to}.json`]?.()) ?? null
  if (mine !== asked) return // a later choice is already on its way
  known.clear()
  // The longest first, so a sentence is never taken for a shorter one it happens to contain.
  sentences = Object.entries(next ?? {}).filter(([k]) => k.includes('{}')).sort(([a], [b]) => b.length - a.length)
    .map(([k, say]) => ({ is: new RegExp(`^${k.split('{}').map((s) => s.replace(/[.*+?^$()|[\]\\]/g, '\\$&')).join('([^]*?)')}$`), say }))
  code = to
  words = next
  document.documentElement.lang = to
  // For the parts of Decant that Windows shows: the menu by the clock, notifications and the right-click menu. Plurals are only used on pages.
  const plain = Object.fromEntries(Object.entries(next ?? {}).filter(([, w]) => typeof w === 'string'))
  invoke('speak', { code: to, words: plain }).catch(() => {})
}

/** 1.5 as 1,5 where that's how it's written. */
export const local = (n: string) => (point === '.' ? n : n.replace('.', point))

/** What to show for something in English, whether it's from a page or the engine. Anything without a translation stays as it is. */
export function t(text: string): string
export function t(text: string | null | undefined): string | undefined
export function t(text: string | null | undefined): string | undefined {
  if (!words || !text) return text ?? undefined
  const key = text.replaceAll('’', "'").replace(/\s+/g, ' ')
  const exact = words[key]
  if (typeof exact === 'string') return exact
  const before = known.get(key)
  if (before !== undefined) return before
  let out = text
  for (const { is, say } of sentences) {
    const hit = is.exec(key)
    if (!hit) continue
    const parts = hit.slice(1)
    const n = parts.find((p) => /^\d+$/.test(p))
    const phrase = typeof say === 'string' ? say : (say[count.select(Number(n ?? 0))] ?? say.other ?? text)
    let i = 0
    // {} takes them in order. {1}, {2} say which, for languages that need them the other way round.
    out = phrase.replace(/\{(\d*)\}/g, (_, at) => inside(parts[at ? Number(at) - 1 : i++] ?? ''))
    break
  }
  if (known.size > 500) known.clear() // progress makes a new sentence every moment
  known.set(key, out)
  return out
}
/** What fills a gap can be words too: a list of them, or a whole sentence from the engine. */
function inside(part: string): string {
  if (/^\d+\.\d+$/.test(part)) return local(part)
  return /^[^.]+, /.test(part) ? part.split(', ').map((p) => t(p)).join(', ') : t(part)
}
