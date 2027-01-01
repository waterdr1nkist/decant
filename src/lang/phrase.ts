// Finds the translation of a sentence with gaps in it: "Saving 3 of 20 photos" is "Saving {} of {} photos" with 3 and 20 in the gaps.

/** One sentence, or one for each way the language counts (see Intl.PluralRules). `by` says which gap is the one that's counted, when it isn't the first number. */
export type Said = string | (Partial<Record<Intl.LDMLPluralRule, string>> & { by?: number })
export type Words = Record<string, Said>
type Sentence = { /** What comes before the first gap and after the last, to rule most of them out quickly. */ head: string; tail: string; key: string; is?: RegExp; say: Said }

/** Nothing is prepared until a sentence is asked for, and then only the ones that could be it. */
export function finder(words: Words): (text: string) => { say: Said; parts: string[] } | null {
  let all: Sentence[] | null = null
  return (text) => {
    // The longest first, so a sentence is never taken for a shorter one it happens to contain.
    all ??= Object.keys(words).filter((k) => k.includes('{}')).sort((a, b) => b.length - a.length)
      .map((key) => ({ key, head: key.slice(0, key.indexOf('{}')), tail: key.slice(key.lastIndexOf('{}') + 2), say: words[key] }))
    for (const s of all) {
      if (!text.startsWith(s.head) || !text.endsWith(s.tail)) continue
      s.is ??= new RegExp(`^${s.key.split('{}').map((x) => x.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('([^]*?)')}$`)
      const hit = s.is.exec(text)
      if (hit) return { say: s.say, parts: hit.slice(1) }
    }
    return null
  }
}

/** The form that goes with the number in a sentence. */
export function form(say: Said, parts: string[], count: Pick<Intl.PluralRules, 'select'>): string | undefined {
  if (typeof say === 'string') return say
  const whole = (p: string | undefined) => p !== undefined && /^\d+$/.test(p)
  const chosen = say.by ? parts[say.by - 1] : undefined
  return say[count.select(Number(whole(chosen) ? chosen : (parts.find(whole) ?? 0)))] ?? say.other
}

/** {} takes the gaps in order. {1}, {2} say which, for languages that need them the other way round. */
export function fill(phrase: string, parts: string[], inside: (part: string) => string): string {
  let i = 0
  return phrase.replace(/\{(\d*)\}/g, (_, at) => inside(parts[at ? Number(at) - 1 : i++] ?? ''))
}
