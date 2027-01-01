// Cutting by what's said, and writing it down. Apart from the page so it can be tested.
import type { Word } from '../lib/api'

/** A stretch of the edit, in seconds. */
export type Range = [from: number, to: number]
/** What's left of a piece has to be at least this long. */
export const SHORT = 0.05

/** How fast clips can go by. */
export const SPEEDS = [0.25, 0.5, 1, 2] as const
type Span = { start: number; end: number; speed?: number }
export const pace = (c: { start: number; speed?: number }) => c.speed ?? 1
/** How long it's on for. Its start and end are times in the file, so a slow one takes longer than what's between them. */
export const span = (c: Span) => (c.end - c.start) / pace(c)

/** In order, and as one where they touch. */
export function merge(ranges: Range[]): Range[] {
  const out: Range[] = []
  for (const [a, b] of [...ranges].filter(([a, b]) => b > a).sort((x, y) => x[0] - y[0])) {
    const last = out.at(-1)
    if (last && a <= last[1]) last[1] = Math.max(last[1], b); else out.push([a, b])
  }
  return out
}

/** Takes stretches out of clips that play back to back. The first part left of each keeps its number, and the others get a `fresh` one. */
export function slice<T extends { id: number; start: number; end: number; speed?: number }>(clips: T[], gone: Range[], fresh: () => number): T[] {
  const cuts = merge(gone)
  let at = 0
  return clips.flatMap((c) => {
    const from = at, to = (at += span(c)), k = pace(c), out: T[] = []
    let start = from
    const keep = (a: number, b: number) => { if (b - a > SHORT) out.push({ ...c, id: out.length ? fresh() : c.id, start: c.start + (a - from) * k, end: c.start + (b - from) * k }) }
    const here = cuts.filter(([a, b]) => a < to && b > from)
    if (!here.length) return [c]
    for (const [a, b] of here) { keep(start, Math.max(start, a)); start = Math.min(to, b) }
    keep(start, to)
    return out
  })
}

/** A little quiet stays around every word, or the cut would be heard. */
const BREATH = 0.2
/**
 * The quiet between words that lasts longer than `longer`. Only where a file runs on: what's between two clips may be music, or the view.
 * One that was only split still runs on.
 */
export function pauses(clips: { start: number; end: number; speed?: number; words: Word[] | null | undefined }[], longer = 1.2): Range[] {
  const out: Range[] = []
  let at = 0
  const runs = clips.reduce<typeof clips>((all, c) => {
    const last = all.at(-1)
    if (last && c.words && last.words === c.words && pace(last) === pace(c) && Math.abs(last.end - c.start) < 1e-3) all[all.length - 1] = { ...last, end: c.end }; else all.push(c)
    return all
  }, [])
  for (const c of runs) {
    const k = pace(c), said = (c.words ?? []).filter((w) => { const mid = (w.from + w.to) / 2; return mid >= c.start && mid < c.end }).sort((a, b) => a.from - b.from)
    let end = said[0]?.to ?? 0
    for (const w of said.slice(1)) {
      if ((w.from - end) / k > longer + 1e-6) out.push([at + (end - c.start) / k + BREATH, at + (w.from - c.start) / k - BREATH])
      end = Math.max(end, w.to)
    }
    at += span(c)
  }
  return out
}

const stamp = (t: number) => {
  const ms = Math.round(Math.max(0, t) * 1000), two = (n: number) => String(Math.floor(n)).padStart(2, '0')
  return `${two(ms / 3_600_000)}:${two((ms / 60_000) % 60)}:${two((ms / 1000) % 60)},${String(ms % 1000).padStart(3, '0')}`
}
/** Lines as an .srt file, the way every player reads it. A line never runs into the next one. */
export function srt(lines: { from: number; to: number; text: string }[]): string {
  return lines.filter((l) => l.text.trim()).map((l, i, all) => `${i + 1}\r\n${stamp(l.from)} --> ${stamp(Math.max(l.from + 0.05, Math.min(l.to, all[i + 1]?.from ?? Infinity)))}\r\n${l.text.trim().replace(/\s*\n\s*/g, ' ')}\r\n\r\n`).join('')
}

/** A sentence is over, or somebody has stopped for breath. */
export const stops = (last: Word, next: Pick<Word, 'from'>) => next.from - last.to > 0.6 || /[.!?…。！？]$/.test(last.text)
/** Words as the sentences they make, each with its time. */
export function sentences(words: readonly Word[]): { start: number; end: number; text: string }[] {
  const out: Word[][] = []
  for (const w of words) { const last = out.at(-1); if (last && !stops(last.at(-1)!, w)) last.push(w); else out.push([w]) }
  return out.map((l) => ({ start: l[0].from, end: l.at(-1)!.to, text: l.map((w) => w.text).join(' ') }))
}
/** A text as words that share a stretch of time by how long they are. */
export function spread(text: string, from: number, to: number): Word[] {
  const all = text.trim().split(/\s+/).filter(Boolean), sum = all.reduce((a, w) => a + w.length + 1, 0)
  let at = from
  return all.map((w) => { const a = at; at += ((to - from) * (w.length + 1)) / sum; return { from: a, to: at, text: w } })
}
