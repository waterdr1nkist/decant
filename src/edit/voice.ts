// Where somebody speaks, and what's between. Apart from the page so it can be tested.
import { pace, span, type Range } from './cuts.ts'

/** A stretch somebody speaks in, in seconds into the file. */
export type Span = { from: number; to: number }

/** A little quiet stays around what's said, or the cut would be heard. */
const BREATH = 0.2
/**
 * Everything longer than `longer` in which nobody speaks, in the time of the edit: before, between and after. A stretch of a file in which nobody
 * speaks at all stays as it is, because it's there for something else, and so does one that wasn't listened to. A file that was only split runs on.
 */
export function deadAir(clips: { start: number; end: number; speed?: number; speech: readonly Span[] | null | undefined }[], longer = 0.8): Range[] {
  const out: Range[] = []
  let at = 0
  const runs = clips.reduce<typeof clips>((all, c) => {
    const last = all.at(-1)
    if (last && c.speech && last.speech === c.speech && pace(last) === pace(c) && Math.abs(last.end - c.start) < 1e-3) all[all.length - 1] = { ...last, end: c.end }; else all.push(c)
    return all
  }, [])
  for (const c of runs) {
    const k = pace(c), said = (c.speech ?? []).filter((s) => s.to > c.start && s.from < c.end).sort((a, b) => a.from - b.from)
    // `from` and `to` are where the quiet begins and ends. Nobody breathes in before the clip starts, or after it's over.
    const gap = (from: number, to: number, first: boolean, last: boolean) => { if ((to - from) / k > longer + 1e-6) out.push([at + (from - c.start) / k + (first ? 0 : BREATH), at + (to - c.start) / k - (last ? 0 : BREATH)]) }
    let end = c.start
    said.forEach((s, i) => { gap(end, s.from, !i, false); end = Math.max(end, s.to) })
    if (said.length) gap(end, c.end, false, true)
    at += span(c)
  }
  return out
}

/** How a voice is cleaned, and how much: "ai 70". */
export const CLEAN = /^(ai|basic) (\d{1,3})$/
export type Clean = { how: 'ai' | 'basic'; strength: number }
export function cleanOf(v: string | undefined): Clean | null { const m = v && CLEAN.exec(v); return m ? { how: m[1] as Clean['how'], strength: Math.min(100, +m[2]) } : null }
/** What a track is known by once it's clean. */
export const cleaned = (keep: string, clean: string | undefined) => (clean ? `${keep} clean ${clean}` : keep)
/** The closest there is to what was asked for, out of what has been made. A new clip on a clean track is heard as it came until it's been cleaned too. */
export function best(made: Record<string, string>, track: number, keep: string, clean: string | undefined): string {
  return [cleaned(keep, clean), keep].find((k) => `${track} ${k}` in made) ?? 'all'
}

/** The add-on's voices, as narrate.rs has them, and what people call them. They all read English. */
export const NARRATORS: Record<'American' | 'British', [id: string, name: string][]> = {
  American: [['af_heart', 'Heart'], ['af_bella', 'Bella'], ['af_nicole', 'Nicole'], ['am_michael', 'Michael'], ['am_fenrir', 'Fenrir'], ['am_puck', 'Puck']],
  British: [['bf_emma', 'Emma'], ['bm_george', 'George'], ['bm_fable', 'Fable']],
}
/** Whether that's one of them. Every other voice belongs to Windows. */
export const learnt = (voice: string) => Object.values(NARRATORS).flat().some(([id]) => id === voice)
/** The voice somebody used last, as long as it's still there. */
export const voiceOr = (voice: string, own: readonly { id: string }[]) => (learnt(voice) || own.some((v) => v.id === voice) ? voice : 'af_heart')
