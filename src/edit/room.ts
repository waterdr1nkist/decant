// Settings, history and saved edits share about five million characters. Transcripts are the only long part of an edit, and can be made again.
/** Drops transcripts until the list fits, from the oldest edit first. The newest edit comes first in the list. */
export function squeeze<T extends { words: Record<string, unknown> }>(list: T[], most = 2_000_000): T[] {
  const all = [...list], long = all.map((d) => JSON.stringify(d).length)
  let total = long.reduce((a, b) => a + b, 0)
  for (let i = all.length - 1; i >= 0 && total > most; i--) {
    if (!Object.keys(all[i].words).length) continue
    all[i] = { ...all[i], words: {} }
    total += JSON.stringify(all[i]).length - long[i]
  }
  return all
}
