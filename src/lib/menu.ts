/** Moves through a menu with the arrow keys, Home and End, past anything that can't be chosen just now. */
export function arrows(e: KeyboardEvent) {
  const all = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLButtonElement>('button:not(:disabled)')], i = all.indexOf(document.activeElement as HTMLButtonElement)
  const to = { ArrowDown: i + 1, ArrowUp: i < 0 ? -1 : i - 1, Home: 0, End: -1 }[e.key]
  if (to === undefined) return
  e.preventDefault()
  all.at(to % all.length)?.focus()
}
/** Puts the keyboard on the first choice as a menu opens. */
export const ready = (e: ToggleEvent) => { if (e.newState === 'open') (e.currentTarget as HTMLElement).querySelector<HTMLButtonElement>('button:not(:disabled)')?.focus({ preventScroll: true }) }
