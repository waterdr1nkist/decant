/** Names that are too long for their place get smaller letters instead of losing their end, though never tiny ones. `alike` is for names side by side: they all shrink as much as the longest needs. */
export function fit(place: Element, which: string, alike = false) {
  const shrink = () => {
    const names = [...place.querySelectorAll<HTMLElement>(which)]
    for (const e of names) e.style.fontSize = ''
    let much = names.map((e) => (e.scrollWidth > e.clientWidth ? Math.max(0.62, (e.clientWidth - 0.5) / e.scrollWidth) : 1))
    if (alike) much = much.map(() => Math.min(...much))
    const now = names.map((e, i) => (much[i] < 1 ? parseFloat(getComputedStyle(e).fontSize) : 0))
    names.forEach((e, i) => { if (now[i]) e.style.fontSize = `${(now[i] * much[i]).toFixed(2)}px` })
  }
  const room = new ResizeObserver(shrink)
  for (const e of new Set([place, ...[...place.querySelectorAll(which)].map((e) => e.parentElement!)])) room.observe(e)
  return () => {
    room.disconnect()
    for (const e of place.querySelectorAll<HTMLElement>(which)) e.style.fontSize = ''
  }
}
