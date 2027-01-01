// The box that finds everything (Ctrl+K). See Find.svelte.
import { tick } from 'svelte'
import { t } from '../lang/index.svelte'
import { app } from './app.svelte'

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

/** Opens Settings at one of them, by the words beside it. */
export async function go(name: string) {
  app.view = 'settings'
  if (!name) return
  await tick()
  const words = t(name)
  const is = (e: Element) => e.firstChild?.textContent?.trim() === words
  const label = [...document.querySelectorAll('main :is(.line > span:first-child, legend, h2)')].find(is)
  const line = label?.closest<HTMLElement>('.line, fieldset') ?? label?.closest<HTMLElement>('section')
  if (!line) return
  line.scrollIntoView({ block: line.offsetHeight > innerHeight * 0.6 ? 'start' : 'center' })
  line.querySelector<HTMLElement>('input, select, button')?.focus({ preventScroll: true })
  line.classList.add('found')
  setTimeout(() => line.classList.remove('found'), 1600)
}
