<script lang="ts" module>
  import { t } from '../lang/index.svelte'
  import { SvelteMap } from 'svelte/reactivity'
  import type { Detail } from '../lib/api'
  import { queue } from '../lib/app.svelte'
  /** What was found in each file, or why it couldn't be looked at. Kept while the list is. */
  const found = new SvelteMap<string, Detail[] | string>()
  queue.onGone((j) => found.delete(j.id))
</script>

<script lang="ts">
  import { ChevronDown, Plus } from '../look/icons'
  import { api } from '../lib/api'
  import { app, Job, loaded, say, show } from '../lib/app.svelte'
  import Batch from '../lib/Batch.svelte'
  import Drop from '../lib/Drop.svelte'
  import Page from '../lib/Page.svelte'
  import Row from '../lib/Row.svelte'
  import Rows from '../lib/Rows.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import { settings } from '../lib/settings.svelte'

  const jobs = $derived(queue.of('clean'))
  const list = (j: Job) => { const f = found.get(j.id); return Array.isArray(f) ? f : null }
  // Not the ones with nothing to take out, or that couldn't be read.
  const unread = (j: Job) => typeof found.get(j.id) === 'string'
  const ready = $derived(jobs.filter((j) => j.state === 'ready' && !unread(j) && (!found.has(j.id) || list(j)?.length)))
  const looking = $derived(jobs.some((j) => j.state === 'ready' && !found.has(j.id)))
  let drop = $state<Drop>()
  let open = $state<string | null>(null)

  $effect(() => {
    if (!app.incoming.length) return
    const paths = app.incoming
    app.incoming = []
    Promise.all([api.inspect(paths), loaded]).then(async ([files]) => {
      if (!files.length) return say('No supported files in that folder.', true)
      const fresh = files.filter((f) => !jobs.some((j) => j.detail.path === f.path && j.state === 'ready')).map((f) => {
        const job = new Job('clean', f.name, { path: f.path, size: f.size, kind: f.kind ?? '' })
        if (!app.about?.cleanable.includes(f.name.split('.').pop()!.toLowerCase())) { job.state = 'failed'; job.detail.unfit = true; job.text = "Can’t remove metadata from this file type. Use a photo, video, audio file, PDF or Office document." }
        return job
      })
      queue.add(...fresh)
      // Three at a time, so a big folder doesn't start hundreds of programs at once.
      const line = fresh.filter((j) => j.state === 'ready')
      await Promise.all([0, 1, 2].map(async () => { for (let j = line.shift(); j; j = line.shift()) { const d = await api.hiddenDetails(j.detail.path!).catch(String); if (!j.lapsed) found.set(j.id, d) } }))
    })
  })
  function note(j: Job) {
    const f = found.get(j.id)
    if (f === undefined) return 'Checking'
    if (typeof f === 'string') return f
    if (!f.length) return 'No metadata found'
    const names = f.slice(0, 3).map((d) => d.name).join(', ')
    return f.length > 3 ? `Contains: ${names} (+${f.length - 3})` : `Contains: ${names}`
  }
  /** Clean copies of photos that can be worked on further. */
  const photos = $derived(jobs.filter((j) => j.state === 'done' && j.detail.kind === 'image').flatMap((j) => j.outputs).filter((f) => app.about?.photos.includes(f.split('.').pop()!.toLowerCase())))
  const run = (job: Job) => queue.start(job, { kind: 'clean', src: job.detail.path! }, settings.cleanDir)
</script>

<Page title="Remove metadata">
  {#snippet actions()}
    {#if jobs.length}
      <Batch tool="clean" retry={run} />
      <button class="btn" onclick={() => drop?.browse()}><Plus size={17} />Add files</button>
    {/if}
  {/snippet}
  {#if jobs.length}
    <Rows {jobs}>
      {#snippet row(job)}
        {const details = $derived(list(job))}
        <Row {job} label={job.name.split('.').pop() ?? ''} note={note(job)} retry={job.detail.unfit ? undefined : () => run(job)}>
          {#if details?.length}<button class="btn bare" aria-expanded={open === job.id} onclick={() => (open = open === job.id ? null : job.id)}>{details.length === 1 ? 'Show details' : `See all ${details.length}`}<ChevronDown size={15} style="rotate:{open === job.id ? 180 : 0}deg" /></button>{/if}
        </Row>
        {#if open === job.id && details && !job.busy && job.state !== 'done'}
          <dl>{#each details as d}<div><dt>{t(d.name)}</dt><dd>{t(d.value)}</dd></div>{/each}</dl>
        {/if}
      {/snippet}
    </Rows>
    {#if photos.length}<p class="tip"><button class="link" onclick={() => show('photo', photos)}>Also blur faces in Edit photos</button></p>{/if}
  {/if}
  <div class={['empty', { hide: jobs.length > 0 }]}>
    <Drop bind:this={drop} set="clean" title="Drop files to check for metadata" hint="Photos can store where they were taken (GPS). Documents can store your name. Check what’s inside, then save a clean copy to share." extensions={app.about?.cleanable ?? ['jpg']} />
  </div>
  {#snippet foot()}
    <SaveTo bind:dir={settings.cleanDir} />
    <button class="btn pour big" disabled={!ready.length || looking} onclick={() => ready.forEach(run)}>{looking ? 'Checking' : jobs.length && !ready.length ? 'Nothing to remove' : ready.length > 1 ? `Remove from ${ready.length} files` : 'Remove metadata'}</button>
  {/snippet}
</Page>

<style>
  dl { margin: 0.3em 0 0.5em; padding: 0.7em 1.2em; border-radius: var(--round); background: var(--sunk); display: grid; gap: 0.3em; user-select: text; animation: down 0.16s var(--settle); }
  dl div { display: grid; grid-template-columns: 12em 1fr; gap: 1em; } dt { color: var(--soft); } dd { margin: 0; font-weight: 500; overflow-wrap: anywhere; }
  @keyframes down { from { opacity: 0; translate: 0 -6px; } }
  .tip { margin-top: 0.7em; } .tip .link { color: var(--soft); } .tip .link:hover { color: var(--ink); }
  .empty { flex: 1; display: flex; min-height: 0; } .hide { display: none; }
</style>
