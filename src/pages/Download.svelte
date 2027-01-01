<script lang="ts">
  import { t } from '../lang/index.svelte'
  import { ClipboardPaste, LoaderCircle, RefreshCw, Scissors, Search, X } from '../look/icons'
  import { api, clock, parseTime, type Entry } from '../lib/api'
  import { app, Job, queue, say } from '../lib/app.svelte'
  import Scene from '../lib/Scene.svelte'
  import Batch from '../lib/Batch.svelte'
  import Page from '../lib/Page.svelte'
  import Row from '../lib/Row.svelte'
  import Rows from '../lib/Rows.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import Seg from '../lib/Seg.svelte'
  import { settings } from '../lib/settings.svelte'

  const o = $derived(settings.download)
  const jobs = $derived(queue.of('download'))
  const ready = $derived(jobs.filter((j) => j.state === 'ready'))
  let links = $state('')
  /** The links being looked up. */
  let looking = $state<string[]>([])
  let problems = $state<string[]>([])
  let playlists = $state<string[]>([])
  let n = 0

  const HEIGHTS = [[0, 'Best available'], [2160, '4K (2160p)'], [1440, '1440p'], [1080, '1080p (Full HD)'], [720, '720p (HD)'], [480, '480p'], [360, '360p']] as const

  function add(e: Entry, badge = '') {
    if (queue.of('download').some((j) => j.detail.url === e.url && j.state === 'ready')) return
    queue.add(new Job('download', e.title, { url: e.url, thumbnail: e.thumbnail, duration: e.duration, badge }))
  }
  async function find(url: string, whole = false) {
    const id = `link${++n}`
    looking.push(id)
    try {
      const f = await api.lookUp(id, url, whole)
      const tall = f.heights[0]
      f.entries.forEach((e) => add(e, f.playlist ? f.title : [f.channel, tall && t(`Up to ${tall >= 2160 ? '4K' : `${tall}p`}`)].filter(Boolean).join(' · ')))
      if (!f.entries.length) problems.push('That playlist is empty or private.')
      // A video opened from a playlist: offer the rest instead of guessing.
      if (!whole && !f.playlist && /[?&]list=(?!RD|WL|LL)/.test(url)) playlists.push(url)
    } catch (e) {
      if (e !== 'cancelled') problems.push(String(e))
    } finally { looking = looking.filter((x) => x !== id) }
  }
  function submit() {
    const urls = [...new Set(links.split(/\s+/).filter(Boolean))]
    if (!urls.length) return
    links = ''
    problems = []
    urls.forEach((u) => find(/^https?:\/\//.test(u) ? u : `https://${u}`))
  }
  async function paste() {
    links = (await navigator.clipboard.readText().catch(() => '')).trim()
    if (!links) return say('Nothing to paste. Copy a link first.')
    submit()
  }
  $effect(() => {
    if (!app.link) return
    links = app.link
    app.link = ''
    submit()
  })
  const kind = $derived(o.type === 'video' ? 'mp4' : o.type)
  const run = (job: Job) => {
    let part: [number, number | null] | null = null
    if (job.part) {
      // Nothing in the second box means to the end.
      const from = parseTime(job.part.from), to = job.part.to.trim() ? parseTime(job.part.to) : Infinity
      if (from === null || to === null || to <= from) return say('Enter times like 1:30. The end must be after the start.', true)
      if (from || to < Infinity) part = [from, to < Infinity ? to : null]
    }
    // Remembered, so the jar still says what's in it after the choice above changes.
    job.target = kind
    queue.start(job, { kind: 'download', options: {
      url: job.detail.url!, audio: o.type === 'video' ? null : o.type, maxHeight: o.height || null, subtitles: o.subtitles, part,
    } }, settings.downloadDir ?? app.about?.downloads ?? null)
  }
  // Sites change, and a newer downloader is often all it takes.
  let updating = $state(false)
  async function renew(job: Job) {
    updating = true
    try { await api.updateDownloader(); run(job) } catch (e) { say(String(e), true) } finally { updating = false }
  }
</script>

<Page title="Download">
  {#snippet actions()}
    <Batch tool="download" retry={run} />
  {/snippet}
  <form onsubmit={(e) => { e.preventDefault(); submit() }}>
    <textarea class="input" rows={Math.min(5, links.split('\n').length)} placeholder="Paste video links here, one per line" aria-label="Video links" spellcheck="false" bind:value={links}
      onpaste={() => setTimeout(() => { if (/^\s*https?:\/\/\S+\s*$/.test(links)) submit() })}
      onkeydown={(e) => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); submit() } }}></textarea>
    {#if links.trim()}<button class="btn pour big"><Search size={17} />Add</button>
    {:else}<button type="button" class="btn big" onclick={paste}><ClipboardPaste size={17} />Paste</button>{/if}
  </form>
  <div class="opts">
    <Seg label="Download as" bind:value={o.type} options={[['video', 'Video'], ['mp3', 'Audio (MP3)'], ['m4a', 'Audio (M4A)']]} />
    {#if o.type === 'video'}
      <select aria-label="Quality" bind:value={o.height}>{#each HEIGHTS as [h, name]}<option value={h}>{t(name)}</option>{/each}</select>
      <label class="subs"><input class="switch" type="checkbox" role="switch" bind:checked={o.subtitles} />Subtitles</label>
    {/if}
  </div>
  {#each problems as p, i}<div class="problem" role="alert"><p>{t(p)}</p><button class="btn bare icon" title="Dismiss" aria-label="Dismiss" onclick={() => (problems = problems.filter((_, x) => x !== i))}><X size={17} /></button></div>{/each}
  {#each playlists as url}
    <p class="offer">This video is in a playlist.
      <button class="btn" onclick={() => { playlists = playlists.filter((x) => x !== url); find(url, true) }}>Add whole playlist</button>
      <button class="btn bare" onclick={() => (playlists = playlists.filter((x) => x !== url))}>Only this video</button></p>
  {/each}
  {#if looking.length}<div class="soft looking"><LoaderCircle size={17} /><span role="status">Getting video info</span><button class="btn bare" onclick={() => looking.forEach(api.cancelJob)}>Cancel</button></div>{/if}
  {#if jobs.length}
    <Rows {jobs}>
      {#snippet row(job)}
        <Row {job} label={job.state === 'ready' ? kind : job.target || kind} retry={() => run(job)}>
          {#if job.part}
            <input class="input num time" aria-label="Start of {job.name}" bind:value={job.part.from} /><span class="soft">–</span><input class="input num time" aria-label="End of {job.name}" placeholder="End" bind:value={job.part.to} />
            <button class="btn bare" onclick={() => (job.part = null)}>Full video</button>
          {:else}
            <button class="btn bare" onclick={() => (job.part = { from: '0:00', to: clock(job.detail.duration ?? null) })}><Scissors size={15} />Trim</button>
          {/if}
          {#if job.state === 'failed'}<button class="btn" disabled={updating} onclick={() => renew(job)}><RefreshCw size={15} />{updating ? 'Updating the downloader' : 'Update downloader & retry'}</button>{/if}
        </Row>
      {/snippet}
    </Rows>
  {:else if !looking.length}
    <div class="empty">
      <Scene set="download" />
      <h2>Paste a video link to start</h2>
      <p class="soft">Works with YouTube videos, Shorts and playlists, and most other video sites. Only download videos you have the right to keep.</p>
    </div>
  {/if}
  {#snippet foot()}
    <SaveTo bind:dir={settings.downloadDir} beside={false} />
    <button class="btn pour big" disabled={!ready.length} onclick={() => ready.forEach(run)}>{ready.length > 1 ? `Download ${ready.length} files` : 'Download'}</button>
  {/snippet}
</Page>

<style>
  form { display: flex; gap: 0.6em; align-items: flex-start; }
  textarea { flex: 1; font-size: 1.08em; min-height: 2.7em; padding: 0.65em 0.9em; field-sizing: content; max-height: 9em; }
  .opts { display: flex; align-items: center; flex-wrap: wrap; gap: 0.8em 1.1em; padding: 0.3em 0 0.5em; }
  .subs { display: flex; align-items: center; gap: 0.6em; }
  .time { width: 5.2em; }
  .problem { display: flex; align-items: center; justify-content: space-between; gap: 0.6em; padding-block: 0.35em; padding-inline: 1em 0.5em; border-radius: var(--round); background: var(--bad-bg); color: var(--bad); }
  .problem p { padding: 0.35em 0; user-select: text; } .problem .btn { flex: none; color: inherit; }
  .offer { display: flex; align-items: center; gap: 0.6em; padding-block: 0.4em; padding-inline: 1em 0.5em; border-radius: var(--round); background: var(--sunk); }
  .offer .btn:first-of-type { margin-inline-start: auto; }
  .looking { display: flex; align-items: center; gap: 0.6em; }
  .looking :global(svg) { animation: spin 0.9s linear infinite; }
  .empty { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center; }
  .empty h2 { font-size: 1.7em; margin-top: 0.8em; }
  .empty p { max-width: 46ch; margin-top: 0.5em; text-wrap: balance; }
  @keyframes spin { to { rotate: 1turn; } }
</style>
