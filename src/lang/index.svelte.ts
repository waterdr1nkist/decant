// Every word Decant shows goes through t(). English comes with the app; the other languages load when they're chosen.
// Adding one: copy a file in this folder, translate it, and add its name to LANGUAGES. `npm test` says what's missing.
import en from './en'
import type { Dictionary, Key, Phrase, Vars } from './types'

/** Each in its own words, so people can find theirs even when the app is in one they can't read. */
export const LANGUAGES = {
  en: 'English',
} as const
export type Language = keyof typeof LANGUAGES

const files = import.meta.glob<{ default: Dictionary }>(['./*.ts', '!./en.ts', '!./types.ts', '!./*.svelte.ts'])

/** The closest language Decant has to a list of the ones someone reads. */
export function nearest(wanted: readonly string[]): Language {
  const have = Object.keys(LANGUAGES) as Language[]
  for (const w of wanted) {
    const [base] = w.toLowerCase().split('-')
    // Traditional Chinese isn't Simplified Chinese with a different code: someone who reads one may struggle with the other.
    const full = have.find((l) => l.toLowerCase() === w.toLowerCase()) ?? have.find((l) => new Intl.Locale(l).maximize().script === new Intl.Locale(w).maximize().script && l.split('-')[0] === base)
    if (full) return full
  }
  return 'en'
}

const RTL = ['ar', 'fa', 'he', 'ur']
let code = $state<Language>('en')
let words = $state.raw<Dictionary>({})
const plural = $derived(new Intl.PluralRules(code))
/** What numbers and dates are written for. An English app on a German PC still writes 1,5 the way that PC does, so this follows the person's own region when the language is theirs. */
const region = $derived(navigator.languages.find((l) => l.split('-')[0] === code.split('-')[0]) ?? code)
const plain = $derived(new Intl.NumberFormat(region, { maximumFractionDigits: 2 }))

export const lang = {
  get code() { return code },
  get region() { return region },
}

let asked = 0
/** null follows Windows. */
export async function speak(choice: Language | null) {
  const to = choice ?? nearest(navigator.languages), mine = ++asked
  const next = to === 'en' ? {} : (await files[`./${to}.ts`]?.())?.default ?? {}
  if (mine !== asked) return // a later choice is already on its way
  words = next
  code = to
  document.documentElement.lang = to
  document.documentElement.dir = RTL.includes(to.split('-')[0]) ? 'rtl' : 'ltr'
}

const show = (v: string | number) => (typeof v === 'number' ? plain.format(v) : v)

/** The words for `key`. A number called `n` also picks the right plural: "1 file", "2 files". */
export function t<K extends Key>(key: K, ...[vars]: Vars<K>): string {
  let phrase: Phrase = (words[key] as Phrase | undefined) ?? en[key]
  if (typeof phrase !== 'string') phrase = phrase[plural.select(Number((vars as { n?: number } | undefined)?.n ?? 0))] ?? phrase.other
  return vars ? phrase.replace(/\{(\w+)\}/g, (whole, name) => { const v = (vars as Record<string, string | number>)[name]; return v === undefined ? whole : show(v) }) : phrase
}

// ---- what the engine says
//
// The engine writes in English, so its log and its tests stay readable. Each sentence it can show is a key in `engine`,
// with {} where something is filled in. That sentence is found again here, and said in the right language.

let matchers: [RegExp, string][] | null = null
let from: Dictionary | null = null
export function told(text: string): string {
  const book = words['engine' as Key] as unknown as Record<string, string> | undefined
  if (!book || !text) return text
  if (book[text]) return book[text]
  if (from !== words) {
    from = words
    matchers = Object.entries(book).filter(([k]) => k.includes('{}'))
      .sort(([a], [b]) => b.length - a.length)
      .map(([k, v]) => [new RegExp(`^${k.split('{}').map((s) => s.replace(/[.*+?^$()|[\]\\]/g, '\\$&')).join('([^]*?)')}$`), v])
  }
  for (const [is, say] of matchers!) {
    const hit = is.exec(text)
    if (hit) { let i = 1; return say.replace(/\{\}/g, () => told(hit[i++] ?? '')) }
  }
  return text
}
