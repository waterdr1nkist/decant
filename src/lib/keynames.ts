// What a shortcut is called: what's printed on its keys, in the usual short forms, joined by "+". The engine reads the same names.
const NAMED: Record<string, string> = {
  Insert: 'Ins', Delete: 'Del', Home: 'Home', End: 'End', PageUp: 'PgUp', PageDown: 'PgDn', Pause: 'Pause', ScrollLock: 'ScrLk',
  Space: 'Space', Enter: 'Enter', Backspace: 'Backspace', ArrowUp: 'Up', ArrowDown: 'Down', ArrowLeft: 'Left', ArrowRight: 'Right',
  NumpadAdd: 'Num Plus', NumpadSubtract: 'Num -', NumpadMultiply: 'Num *', NumpadDivide: 'Num /', NumpadDecimal: 'Num .',
}
/** The keys around the letters, as a US keyboard has them. Used when the real layout can't be read. */
const US: Record<string, string> = {
  Backquote: '`', Minus: '-', Equal: '=', BracketLeft: '[', BracketRight: ']', Backslash: '\\', IntlBackslash: '\\', Semicolon: ';', Quote: "'", Comma: ',', Period: '.', Slash: '/',
}
export type Press = Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey'>
export type Layout = Pick<Map<string, string>, 'get'>

let layout: Layout | undefined
/** Reads what this keyboard's keys say. German, French and Russian ones have other characters in the same places. */
export async function readLayout() {
  try { layout = await (navigator as unknown as { keyboard?: { getLayoutMap(): Promise<Layout> } }).keyboard?.getLayoutMap() } catch { /* the US names do */ }
}

/** The name of the key itself, or '' for one that can't be part of a shortcut. */
function keyOf({ code }: Press, map?: Layout): string {
  if (/^F\d+$/.test(code)) return code
  if (/^Digit\d$/.test(code)) return code.slice(-1)
  if (/^Numpad\d$/.test(code)) return `Num ${code.slice(-1)}`
  if (NAMED[code]) return NAMED[code]
  const says = map?.get(code) ?? US[code] ?? ''
  if (/^[a-z]$/i.test(says)) return says.toUpperCase()
  // Windows knows the letter keys by their Latin letter, whatever alphabet they type.
  if (/^Key[A-Z]$/.test(code) && (!says || /\p{L}/u.test(says))) return code.slice(-1)
  // The extra key on European keyboards repeats its neighbour under a US layout, and then the two can't be told apart.
  if (code === 'IntlBackslash' && says === (map?.get('Backslash') ?? US.Backslash)) return ''
  return says === '+' ? 'Plus' : [...says].length === 1 ? says : ''
}
const held = (e: Press) => [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift'].filter(Boolean)

/** The whole shortcut, such as "Ctrl+F10" or "`". */
export const nameOf = (e: Press, map = layout) => [...held(e), keyOf(e, map) || '?'].join('+')

/** The letter that's printed on a key, for Ctrl+S and the like. It's the same with Caps Lock on, and on a keyboard that types another alphabet. */
export const letter = (e: Pick<KeyboardEvent, 'key' | 'code'>) =>
  /^[a-z]$/i.test(e.key) ? e.key.toLowerCase() : /^Key[A-Z]$/.test(e.code) && /^\p{L}$/u.test(e.key) ? e.code.slice(-1).toLowerCase() : e.key

/** What to make of the keys being held: a finished shortcut, or a hint about what's missing. */
export function choose(e: Press, map = layout): { keys: string } | { hint: string } {
  if (['Control', 'Alt', 'AltGraph', 'Shift', 'Meta'].includes(e.key)) return { hint: held(e).map((h) => `${h}+`).join('') }
  const key = keyOf(e, map)
  if (!key || e.metaKey || (key === 'Pause' && e.ctrlKey)) return { hint: 'Choose a different key' }
  // These are pressed all the time, so they need company.
  if (/^([A-Z\d]|Space|Enter|Backspace|Up|Down|Left|Right)$/.test(key) && !e.ctrlKey && !e.altKey) return { hint: 'Add Ctrl or Alt' }
  return { keys: nameOf(e, map) }
}

/** A key with only a small mark on it, which needs drawing larger to be seen. */
export const sign = (key: string) => /^[^\p{L}\d]$/u.test(key)

/** Whether it's a key that does something in other apps too. Decant listens alongside then, so the key keeps working there. */
export const shared = (keys: string) => /(^|\+)Num /.test(keys) || !/^(Ctrl|Alt)\+/.test(keys) && !/^(Shift\+)?(F\d+|Pause|ScrLk)$/.test(keys)
