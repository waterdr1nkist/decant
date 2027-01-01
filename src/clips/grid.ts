// Which cards are worth having on the page. Nothing here draws, so tests/grid.test.ts can try it.

/** Sizes in pixels. `head` is a heading with the room under it, and `foot` the room after a group. */
export type Sizes = { columns: number; row: number; gap: number; head: number; foot: number }
/** Groups of cards under one another: where each one's first row is, and how tall its rows are together. */
export function place(groups: { count: number; titled: boolean }[], s: Sizes) {
  let top = 0
  return groups.map(({ count, titled }) => {
    const at = top + (titled ? s.head : 0), rows = Math.ceil(count / s.columns), tall = Math.max(0, rows * (s.row + s.gap) - s.gap)
    top = at + tall + s.foot
    return { at, tall, count }
  })
}
/**
 * The cards of each group from `from` to `to` pixels down, as [first, after the last]. There are some more on both sides, so that scrolling has
 * them ready, but never more than `most` unless that many are in sight.
 */
export function inSight(groups: { at: number; count: number }[], s: Sizes, from: number, to: number, spare = 500, most = 80): [number, number][] {
  const pitch = s.row + s.gap
  const cut = (room: number) => groups.map(({ at, count }): [number, number] => {
    const first = Math.max(0, Math.floor((from - room - at + s.gap) / pitch)) * s.columns, last = Math.max(0, Math.ceil((to + room - at) / pitch)) * s.columns
    return first >= count || last <= first ? [0, 0] : [first, Math.min(count, last)]
  })
  for (let room = spare; room > 0; room -= 100) { const all = cut(room); if (all.reduce((n, [a, b]) => n + b - a, 0) <= most) return all }
  return cut(0)
}
/** How many fit beside one another, as CSS works it out for auto-fill. */
export const columns = (wide: number, least: number, gap: number) => Math.max(1, Math.floor((wide + gap) / (Math.min(least, wide) + gap)))
