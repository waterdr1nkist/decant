/** Which of a menu's choices a key goes to, from the one at `at`, where -1 is none yet. undefined for a key that doesn't move. */
export function move(key: string, at: number, count: number): number | undefined {
  const to = { ArrowDown: at + 1, ArrowUp: at < 0 ? -1 : at - 1, Home: 0, End: -1 }[key]
  return to === undefined || !count ? undefined : (to + count) % count
}
/** Moves through a menu with the arrow keys, Home and End, past anything that can't be chosen just now. */
export function arrows(e: KeyboardEvent) {
  const all = [...(e.currentTarget as HTMLElement).querySelectorAll<HTMLButtonElement>('button:not(:disabled)')]
  const to = move(e.key, all.indexOf(document.activeElement as HTMLButtonElement), all.length)
  if (to === undefined) return
  e.preventDefault()
  all[to].focus()
}
/** Puts the keyboard on the first choice as a menu opens. */
export const ready = (e: ToggleEvent) => { if (e.newState === 'open') (e.currentTarget as HTMLElement).querySelector<HTMLButtonElement>('button:not(:disabled)')?.focus({ preventScroll: true }) }

/** The keys that ask for a context menu: the menu key, and Shift+F10 on keyboards without one. */
export const asks = (e: Pick<KeyboardEvent, 'key' | 'shiftKey' | 'ctrlKey' | 'altKey'>) => e.key === 'ContextMenu' || (e.key === 'F10' && e.shiftKey && !e.ctrlKey && !e.altKey)
/** Where a menu of this size goes so that all of it is in the window. Without room on one side of the pointer it opens on the other. */
export function within(at: { x: number; y: number }, menu: { w: number; h: number }, room: { w: number; h: number }, leftward = false) {
  const EDGE = 6, last = { x: Math.max(EDGE, room.w - menu.w - EDGE), y: Math.max(EDGE, room.h - menu.h - EDGE) }
  const right = at.x, left = at.x - menu.w
  const x = leftward ? (left >= EDGE ? left : right) : right <= last.x ? right : left
  const y = at.y <= last.y ? at.y : at.y - menu.h
  return { x: Math.min(last.x, Math.max(EDGE, x)), y: Math.min(last.y, Math.max(EDGE, y)) }
}
/** Whether the browser's own menu is wanted: for typing, and for copying text that's selected right here. */
export function own(target: Element) {
  if (target.closest('textarea, [contenteditable], input:not([type=checkbox], [type=radio], [type=range], [type=color])')) return true
  const chosen = getSelection()
  return !!chosen && !chosen.isCollapsed && chosen.toString().trim() !== '' && chosen.containsNode(target, true)
}
