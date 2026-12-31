<script lang="ts">
  import { ClipboardPaste, LoaderCircle, Scissors, Search } from '@lucide/svelte'
  import { api, clock, parseTime, type Entry } from '../lib/api'
  import { app, Job, queue, say } from '../lib/app.svelte'
  import Jar from '../lib/Jar.svelte'
  import Page from '../lib/Page.svelte'
  import Row from '../lib/Row.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import Seg from '../lib/Seg.svelte'
  import { settings } from '../lib/settings.svelte'

  const o = $derived(settings.download)
  const jobs = $derived(queue.of('download'))
  const ready = $derived(jobs.filter((j) => j.state === 'ready'))
  let links = $state('')
  let looking = $state(0)
  let problems = $state<string[]>([])
  let playlists = $state<string[]>([])
  let n = 0

  const HEIGHTS = [[0, 'Best available'], [2160, '4K'], [1440, '1440p'], [1080, '1080p'], [720, '720p'], [480, '480p'], [360, '360p']] as const

  function add(e: Entry, badge = '') {
    if (queue.of('download').some((j) => j.detail.url === e.url && j.state === 'ready')) return
    queue.add(new Job('download', e.title, { url: e.url, thumbnail: e.thumbnail, duration: e.duration, badge }))
  }
  async function find(url: string, whole = false) {
    looking++
    try {
      const f = await api.lookUp(`look${++n}`, url, whole)
      const tall = f.heights[0]
      f.entries.forEach((e) => add(e, f.playlist ? f.title : [f.channel, tall && `up to ${tall >= 2160 ? '4K' : `${tall}p`}`].filter(Boolean).join(' · ')))
      if (!f.entries.length) problems.push('That playlist is empty or private.')
      // A video opened from a playlist: offer the rest instead of guessing.
      if (!whole && !f.playlist && /[?&]list=(?!RD|WL|LL)/.test(url)) playlists.push(url)
    } catch (e) {
      problems.push(String(e))
    } finally { looking-- }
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
    submit()
  }
  $effect(() => {
    if (!app.link) return
    links = app.link
    app.link = ''
    submit()
  })
  const run = (job: Job) => {
    let part: [number, number] | null = null
    if (job.part) {
      const from = parseTime(job.part.from), to = parseTime(job.part.to)
      if (from === null || to === null || to <= from) return say('Write the times like 1:30, with the end after the start.', true)
      part = [from, to]
    }
    queue.start(job, { kind: 'download', options: {
      url: job.detail.url!, audio: o.type === 'video' ? null : o.type, maxHeight: o.height || null, subtitles: o.subtitles, part,
    } }, settings.downloadDir ?? app.about?.downloads ?? null)
  }
</script>

<Page title="Download">
  {#snippet actions()}
    {#if jobs.some((j) => !j.busy)}<button class="btn bare" onclick={() => queue.clear('download')}>Clear list</button>{/if}
  {/snippet}
  <form onsubmit={(e) => { e.preventDefault(); submit() }}>
    <textarea class="input" rows={Math.min(5, links.split('\n').length)} placeholder="Paste YouTube links here, one per line" aria-label="Video links" spellcheck="false" bind:value={links}
      onpaste={() => setTimeout(() => { if (/^\s*https?:\/\/\S+\s*$/.test(links)) submit() })}
      onkeydown={(e) => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); submit() } }}></textarea>
    {#if links.trim()}<button class="btn pour big"><Search size={17} />Find</button>
    {:else}<button type="button" class="btn big" onclick={paste}><ClipboardPaste size={17} />Paste</button>{/if}
  </form>
  <div class="opts">
    <Seg label="Download as" bind:value={o.type} options={[['video', 'Video'], ['mp3', 'MP3 audio'], ['m4a', 'M4A audio']]} />
    {#if o.type === 'video'}
      <select aria-label="Quality" bind:value={o.height}>{#each HEIGHTS as [h, t]}<option value={h}>{t}</option>{/each}</select>
      <label class="subs"><input class="switch" type="checkbox" role="switch" bind:checked={o.subtitles} />Include English subtitles</label>
    {/if}
  </div>
  {#each problems as p}<p class="problem" role="alert">{p}</p>{/each}
  {#each playlists as url}
    <p class="offer">That video is part of a playlist.
      <button class="btn" onclick={() => { playlists = playlists.filter((x) => x !== url); find(url, true) }}>Add the whole playlist</button>
      <button class="btn bare" onclick={() => (playlists = playlists.filter((x) => x !== url))}>Just this video</button></p>
  {/each}
  {#if looking}<p class="soft looking" role="status"><LoaderCircle size={17} />Looking up {looking > 1 ? `${looking} links` : 'the link'}</p>{/if}
  {#if jobs.length}
    <ul>
      {#each jobs as job (job.id)}
        <Row {job} label={o.type === 'video' ? 'mp4' : o.type} retry={() => run(job)}>
          {#if job.part}
            <input class="input num time" aria-label="Start of {job.name}" bind:value={job.part.from} /><span class="soft">to</span><input class="input num time" aria-label="End of {job.name}" bind:value={job.part.to} />
            <button class="btn bare" onclick={() => (job.part = null)}>Whole video</button>
          {:else}
            <button class="btn bare" onclick={() => (job.part = { from: '0:00', to: clock(job.detail.duration ?? 60) })}><Scissors size={15} />Only part</button>
          {/if}
          {#if job.detail.thumbnail}<img src={job.detail.thumbnail} alt="" loading="lazy" onerror={(e) => (e.currentTarget as HTMLElement).remove()} />{/if}
        </Row>
      {/each}
    </ul>
  {:else if !looking}
    <div class="empty">
      <Jar size={92} level={0.32} />
      <h2>Copy a link, then press Paste</h2>
      <p class="soft">Works with YouTube videos, Shorts and playlists, and most other video sites. Only download videos you have the right to keep.</p>
    </div>
  {/if}
  {#snippet foot()}
    <SaveTo bind:dir={settings.downloadDir} beside={false} />
    <button class="btn pour big" disabled={!ready.length} onclick={() => ready.forEach(run)}>{ready.length > 1 ? `Download ${ready.length} videos` : 'Download'}</button>
  {/snippet}
</Page>

<style>
  form { display: flex; gap: 0.6em; align-items: flex-start; }
  textarea { flex: 1; font-size: 1.08em; min-height: 2.7em; padding: 0.65em 0.9em; field-sizing: content; max-height: 9em; }
  .opts { display: flex; align-items: center; flex-wrap: wrap; gap: 0.8em 1.1em; padding: 0.3em 0 0.5em; }
  .subs { display: flex; align-items: center; gap: 0.6em; }
  .time { width: 5.2em; }
  .problem { padding: 0.7em 1em; border-radius: var(--round); background: var(--bad-bg); color: var(--bad); user-select: text; }
  .offer { display: flex; align-items: center; gap: 0.6em; padding: 0.4em 0.5em 0.4em 1em; border-radius: var(--round); background: var(--sunk); }
  .offer .btn:first-of-type { margin-left: auto; }
  .looking { display: flex; align-items: center; gap: 0.6em; }
  .looking :global(svg) { animation: spin 0.9s linear infinite; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: calc(0.55em * var(--gap)); }
  img { height: 46px; aspect-ratio: 16 / 9; object-fit: cover; border-radius: calc(var(--round) * 0.6); }
  .empty { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center; }
  .empty h2 { font-size: 1.7em; margin-top: 0.8em; }
  .empty p { max-width: 46ch; margin-top: 0.5em; text-wrap: balance; }
  @keyframes spin { to { rotate: 1turn; } }
</style>
