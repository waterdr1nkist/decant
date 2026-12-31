import type en from './en'

/** One sentence, or one for each way its language counts. See Intl.PluralRules for which it needs. */
export type Phrase = string | ({ other: string } & Partial<Record<Intl.LDMLPluralRule, string>>)
export type English = typeof en
export type Key = keyof English
/** Whatever isn't translated is shown in English. */
export type Dictionary = Partial<Record<Key, Phrase>> & { engine?: Record<string, string> }

type Gaps<S> = S extends `${string}{${infer Name}}${infer Rest}` ? Name | Gaps<Rest> : never
type GapsOf<P> = P extends string ? Gaps<P> : P extends { other: infer O } ? 'n' | Gaps<O> : never
/** What has to be passed to t() for this key: nothing, or a value for each {gap} in the English. */
export type Vars<K extends Key> = [GapsOf<English[K]>] extends [never] ? [] : [Record<GapsOf<English[K]>, string | number>]
