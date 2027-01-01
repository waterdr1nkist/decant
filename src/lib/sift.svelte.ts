// The Settings page: which tab is open, and what's typed in its search box, which looks in all of them.
import { t } from '../lang/index.svelte'
import { SETTINGS, type Tab } from './also'
import { score } from './match'

export const sift = $state({ tab: 'look' as Tab, typed: '' })
export const TABS: [Tab, string][] = [['look', 'Appearance'], ['tools', 'Tools and shortcuts'], ['files', 'Files and defaults'], ['auto', 'Automation'], ['addons', 'Add-ons'], ['about', 'About']]

/** The other words for each setting, by what it's called on screen. */
const also = $derived(new Map(SETTINGS.map(([name, , words]) => [t(name), `${name} ${words}`])))
/** Whether a setting is among what's being looked for. Everything is, while nothing is typed. */
export function fits(label: string, more = '') {
  if (!sift.typed.trim()) return true
  const s = score(sift.typed, label, `${also.get(label) ?? ''} ${more}`)
  // Less than this is only letters that happen to be there in that order.
  return s !== null && s > 4
}
