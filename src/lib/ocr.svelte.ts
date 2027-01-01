// What reads text in pictures: Windows, or the add-on for when it can't.
import { OCR } from './addon'
import { addons } from './addons.svelte'

/** Downloads it, and says whether it's there now. */
export async function getOcr(): Promise<boolean> {
  if (!addons.known) await addons.refresh()
  const a = addons.of(OCR)
  if (a && !a.installed) await addons.install(a)
  return addons.has(OCR)
}
