<script lang="ts">
  import { Plus } from '@lucide/svelte'
  import { api } from '../lib/api'
  import { app, Job, queue, say } from '../lib/app.svelte'
  import Drop from '../lib/Drop.svelte'
  import Page from '../lib/Page.svelte'
  import Row from '../lib/Row.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import Seg from '../lib/Seg.svelte'
  import { settings } from '../lib/settings.svelte'

  const o = $derived(settings.compress)
  const jobs = $derived(queue.of('compress'))
  const ready = $derived(jobs.filter((j) => j.state === 'ready'))
  const saved = $derived(jobs.reduce((a, j) => a + (j.before !== null && j.after !== null ? j.before - j.after : 0), 0))
  const SIZES = [[10, 'Discord'], [16, 'WhatsApp'], [25, 'Email'], [100, 'Larger']] as const
  let drop = $state<Drop>()

  $effect(() => {
    if (!app.incoming.length) return
    const paths = app.incoming
    app.incoming = []
    api.inspect(paths).then((files) => {
      if (!files.length) return say('There were no videos in that folder.', true)
      queue.add(...files.filter((f) => !jobs.some((j) => j.detail.path === f.path && j.state === 'ready')).map((f) => {
        const job = new Job('compress', f.name, { path: f.path, size: f.size })
        if (f.kind !== 'video') { job.state = 'failed'; job.text = "This isn't a video. Compress only works on videos." }
        return job
      }))
    })
  })

  const run = (job: Job) => queue.start(job, { kind: 'compress', src: job.detail.path!, options: {
    targetMb: o.mode === 'size' ? o.mb : null, quality: o.quality, hevc: o.hevc, maxHeight: o.maxHeight || null, gpu: o.gpu && !!app.about?.gpu,
  } }, settings.compressDir)
</script>

<Page title="Compress">
  {#snippet actions()}
    {#if jobs.length}
      {#if jobs.some((j) => !j.busy && j.state !== 'ready')}<button class="btn bare" onclick={() => queue.clear('compress')}>Clear list</button>{/if}
      <button class="btn" onclick={() => drop?.browse()}><Plus size={17} />Add videos</button>
    {/if}
  {/snippet}
  <div class="split">
    <div class="list">
      {#if jobs.length}
        <ul>
          {#each jobs as job (job.id)}
            <Row {job} label={job.name.split('.').pop() ?? ''} retry={job.detail.size !== undefined && !job.text.startsWith("This isn't") ? () => run(job) : undefined} />
          {/each}
        </ul>
      {/if}
      <div class={['empty', { hide: jobs.length > 0 }]}>
        <Drop bind:this={drop} title="Drop videos to shrink" hint="The original is always kept. You get a smaller MP4 next to it." button="Choose videos" extensions={app.about?.videos ?? ['mp4']} />
      </div>
    </div>
    <aside>
      <Seg label="Compress by" bind:value={o.mode} options={[['size', 'To a size'], ['quality', 'By quality']]} />
      {#if o.mode === 'size'}
        <div class="target num"><input class="num" type="number" min="1" max="20000" aria-label="Largest size in megabytes" value={o.mb}
          onchange={(e) => { o.mb = Math.min(20000, Math.max(1, Number(e.currentTarget.value) || 25)); e.currentTarget.value = String(o.mb) }} /> MB or less</div>
        <div class="sizes">
          {#each SIZES as [mb, name]}
            <button class="btn" aria-pressed={o.mb === mb} onclick={() => (o.mb = mb)}><b class="num">{mb} MB</b><small>{name}</small></button>
          {/each}
        </div>
      {:else}
        <div>
          <input type="range" min="0" max="100" step="5" aria-label="Quality" bind:value={o.quality} style="--at:{o.quality}%" />
          <div class="ends soft"><span>Smallest file</span><span>Best picture</span></div>
        </div>
      {/if}
      <label><span>Resolution</span>
        <select bind:value={o.maxHeight}>
          <option value={0}>Keep original</option>
          {#each [2160, 1440, 1080, 720, 480] as h}<option value={h}>{h === 2160 ? '4K' : `${h}p`} at most</option>{/each}
        </select>
      </label>
      <label><span>Plays on</span>
        <select bind:value={o.hevc}><option value={false}>Everything</option><option value={true}>Newer devices, better quality</option></select>
      </label>
      {#if app.about?.gpu}
        <label class="row"><span>Use graphics card<small class="soft">Much faster, slightly lower quality</small></span><input class="switch" type="checkbox" role="switch" bind:checked={o.gpu} /></label>
      {/if}
    </aside>
  </div>
  {#snippet foot()}
    <SaveTo bind:dir={settings.compressDir} />
    {#if saved > 1048576}<span class="soft num">{(saved / 1048576).toFixed(0)} MB saved so far</span>{/if}
    <button class="btn pour big" disabled={!ready.length} onclick={() => ready.forEach(run)}>{ready.length > 1 ? `Compress ${ready.length} videos` : 'Compress'}</button>
  {/snippet}
</Page>

<style>
  .split { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) 18.5em; gap: 1.4em; }
  .list { min-height: 0; overflow: auto; display: flex; flex-direction: column; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: calc(0.55em * var(--gap)); }
  .empty { flex: 1; display: flex; min-height: 0; } .hide { display: none; }
  aside { display: flex; flex-direction: column; gap: 1.25em; overflow: auto; padding: 1.2em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); align-self: start; max-height: 100%; }
  .target { display: flex; align-items: baseline; gap: 0.35em; font: 600 1.25em/1 var(--display); white-space: nowrap; }
  .target input { width: 3.1ch; field-sizing: content; min-width: 1.4ch; max-width: 6ch; border: 0; border-bottom: 2px solid var(--pour); background: none; padding: 0; font: 700 2.6em/1.05 var(--display); letter-spacing: -0.03em; user-select: text; }
  .target input::-webkit-inner-spin-button { appearance: none; }
  .sizes { display: grid; grid-template-columns: 1fr 1fr; gap: 0.45em; }
  .sizes .btn { flex-direction: column; gap: 0; padding: 0.4em; }
  small { font-weight: 400; font-size: 0.86em; opacity: 0.85; display: block; }
  .ends { display: flex; justify-content: space-between; font-size: 0.9em; }
  label { display: flex; flex-direction: column; gap: 0.35em; font-weight: 500; }
  .row { flex-direction: row; justify-content: space-between; align-items: center; }
  @media (max-width: 1000px) { .split { grid-template-columns: minmax(0, 1fr) 16em; gap: 1em; } }
</style>
