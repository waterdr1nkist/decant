// The box that finds everything (Ctrl+K). See Find.svelte.
import { tick } from 'svelte'
import { t } from '../lang/index.svelte'
import { addons } from './addons.svelte'
import { SETTINGS, type Tab } from './also'
import { app } from './app.svelte'
import { need } from './pages.svelte'
import { sift } from './sift.svelte'

export const find = $state({
  open: false,
  /** Files that were dropped or opened without saying what for. The box then shows what can be done with them. */
  files: [] as string[],
})
export function search(files: string[] = []) {
  // Files opened together arrive one by one.
  find.files = files.length && find.open ? [...find.files, ...files] : files
  find.open = true
}

/** Opens Settings at one of them, by the words beside it: its tab first, then the setting itself, lit up and with the keyboard on it. Add-ons say which tab they're on. */
export async function go(name: string, on?: Tab) {
  const [, tab = on, , near] = SETTINGS.find(([n]) => n === name) ?? []
  app.view = 'settings'
  if (!name) return
  sift.typed = ''
  if (tab) sift.tab = tab
  // It may not be among the ones shown there now.
  if (tab === 'addons') addons.filter = 'all'
  await need('settings')
  await tick()
  const at = (n: string) => document.querySelector<HTMLElement>(`main [data-find="${CSS.escape(t(n))}"]`)
  const line = at(name) ?? (near ? at(near) : null)
  if (!line) return
  line.scrollIntoView({ block: line.offsetHeight > innerHeight * 0.6 ? 'start' : 'center' })
  line.querySelector<HTMLElement>('input, select, button')?.focus({ preventScroll: true })
  line.classList.add('found')
  setTimeout(() => line.classList.remove('found'), 1600)
}
