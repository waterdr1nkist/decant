<script lang="ts">
  import { t } from '../lang/index.svelte'
  import { ArrowRight, Images, Plus } from '../look/icons'
  import { lacks } from '../lib/addon'
  import { addons } from '../lib/addons.svelte'
  import { api, type How, type Kind, type Missing, type SpeechModel } from '../lib/api'
  import { app, Job, queue, say } from '../lib/app.svelte'
  import Batch from '../lib/Batch.svelte'
  import Drop from '../lib/Drop.svelte'
  import InstallOcr from '../lib/InstallOcr.svelte'
  import Page from '../lib/Page.svelte'
  import Reader from '../lib/Reader.svelte'
  import Row from '../lib/Row.svelte'
  import Rows from '../lib/Rows.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import Way from '../lib/Way.svelte'
  import { inShort, run as runRecipe, suits } from '../lib/recipes.svelte'
  import { settings, type Recipe } from '../lib/settings.svelte'

  const FIRST: Record<Kind, string> = { image: 'jpg', audio: 'mp3', video: 'mp4', sheet: 'xlsx', subtitle: 'srt', document: 'pdf', slides: 'docx', pdf: 'docx' }
  const jobs = $derived(queue.of('convert'))
  const ready = $derived(jobs.filter((j) => j.state === 'ready'))
  /** Formats every waiting file can become, for changing them all at once. */
  const shared = $derived(ready.length > 1 ? ready[0].detail.targets!.filter((t) => ready.every((j) => j.detail.targets!.includes(t))) : [])
  const KINDS = ['image', 'video', 'audio', 'document', 'slides', 'sheet', 'pdf', 'subtitle'] as const
  /** In a mixed batch, each kind with a few files gets a choice of its own. */
  const kinds = $derived(new Set(ready.map((j) => j.detail.kind)).size < 2 ? [] : KINDS.flatMap((kind) => {
    const these = ready.filter((j) => j.detail.kind === kind)
    const to = these.length > 1 ? these[0].detail.targets!.filter((t) => these.every((j) => j.detail.targets!.includes(t))) : []
    return to.length ? [{ kind, these, to }] : []
  }))
  const every = (kind: Kind, n: number) => ({ image: `All ${n} images to…`, video: `All ${n} videos to…`, audio: `All ${n} audio files to…`, document: `All ${n} documents to…`, slides: `All ${n} presentations to…`, sheet: `All ${n} spreadsheets to…`, pdf: `All ${n} PDFs to…`, subtitle: `All ${n} subtitle files to…` })[kind]
  /** These are saved at a quality somebody can choose. */
  const graded = $derived(ready.some((j) => ['jpg', 'webp', 'avif'].includes(j.target)))
  const photos = $derived(ready.filter((j) => j.detail.kind === 'image'))
  const talk = (j: Job) => ['audio', 'video'].includes(j.detail.kind!) && ['srt', 'txt'].includes(j.target)
  const reads = (j: Job) => j.detail.kind === 'image' && j.target === 'txt'
  /** Pictures Windows has nothing to read with. */
  const unread = $derived(jobs.filter((j) => j.state === 'failed' && lacks(j.text)))
  // ---- making videos larger on the way
  const filmed = (j: Job) => j.detail.kind === 'video' && ['mp4', 'mkv', 'mov', 'webm', 'avi', 'wmv', 'm4v', 'mpg', 'flv'].includes(j.target)
  const films = $derived(ready.filter(filmed))
  let better = $state<Way>()
  /** "ai2" is twice as large with the AI. Only for this time, so nobody finds their videos grown a week later. */
  let larger = $state('')
  async function setLarger(el: HTMLSelectElement) {
    const n = el.value.replace(/\D/g, ''), how = el.value.startsWith('ai') ? await better!.way('upscaler') : n ? 'basic' : ''
    if (how || !el.value) larger = how && `${how}${n}`
    el.value = larger
  }
  const enlarge = (j: Job) => { const m = filmed(j) && /^(ai|basic)([24])$/.exec(larger); return m ? { times: +m[2] as 2 | 4, how: m[1] as How } : null }
  const wait = (m: SpeechModel) => (m.ready ? '' : ` (one-time ${m.mb} MB download)`)
  let drop = $state<Drop>()
  // The smaller installer leaves out the two largest converters. They're fetched the first time, which is worth knowing beforehand.
  let later = $state.raw<Missing[]>([])
  $effect(() => { void jobs.filter((j) => j.state === 'done').length; api.missingTools().then((m) => (later = m), () => {}) })
  const papers = ['document', 'slides', 'sheet'], needs = $derived(later.find((m) => (m.id === 'documents' && ready.some((j) => papers.includes(j.detail.kind!) || ['docx', 'epub', 'odt', 'html', 'md', 'rtf'].includes(j.target))) || (m.id === 'speech' && ready.some(talk))))

  // ---- recipes that suit everything that's waiting
  let recipes = $state.raw<Recipe[]>([])
  const paths = $derived(ready.map((j) => j.detail.path!).filter(Boolean).join('|'))
  $effect(() => {
    const files = paths.split('|').filter(Boolean)
    void $state.snapshot(settings.recipes)
    if (!files.length || !settings.recipes.length) { recipes = []; return }
    let gone = false
    suits(files).then((r) => { if (!gone) recipes = r }, () => {})
    return () => (gone = true)
  })
  /** Takes the place of what was waiting. */
  async function cook(r: Recipe) { const these = ready; these.forEach((j) => queue.remove(j)); await runRecipe(r, these.map((j) => j.detail.path!)) }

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
  const run = (job: Job) => job.detail.recipe ? queue.again(job) : queue.start(job, { kind: 'convert', src: job.detail.path!, target: job.target, quality: settings.imageQuality, model: settings.speech, enlarge: enlarge(job) }, settings.convertDir)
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
      <Batch tool="convert" retry={(j) => (j.detail.path ? run(j) : queue.again(j))} can={(j) => !!j.target} />
      <button class="btn" onclick={() => drop?.browse()}><Plus size={17} />Add files</button>
    {/if}
  {/snippet}
  {#if needs}<p class="soft">{needs.id === 'speech' ? `The first time, Decant downloads its speech tool (${needs.mb} MB).` : `The first time, Decant downloads its document converter (${needs.mb} MB).`}</p>{/if}
  {#if unread.length}<div class="lack" role="status"><span>Offline OCR reads English and Chinese without any help from Windows.</span><InstallOcr then={() => unread.forEach((j) => (j.detail.path ? run(j) : queue.again(j)))} /></div>{/if}
  {#if shared.length || kinds.length || graded || photos.length > 1 || ready.some(talk) || ready.some(reads) || recipes.length || films.length}<div class="all">
    {#if recipes.length}<select aria-label="Run a recipe" value="" onchange={(e) => { const r = recipes.find((r) => r.id === e.currentTarget.value); e.currentTarget.value = ''; if (r) void cook(r) }}>
      <option value="" hidden>Run a recipe</option>{#each recipes as r (r.id)}<option value={r.id} title={inShort(r)}>{r.name}</option>{/each}</select>{/if}
    {#if ready.some(talk)}
      <label><span class="soft">Speech to text</span>
        <select bind:value={settings.speech}>{#each addons.speech as m}<option value={m.id}>{m.id === 'fast' ? 'Fast' : 'Accurate'}{wait(m)}</option>{/each}</select>
      </label>
    {/if}
    {#if ready.some(reads)}<div class="reader"><span class="soft">Text recognition</span><Reader /></div>{/if}
    {#if photos.length > 1}<button class="btn" onclick={combine}><Images size={16} />Combine {photos.length} photos into one PDF</button>{/if}
    {#if shared.length}<label>
      <span class="soft">Convert all {ready.length} to</span>
      <select value="" onchange={(e) => { ready.forEach((j) => choose(j, e.currentTarget.value)); e.currentTarget.value = '' }}>
        <option value="" hidden>Choose format</option>
        {#each shared as to}<option value={to}>{t(name(to, ready[0]))}</option>{/each}
      </select>
    </label>{/if}
    {#each kinds as k (k.kind)}
      <select aria-label={t(every(k.kind, k.these.length))} value="" onchange={(e) => { k.these.forEach((j) => choose(j, e.currentTarget.value)); e.currentTarget.value = '' }}>
        <option value="" hidden>{t(every(k.kind, k.these.length))}</option>
        {#each k.to as to}<option value={to}>{t(name(to, k.these[0]))}</option>{/each}
      </select>
    {/each}
    {#if films.length}<label title="Makes the new videos larger, up to 4K."><span class="soft">Upscale videos</span><select value={larger} onchange={(e) => void setLarger(e.currentTarget)}><option value="">Off</option>
      {#each ['ai', 'basic'] as how}{#each [2, 4] as n}<option value="{how}{n}">{how === 'ai' ? `Upscale ${n}× (AI)` : `Upscale ${n}× (basic)`}</option>{/each}{/each}</select></label>{/if}
    {#if graded}<label class="grade" title="For JPG, WebP and AVIF"><span class="soft">Quality</span><input type="range" min="40" max="100" aria-label="Image quality" bind:value={settings.imageQuality} style="--at:{((settings.imageQuality - 40) / 60) * 100}%" /><b class="num">{settings.imageQuality}</b></label>{/if}
  </div>{/if}
  {#if films.length && larger.startsWith('ai')}<p class="soft">AI draws every frame one by one, so this can take many times longer than the video lasts. It works on videos of up to 2 minutes.</p>{/if}
  {#if jobs.length}
    <Rows {jobs}>
      {#snippet row(job)}
        <Row {job} label={job.state === 'done' ? job.target : ext(job.name)} retry={job.target ? () => (job.detail.path ? run(job) : queue.again(job)) : undefined}>
          {#if job.target && !job.detail.recipe}
            <ArrowRight class="onwards" size={15} color="var(--soft)" />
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

<Way bind:this={better} />

<style>
  .all { display: flex; align-items: center; justify-content: flex-end; gap: 0.6em 1.2em; flex-wrap: wrap; padding-bottom: 0.2em; } .all label { display: flex; align-items: center; gap: 0.6em; }
  .reader { display: flex; align-items: center; gap: 0.6em; }
  .lack { display: flex; flex-wrap: wrap; align-items: center; gap: 0.6em 1em; padding: 0.8em 1em; border-radius: var(--round); background: var(--sunk); } .lack > span { flex: 1 1 18em; }
  .all .grade { padding: 0 0.9em; min-height: 2.3em; border-radius: calc(var(--round) * 0.8); background: var(--sunk); } .grade input { width: 7em; } .grade b { min-width: 3ch; text-align: end; font-weight: 600; }
  .empty { flex: 1; display: flex; min-height: 0; }
  .hide { display: none; }
</style>
