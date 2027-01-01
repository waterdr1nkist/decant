// How much room clips may take. Apart from the page so it can be tested.
type File = { path: string; size: number; at: number; /** When Decant made it, from its name. */ taken: string | null; title: string }

/**
 * What has to go so the rest fits: the oldest first. Starred ones stay and aren't counted, and neither is anything Decant didn't make itself:
 * the folder may have other videos in it. `fresh` has just been saved, so it's never the one to go.
 */
export function tooMuch<T extends File>(all: T[], most: number, starred: (f: T) => boolean, fresh: string[] = []): T[] {
  const ours = all.filter((f) => f.taken && f.title && !starred(f)).sort((a, b) => a.at - b.at)
  let total = ours.reduce((n, f) => n + f.size, 0)
  return ours.filter((f) => { if (total <= most || fresh.includes(f.path)) return false; total -= f.size; return true })
}
