type Page = { key: number; id?: number }

let next = 1
/** Gives each page a number it keeps for as long as the PDF is open. Its key is replaced whenever the page changes, so that can't say which page it still is. */
export function named<T extends Page>(was: readonly Page[], now: T[]): (T & { id: number })[] {
  const ids = new Map(was.map((p) => [p.key, p.id])), stays = new Set(now.map((p) => p.key))
  return now.map((p, i) => {
    // Same place, and the one that was there is gone: it's that page, changed.
    const before = was.length === now.length && was[i] && !stays.has(was[i].key) ? was[i].id : undefined
    return { ...p, id: ids.get(p.key) ?? before ?? next++ }
  })
}

/** The pages in "1-3, 8", counted from 0. Null if that isn't a list of pages this PDF has. */
export function pagesIn(text: string, count: number): number[] | null {
  const all = new Set<number>()
  for (const part of text.replace(/\s*[-–—]\s*/g, '-').split(/[,;，、\s]+/).filter(Boolean)) {
    const m = part.match(/^(\d+)(?:-(\d*))?$/)
    if (!m) return null
    const from = Number(m[1]), to = m[2] === undefined ? from : m[2] ? Number(m[2]) : count
    if (from < 1 || to < from || to > count) return null
    for (let n = from; n <= to; n++) all.add(n - 1)
  }
  return all.size ? [...all] : null
}

/** How much larger something gets when one of its corners is dragged, going by both directions at once. `size` is what it was, and `by` how far the corner moved outwards. */
export function grown(size: [number, number], by: [number, number]) {
  const [w, h] = size
  return Math.min(50, Math.max(0.05, 1 + (by[0] * w + by[1] * h) / (w * w + h * h || 1)))
}
