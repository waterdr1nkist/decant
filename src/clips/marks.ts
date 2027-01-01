// The moments somebody marked in a clip. Nothing here draws, so tests/marks.test.ts can try it.
export type Mark = { at: number; auto?: boolean }

/** The next one after a moment, and from the last one back to the first. One that's only just passed isn't next. */
export function next<M extends Mark>(marks: readonly M[], now: number): M | undefined { return marks.find((m) => m.at > now + 0.05) ?? marks[0] }
/** The one that's closest to a moment. */
export function nearest<M extends Mark>(marks: readonly M[], now: number): M | undefined { return marks.reduce<M | undefined>((a, b) => (a && Math.abs(a.at - now) <= Math.abs(b.at - now) ? a : b), undefined) }
/** The part a slow-motion highlight shows: what was trimmed to, or three seconds on both sides of a moment. Nothing if it's too long to be one. */
export const HIGHLIGHT = 30
export function highlight(trimmed: [number, number] | null, at: number, long: number): [number, number] | null {
  const [from, to] = trimmed ?? [Math.max(0, at - 3), Math.min(long, at + 3)]
  return to - from > HIGHLIGHT || to - from < 0.1 ? null : [from, to]
}
/** Ten seconds each way, as far as there is anything. */
export const around = (at: number, from: number, to: number, by = 10): [number, number] => [Math.max(from, at - by), Math.min(to, at + by)]

/** Where the marks of each clip are in an edit. Those in parts that were cut off aren't anywhere. */
export function placed<M extends Mark>(clips: readonly { id: number; path: string; start: number; end: number; speed?: number }[], starts: readonly number[], marks: (path: string) => readonly M[]) {
  return clips.flatMap((c, i) => marks(c.path).filter((m) => m.at >= c.start && m.at <= c.end).map((m) => ({ at: starts[i] + (m.at - c.start) / (c.speed ?? 1), auto: m.auto, clip: c.id, inFile: m.at })))
}
