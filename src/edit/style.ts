// What captions look like, where they are and how large. src-tauri/src/edit.rs draws them into the video (see script()), and the editor shows the same
// with the numbers below. Apart from the page so it can be tested.

export type Look = 'plain' | 'minimal' | 'pop' | 'cinema' | 'box'
export type Place = 'bottom' | 'middle' | 'top'
/** An empty colour is the look's own. `size` is how many times the usual size. */
export type Style = { look: Look; place: Place; size: number; colour: string }
export const PLAIN: Style = { look: 'plain', place: 'bottom', size: 1, colour: '' }

export const LOOKS: Record<Look, { name: string; about: string; /** Times the usual size. */ times: number; /** What the word that's said turns into, if nobody picks a colour. */ colour: string }> = {
  plain: { name: 'Classic', about: 'Each word lights up as it’s spoken.', times: 1, colour: '#ffffff' },
  minimal: { name: 'Minimalist', about: 'Small and quiet. Each word appears as it’s spoken.', times: 0.82, colour: '#ffffff' },
  pop: { name: 'Karaoke Pop', about: 'Big letters. The word that’s spoken grows and changes colour.', times: 1.12, colour: '#ffe14d' },
  cinema: { name: 'Cinema Outline', about: 'White letters with a black edge that drift apart slowly.', times: 0.95, colour: '#ffffff' },
  box: { name: 'Bold Box', about: 'Bold letters on a dark box. The word that’s spoken changes colour.', times: 0.92, colour: '#ffe14d' },
}
export const PLACES: Record<Place, string> = { bottom: 'Bottom', middle: 'Centre', top: 'Top' }
/** How far down the picture they are, in percent. */
export const high = (place: Place, upright: boolean) => ({ bottom: upright ? 78 : 90, middle: 50, top: upright ? 14 : 8 })[place]
export const SMALLEST = 0.5, LARGEST = 2

/** One from a file, if that's what it is. Nothing otherwise. */
export function styleOf(v: unknown): Style | null {
  if (!v || typeof v !== 'object') return null
  const s = v as Record<string, unknown>
  if (!Object.hasOwn(LOOKS, String(s.look)) || !Object.hasOwn(PLACES, String(s.place)) || typeof s.size !== 'number' || !(s.size >= SMALLEST && s.size <= LARGEST)) return null
  if (s.colour !== '' && !/^#[\da-f]{6}$/i.test(String(s.colour))) return null
  return { look: s.look as Look, place: s.place as Place, size: s.size, colour: s.colour as string }
}

// ---- looks for the colours

/** Decant's own, by the names the engine has for them (src-tauri/src/grade.rs). */
export const FILMS: Record<string, string> = { warm: 'Warm Film', cool: 'Cool Cinema', crisp: 'Crisp Contrast', fade: 'Fade Matte' }
/** One of those, or a .cube file on this PC. */
export const isLut = (v: unknown): v is string => typeof v === 'string' && v.length < 1000 && (Object.hasOwn(FILMS, v) || /^([a-z]:\\|\\\\).+\.cube$/i.test(v))
