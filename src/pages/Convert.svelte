<script lang="ts">
  import { t } from '../lang/index.svelte'
  import { Images, Plus } from '../look/icons'
  import { api, type Kind, type SpeechModel } from '../lib/api'
  import { app, Job, queue, say } from '../lib/app.svelte'
  import Drop from '../lib/Drop.svelte'
  import Page from '../lib/Page.svelte'
  import Row from '../lib/Row.svelte'
  import Rows from '../lib/Rows.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import { settings } from '../lib/settings.svelte'

  const FIRST: Record<Kind, string> = { image: 'jpg', audio: 'mp3', video: 'mp4', sheet: 'xlsx', subtitle: 'srt', document: 'pdf', slides: 'docx', pdf: 'docx' }
  const jobs = $derived(queue.of('convert'))
  const ready = $derived(jobs.filter((j) => j.state === 'ready'))
  const finished = $derived(jobs.some((j) => !j.busy && j.state !== 'ready'))
  /** Formats every waiting file can become, for changing them all at once. */
  const shared = $derived(ready.length > 1 ? ready[0].detail.targets!.filter((t) => ready.every((j) => j.detail.targets!.includes(t))) : [])
  const photos = $derived(ready.filter((j) => j.detail.kind === 'image'))
  const talk = (j: Job) => ['audio', 'video'].includes(j.detail.kind!) && ['srt', 'txt'].includes(j.target)
  let models = $state<SpeechModel[]>([])
  // Looked up again after each job, because the first one fetches a model.
  $effect(() => { void jobs.filter((j) => j.state === 'done').length; api.speechModels().then((m) => (models = m)) })
  const wait = (m: SpeechModel) => (m.ready ? '' : ` (one-time ${m.mb} MB download)`)
  let drop = $state<Drop>()

  $effect(() => {
    if (!app.incoming.length) return
    const paths = app.incoming
    app.incoming = []
    api.inspect(paths).then((files) => {
      if (!files.length) return say('No supported files in that folder.', true)
      queue.add(...files.filter((f) => !jobs.some((j) => j.detail.path === f.path && j.state === 'ready')).map((f) => {
        const job = new Job('convert', f.name, { path: f.path, size: f.size, kind: f.kind ?? '', targets: f.targets })
        if (f.problem) { job.state = 'failed'; job.text = f.problem }
        // Start from whatever this kind of file was turned into last time.
        const usual = settings.targets[f.kind ?? ''] ?? FIRST[f.kind as Kind]
        job.target = f.targets.includes(usual) ? usual : (f.targets[0] ?? '')
        return job
      }))
    })
  })

  const ext = (name: string) => name.split('.').pop() ?? ''
  const name = (t: string, job: Job) => (t === 'srt' && ['audio', 'video'].includes(job.detail.kind!) ? 'Subtitles (SRT)' : t === 'txt' && ['audio', 'video', 'image'].includes(job.detail.kind!) ? (job.detail.kind === 'image' ? 'Text (OCR)' : 'Text (TXT)') : t.toUpperCase())
  function choose(job: Job, t: string) {
    job.target = t
    settings.targets[job.detail.kind!] = t
  }
  const run = (job: Job) => queue.start(job, { kind: 'convert', src: job.detail.path!, target: job.target, quality: settings.imageQuality, model: settings.speech }, settings.convertDir)
  function combine() {
    const srcs = photos.map((j) => j.detail.path!)
    const job = new Job('convert', t(`${srcs.length} photos in one PDF`))
    job.target = 'pdf'
    photos.forEach((j) => queue.remove(j))
    queue.add(job)
    queue.start(job, { kind: 'album', srcs }, settings.convertDir)
  }
</script>

<Page title="Convert">
  {#snippet actions()}
    {#if jobs.length}
      {#if finished}<button class="btn bare" onclick={() => queue.clear('convert')}>Clear list</button>{/if}
      <button class="btn" onclick={() => drop?.browse()}><Plus size={17} />Add files</button>
    {/if}
  {/snippet}
  {#if shared.length || photos.length > 1 || ready.some(talk)}<div class="all">
    {#if ready.some(talk)}
      <label><span class="soft">Speech to text</span>
        <select bind:value={settings.speech}>{#each models as m}<option value={m.id}>{m.id === 'fast' ? 'Fast' : 'Accurate'}{wait(m)}</option>{/each}</select>
      </label>
    {/if}
    {#if photos.length > 1}<button class="btn" onclick={combine}><Images size={16} />Combine {photos.length} photos into one PDF</button>{/if}
    {#if shared.length}<label>
      <span class="soft">Convert all {ready.length} to</span>
      <select value="" onchange={(e) => { ready.forEach((j) => choose(j, e.currentTarget.value)); e.currentTarget.value = '' }}>
        <option value="" hidden>Choose format</option>
        {#each shared as to}<option value={to}>{t(name(to, ready[0]))}</option>{/each}
      </select>
    </label>{/if}
  </div>{/if}
  {#if jobs.length}
    <Rows {jobs}>
      {#snippet row(job)}
        <Row {job} label={job.state === 'done' ? job.target : ext(job.name)} retry={job.target ? () => (job.detail.path ? run(job) : queue.again(job)) : undefined}>
          {#if job.target}
            <span class="soft">to</span>
            <select aria-label="Format for {job.name}" value={job.target} onchange={(e) => choose(job, e.currentTarget.value)}>
              {#each job.detail.targets! as to}<option value={to}>{t(name(to, job))}</option>{/each}
            </select>
          {/if}
        </Row>
      {/snippet}
    </Rows>
  {/if}
  <div class={['empty', { hide: jobs.length > 0 }]}>
    <Drop bind:this={drop} set="convert" title="Drop files to convert" hint="Photos, videos, audio, documents, spreadsheets, subtitles and PDFs. Folders work too." extensions={app.about?.inputs ?? ['*']} />
  </div>
  {#snippet foot()}
    <SaveTo bind:dir={settings.convertDir} />
    <button class="btn pour big" disabled={!ready.length} onclick={() => ready.forEach(run)}>
      {ready.length > 1 ? `Convert ${ready.length} files` : 'Convert'}
    </button>
  {/snippet}
</Page>

<style>
  .all { display: flex; align-items: center; justify-content: flex-end; gap: 0.6em 1.2em; flex-wrap: wrap; padding-bottom: 0.2em; } .all label { display: flex; align-items: center; gap: 0.6em; }
  .empty { flex: 1; display: flex; min-height: 0; }
  .hide { display: none; }
</style>
