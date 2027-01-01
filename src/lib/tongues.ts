// Files that come out in another language. Which language is part of what a file becomes, as in "srt:es". Apart from the page so it can be tested.
import type { Kind } from './api'

/** The languages there are, as short codes. English only comes from speech: everything else is translated from it. */
export const INTO = ['es', 'fr', 'de'] as const
/** What one file can become in another language. Text stays the kind of file it is, and speech becomes subtitles. */
export function spoken(name: string, kind: Kind | null): string[] {
  const own = name.split('.').pop()!.toLowerCase()
  if (kind === 'audio' || kind === 'video') return ['en', ...INTO].map((to) => `srt:${to}`)
  return ['srt', 'vtt', 'txt'].includes(own) ? INTO.map((to) => `${own}:${to}`) : []
}
/** The kind of file and the language, apart. */
export function apart(target: string): { target: string; to?: string } { const [kind, to] = target.split(':'); return to ? { target: kind, to } : { target } }
