import { listen } from '@tauri-apps/api/event'
import { api, type JobUpdate } from './api'
import { app, queue, say } from './app.svelte'

/** A newer Decant: found, then fetched when asked, then installed by restarting. */
export const update = $state({ version: null as string | null, state: 'found' as 'found' | 'getting' | 'ready', progress: 0 })

export async function check() {
  const found = await api.checkUpdate()
  if (update.state === 'found') update.version = found?.version ?? null
  return found
}
export function next() {
  if (update.state === 'found') {
    Object.assign(update, { state: 'getting', progress: 0 })
    api.startJob('update', { kind: 'update' }, null).catch(failed)
  } else if (update.state === 'ready') {
    if (queue.jobs.some((j) => j.busy)) return say('Let the current files finish or cancel them, then update.', true)
    if (app.taping) return say('Stop the recording, then update.', true)
    if (app.unsaved) return say('Save your open PDF, then update.', true)
    api.installUpdate().catch(failed)
  }
}
function failed(e: unknown) { update.state = 'found'; say(String(e), true) }
listen<JobUpdate>('job', ({ payload: u }) => {
  if (u.id !== 'update') return
  if (u.state === 'running') update.progress = u.progress ?? 0
  else if (u.state === 'done') update.state = 'ready'
  else failed(u.state === 'failed' ? u.message : 'Update cancelled.')
})
