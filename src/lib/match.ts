// Finds things by typing part of their name, in any order and without accents.

/** Small letters, no accents, one space between words. */
export const plain = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/[’']/g, '').replace(/[^\p{L}\p{N}.+]+/gu, ' ').trim()

/** Its letters come up in this order, as "ytdl" does in "YouTube downloader". */
function scattered(word: string, text: string) {
  let i = 0
  for (const c of text) if (c === word[i]) i++
  return i === word.length
}
/** How well a name fits what was typed, or null if it doesn't. `also` is other words for the same thing, which count for less. */
export function score(typed: string, name: string, also = ''): number | null {
  const words = plain(typed).split(' ').filter(Boolean), a = plain(name), b = plain(also)
  let all = 0
  for (const w of words) {
    const one = a === w ? 120 : a.startsWith(w) ? 100 : ` ${a}`.includes(` ${w}`) ? 70 : a.includes(w) ? 35 : ` ${b}`.includes(` ${w}`) ? 25 : w.length > 2 && b.includes(w) ? 10 : w.length > 2 && scattered(w, a) ? 4 : null
    if (one === null) return null
    all += one
  }
  // Of two that fit the same, the shorter one is more likely meant.
  return all / Math.max(1, words.length) - Math.min(a.length, 60) * 0.1
}
