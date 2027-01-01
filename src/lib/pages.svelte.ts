// The pages. Only the one Decant opens on is loaded before the window is drawn. The others follow once there's nothing better to do,
// or as soon as the mouse is on their name, so changing tools never waits.
import type { Component } from 'svelte'
import { app } from './app.svelte'
import { settings, type Tool } from './settings.svelte'

export type View = Tool | 'settings'
const FILES: Record<View, () => Promise<{ default: Component }>> = {
  convert: () => import('../pages/Convert.svelte'), download: () => import('../pages/Download.svelte'), compress: () => import('../pages/Compress.svelte'), clean: () => import('../pages/Clean.svelte'),
  video: () => import('../pages/Video.svelte'), sound: () => import('../pages/Sound.svelte'), photo: () => import('../pages/Photo.svelte'), pdf: () => import('../pages/Pdf.svelte'),
  rename: () => import('../pages/Rename.svelte'), history: () => import('../pages/History.svelte'), clips: () => import('../pages/Clips.svelte'), record: () => import('../pages/Record.svelte'), settings: () => import('../pages/Settings.svelte'),
}
let got = $state.raw<Partial<Record<View, Component>>>({})
const coming = new Map<View, Promise<void>>()

/** A page that's here, or nothing while it's on its way. */
export const page = (view: View) => got[view]
/** Resolves once a page can be drawn. */
export function need(view: View): Promise<void> {
  let wait = coming.get(view)
  if (!wait) coming.set(view, wait = FILES[view]().then((m) => { got = { ...got, [view]: m.default } }, (e) => { coming.delete(view); throw e }))
  return wait
}
/** Goes to the tool Decant opens with. */
export function begin() {
  const first = settings.start === 'last' ? settings.last : settings.start
  app.view = settings.hidden.includes(first) ? (settings.order.find((t) => !settings.hidden.includes(t)) ?? 'convert') : first
  return need(app.view)
}
/** Loads the rest one at a time, whenever the app is idle. */
export async function rest() {
  for (const view of [...settings.order.filter((t) => !settings.hidden.includes(t)), 'settings'] as View[]) {
    await new Promise<unknown>((ok) => requestIdleCallback(ok, { timeout: 4000 }))
    await need(view).catch(() => {})
  }
}
