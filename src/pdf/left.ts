// The page each PDF was left on, for the last few dozen. Kept on this PC, and only while history is on.
const KEY = 'decant.pages', MOST = 60
const read = (): [string, number][] => { try { const a = JSON.parse(localStorage.getItem(KEY) ?? '[]'); return Array.isArray(a) ? a : [] } catch { return [] } }
export function leftAt(path: string, page?: number): number {
  const all = read(), was = all.find(([p]) => p === path)?.[1] ?? 0
  if (page === undefined || page === was) return was
  const rest = all.filter(([p]) => p !== path)
  try { localStorage.setItem(KEY, JSON.stringify((page ? [[path, page], ...rest] : rest).slice(0, MOST))) } catch { /* full */ }
  return page
}
