<script lang="ts">
  import { t } from '../lang/index.svelte'
  import { Plus } from '../look/icons'
  import { api } from '../lib/api'
  import { add } from '../lib/recipes.svelte'
  import { go as spot } from '../lib/seek.svelte'
  import { app, askGpu, Job, queue, loaded, say } from '../lib/app.svelte'
  import Batch from '../lib/Batch.svelte'
  import Drop from '../lib/Drop.svelte'
  import Page from '../lib/Page.svelte'
  import Row from '../lib/Row.svelte'
  import Rows from '../lib/Rows.svelte'
  import Saved from '../lib/Saved.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import Seg from '../lib/Seg.svelte'
  import { compressWith, settings, type Preset } from '../lib/settings.svelte'

  askGpu()
  const o = $derived(settings.compress)
  const jobs = $derived(queue.of('compress'))
  const ready = $derived(jobs.filter((j) => j.state === 'ready'))
  const shrunk = $derived(jobs.filter((j) => j.state === 'done' && j.before && j.after !== null && j.outputs.length))
  const total = (which: 'before' | 'after') => shrunk.reduce((a, j) => a + j[which]!, 0)
  const same = (p: Preset) => o.mode === p.mode && (p.mode === 'size' ? o.mb === p.mb : o.quality === p.quality) && o.maxHeight === p.maxHeight && o.hevc === p.hevc
  const chosen = $derived(settings.presets.find(same))
  /** Some choices only mean something for videos. */
  const videos = $derived(!jobs.length || jobs.some((j) => j.detail.kind === 'video'))
  /** In a PDF only the pictures get smaller, and by how sharp they are rather than how tall. */
  const pdfs = $derived(jobs.length > 0 && jobs.every((j) => j.detail.kind === 'pdf'))
  let naming = $state<string | null>(null)
  function keep() {
    const name = naming?.trim()
    naming = null
    if (!name) return
    const { mode, mb, quality, maxHeight, hevc } = $state.snapshot(o)
    settings.presets = [...settings.presets.filter((p) => p.name !== name), { name, mode, mb, quality, maxHeight, hevc }]
  }
  let drop = $state<Drop>()

  $effect(() => {
    if (!app.incoming.length) return
    const paths = app.incoming
    app.incoming = []
    Promise.all([api.inspect(paths), loaded]).then(([files]) => {
      if (!files.length) return say('No supported files in that folder.', true)
      queue.add(...files.filter((f) => !jobs.some((j) => j.detail.path === f.path && j.state === 'ready')).map((f) => {
        const job = new Job('compress', f.name, { path: f.path, size: f.size, kind: f.kind ?? '' })
        if (!app.about?.shrinkable.includes(f.name.split('.').pop()!.toLowerCase())) { job.state = 'failed'; job.detail.unfit = true; job.text = "Can’t compress this file type. Use a video, photo or PDF." }
        return job
      }))
    })
  })

  const run = (job: Job) => queue.start(job, { kind: 'compress', src: job.detail.path!, options: compressWith(o, o.gpu) }, settings.compressDir)
</script>

<Page title="Compress">
  {#snippet actions()}
    {#if jobs.length}
      <Batch tool="compress" retry={run} can={(j) => j.detail.size !== undefined} />
      <button class="btn" onclick={() => drop?.browse()}><Plus size={17} />Add files</button>
    {/if}
  {/snippet}
  <div class="split">
    <div class="list">
      {#if jobs.length}
        <Rows {jobs}>
          {#snippet row(job)}
            <Row {job} label={job.name.split('.').pop() ?? ''} retry={job.detail.size !== undefined && !job.detail.unfit ? () => run(job) : undefined} />
          {/snippet}
        </Rows>
      {/if}
      <div class={['empty', { hide: jobs.length > 0 }]}>
        <Drop bind:this={drop} set="compress" title="Drop videos, photos or PDFs to compress" hint="Saves a smaller copy and keeps the original." extensions={app.about?.shrinkable ?? ['mp4']} />
      </div>
    </div>
    <aside class="card">
      <div class="presets glide fill">
        {#each settings.presets as p (p.name)}
          <button class={['btn', { here: chosen === p }]} aria-pressed={chosen === p} onclick={() => { const { name, ...rest } = $state.snapshot(p); Object.assign(o, rest) }}><span class="clip">{t(p.name)}</span><small class="num">{p.mode === 'size' ? `${p.mb} MB` : `Quality ${p.quality}`}</small></button>
        {/each}
        {#if naming !== null}
          <form onsubmit={(e) => { e.preventDefault(); keep() }}>
            <!-- svelte-ignore a11y_autofocus -->
            <input class="input" autofocus maxlength="24" placeholder="Preset name" aria-label="Preset name" bind:value={naming} onkeydown={(e) => { if (e.key === 'Escape') naming = null }} />
            <button class="btn">Save</button>
          </form>
        {:else if chosen}<button class="link soft" onclick={() => (settings.presets = settings.presets.filter((p) => p !== chosen))}>Delete preset</button><button class="link soft" title="Converts, compresses or removes metadata in one go, starting with this preset" onclick={() => { const r = add(); r.steps = [{ do: 'compress', preset: chosen!.name }, { do: 'clean' }]; void spot('Recipes') }}>Use in a recipe</button>
        {:else}<button class="link" onclick={() => (naming = '')}>Save as preset</button>{/if}
      </div>
      <Seg label="Compress by" bind:value={o.mode} options={[['size', 'Target size'], ['quality', 'Quality']]} />
      {#if o.mode === 'size'}
        <div class="target num"><input class="num" type="number" min="0.1" max="20000" step="any" aria-label="Target size in megabytes" value={o.mb}
          onchange={(e) => { o.mb = Math.min(20000, Math.max(0.1, Math.round(Number(e.currentTarget.value) * 10) / 10 || 25)); e.currentTarget.value = String(o.mb) }} /> MB or less</div>
      {:else}
        <div>
          <input type="range" min="0" max="100" step="5" aria-label="Quality" bind:value={o.quality} style="--at:{o.quality}%" />
          <div class="ends soft"><span>Smaller file</span><span>Better quality</span></div>
        </div>
      {/if}
      {#if pdfs}<p class="soft hint">{o.mode === 'size' ? 'Images go down to between 200 and 72 DPI, as far as it takes to fit. Text stays sharp.' : `Images are saved at up to ${80 + Math.round(1.2 * o.quality)} DPI. Text stays sharp.`}</p>
      {:else}<label><span>Resolution</span>
        <select bind:value={o.maxHeight}>
          <option value={0}>Original</option>
          {#each [2160, 1440, 1080, 720, 480] as h}<option value={h}>Up to {h === 2160 ? '4K' : `${h}p`}</option>{/each}
        </select>
      </label>{/if}
      {#if videos}<label><span>Video codec</span>
        <select bind:value={o.hevc}><option value={false}>H.264 (most compatible)</option><option value={true}>H.265 / HEVC (more efficient)</option></select>
      </label>{/if}
      {#if videos && app.gpu}
        <label class="row"><span>Hardware encoding (GPU)<small class="soft">Much faster, slightly lower quality</small></span><input class="switch" type="checkbox" role="switch" bind:checked={o.gpu} /></label>
      {/if}
    </aside>
  </div>
  {#snippet foot()}
    <SaveTo bind:dir={settings.compressDir} />
    {#if shrunk.length}<Saved before={total('before')} after={total('after')} />{/if}
    <button class="btn pour big" disabled={!ready.length} onclick={() => ready.forEach(run)}>{ready.length > 1 ? `Compress ${ready.length} files` : 'Compress'}</button>
  {/snippet}
</Page>

<style>
  /* The list runs on under the floating bar. The settings stop above it. */
  .split { flex: 1; margin-bottom: calc(-1 * var(--under)); min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) 18.5em; gap: 1.4em; }
  .list { min-height: 0; overflow: hidden auto; padding-bottom: var(--under); display: flex; flex-direction: column; }
  .empty { flex: 1; display: flex; min-height: 0; } .hide { display: none; }
  aside { display: flex; flex-direction: column; gap: 1.25em; overflow: auto; padding: 1.2em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); align-self: start; max-height: calc(100% - var(--under)); }
  .target { display: flex; align-items: baseline; gap: 0.35em; font: 600 1.25em/1 var(--display); white-space: nowrap; }
  .target input { width: 3.1ch; field-sizing: content; min-width: 1.4ch; max-width: 6ch; border: 0; border-bottom: 2px solid var(--pour-line); background: none; padding: 0; font: 700 2.6em/1.05 var(--display); letter-spacing: -0.03em; user-select: text; }
  .target input::-webkit-inner-spin-button { appearance: none; }
  .presets { container-type: inline-size; display: grid; grid-template-columns: 1fr 1fr; gap: 0.7em 0.45em; }
  /* A name as long as "Website photo" has to fit in every style, so the names shrink a little before any of them is cut off. --long-name is how long it is in the style's letters. */
  .presets > .btn { flex-direction: column; gap: 0; padding: 0.4em 0.2em; min-width: 0; } .presets > .btn span { max-width: 100%; font-size: clamp(0.8em, (50cqi - 1em) / var(--long-name, 6.6), 1em); }
  .presets .link, .presets form { justify-self: start; margin-top: 0.2em; } .presets form, .presets .link:not(.soft) { grid-column: 1 / -1; } .presets form { display: flex; gap: 0.4em; } .presets .input { flex: 1; }
  small { font-weight: 400; font-size: 0.86em; opacity: 0.85; display: block; }
  .hint { text-wrap: pretty; }
  .ends { display: flex; justify-content: space-between; font-size: 0.9em; }
  label { display: flex; flex-direction: column; gap: 0.35em; font-weight: 500; }
  .row { flex-direction: row; justify-content: space-between; align-items: center; }
  @container page (width < 56em) { .split { grid-template-columns: minmax(0, 1fr) 17em; gap: 1em; } }
</style>
