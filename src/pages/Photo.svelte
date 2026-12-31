<script lang="ts">
  import { FlipHorizontal2, Plus, RotateCw, X } from '@lucide/svelte'
  import { api, type PhotoEdit } from '../lib/api'
  import { app, Job, loaded, queue, say } from '../lib/app.svelte'
  import CropBox from '../lib/CropBox.svelte'
  import Drop from '../lib/Drop.svelte'
  import Jar from '../lib/Jar.svelte'
  import Page from '../lib/Page.svelte'
  import Row from '../lib/Row.svelte'
  import Rows from '../lib/Rows.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import { settings } from '../lib/settings.svelte'
  import Thumb from '../lib/Thumb.svelte'
  import { bench, type Photo } from '../photo/bench.svelte'
  import { draw } from '../photo/draw'
  import { ratioOf, SHAPES, type Shape } from '../video/cut.svelte'

  const PLACES = [['br', 'Bottom right'], ['bl', 'Bottom left'], ['b', 'Bottom'], ['c', 'Middle'], ['tl', 'Top left'], ['tr', 'Top right'], ['t', 'Top'], ['tile', 'All over']]
  const o = $derived(settings.photo)
  const p = $derived(bench.now)
  const jobs = $derived(queue.of('photo'))
  let drop = $state<Drop>()
  let stage = $state({ w: 0, h: 0 })
  let canvas = $state<HTMLCanvasElement>()
  /** Whether the background remover is on this PC yet. It isn't fetched until someone asks. */
  let ready = $state(true)
  const look = () => api.removerReady().then((r) => (ready = r))
  look()
  let agreed = $state(false)
  const cutting = $derived(o.back !== 'keep' && (ready || agreed))
  const fit = $derived.by(() => {
    if (!p?.pic) return { w: 0, h: 0 }
    const { w, h } = p.size, k = Math.min(stage.w / w, stage.h / h)
    return { w: w * k, h: h * k }
  })

  $effect(() => {
    if (!app.incoming.length) return
    const paths = app.incoming
    app.incoming = []
    Promise.all([api.inspect(paths), loaded]).then(([files]) => {
      const photos = files.filter((f) => f.kind === 'image')
      if (photos.length < files.length || !files.length) say('Only photos can be edited here.', true)
      if (photos.length) bench.add(photos)
    })
  })
  // Only the photo on the bench is held in memory.
  $effect(() => {
    const now = p
    for (const x of bench.all) if (x !== now && !x.wait) x.drop()
    now?.load()
  })
  $effect(() => { if (p?.pic && cutting && !p.wait && !p.trouble) p.cutOut().then(look) })
  $effect(() => {
    if (!canvas || !p?.pic || !fit.w) return
    const k = devicePixelRatio
    draw(canvas, p, Math.round(fit.w * k), Math.round(fit.h * k), { kind: cutting ? o.back : 'keep', colour: o.colour }, o.marked ? o.mark : null)
  })

  /** The same crop on every photo. A shape is fitted to each; a box drawn by hand keeps its place. */
  function everywhere() {
    for (const x of bench.all) {
      if (x === p) continue
      if (ratioOf(p!.shape)) x.setShape(p!.shape); else { x.shape = p!.shape; x.crop = p!.crop && { ...p!.crop } }
    }
    say(`The crop is on all ${bench.all.length} photos.`)
  }
  const shared = $derived((o.marked && o.mark.text.trim() !== '') || o.longest > 0 || o.back !== 'keep' || o.target !== 'same')
  function edit(x: Photo): PhotoEdit {
    const back = o.back === 'colour' ? o.colour : o.back === 'keep' ? null : o.back
    return { flip: x.flip, turn: x.turn, crop: x.crop, longest: o.longest || null, mark: o.marked && o.mark.text.trim() ? { ...o.mark } : null, back, target: o.target, quality: settings.imageQuality }
  }
  function make(which: Photo[]) {
    const changed = shared ? which : which.filter((x) => x.touched)
    if (!changed.length) return say('Turn it, crop it or choose something on the right, then save.')
    if (o.back !== 'keep' && !ready && !agreed) return say('Get the background remover first, or keep the background.')
    for (const x of changed) {
      const job = new Job('photo', x.name, { path: x.path, kind: 'image' })
      queue.add(job)
      queue.start(job, { kind: 'photo', src: x.path, edit: edit(x) }, settings.photoDir)
    }
    if (changed.length < which.length) say(`${changed.length} of ${which.length} photos have changes, so only those are saved.`)
  }
</script>

<Page title="Edit photos">
  {#snippet actions()}
    {#if bench.all.length}
      {#if bench.all.length > 1}<button class="btn bare" onclick={() => { for (const x of [...bench.all]) bench.remove(x) }}>Close all</button>{/if}
      <button class="btn" onclick={() => drop?.browse()}><Plus size={17} />Add photos</button>
    {/if}
  {/snippet}
  {#if p}
    <div class="split">
      <div class="left">
        <div class="tools">
          <button class="btn" title="Turn it a quarter to the right" onclick={() => p.rotate()}><RotateCw size={16} />Turn</button>
          <button class="btn" title="Swap left and right" onclick={() => p.mirror()}><FlipHorizontal2 size={16} />Mirror</button>
          <label>Crop<select value={p.shape} disabled={!p.pic} onchange={(e) => p.setShape(e.currentTarget.value as Shape)}>{#each Object.entries(SHAPES) as [k, name]}<option value={k}>{name}</option>{/each}</select></label>
          {#if p.crop && bench.all.length > 1}<button class="link" onclick={everywhere}>Crop them all like this</button>{/if}
        </div>
        <div class="stage" bind:clientWidth={stage.w} bind:clientHeight={stage.h}>
          <div class={['picture', { clear: cutting && o.back === 'clear' && p.alone }]} style="width:{fit.w}px;height:{fit.h}px">
            <canvas bind:this={canvas}></canvas>
            {#if p.crop && p.pic}<CropBox bind:area={p.crop} w={fit.w} h={fit.h} ratio={ratioOf(p.shape)} />{/if}
          </div>
          {#if p.wait}<div class="wait lg-thick" role="status"><Jar size={38} level={0.6} state="running" /><span class="num">{p.wait}</span></div>
          {:else if p.trouble}<div class="wait lg-thick" role="alert"><span>{p.trouble}</span></div>{/if}
        </div>
        <ol class="glide ring">
          {#each bench.all as x, i (x.id)}
            <li class={{ here: x === p }}>
              <button class="pick" title={x.name} aria-label={x.name} aria-current={x === p} onclick={() => (bench.at = i)}><Thumb path={x.path} />{#if x.touched}<i title="Changed"></i>{/if}</button>
              <button class="gone" aria-label="Close {x.name}" title="Close" onclick={() => bench.remove(x)}><X size={12} strokeWidth={2.6} /></button>
            </li>
          {/each}
        </ol>
        {#if jobs.length}
          <Rows {jobs}>{#snippet row(job)}<Row {job} label={(job.outputs[0] ?? job.name).split('.').pop() ?? ''} retry={() => queue.again(job)} />{/snippet}</Rows>
        {/if}
      </div>
      <aside>
        <label><span>Background</span>
          <select bind:value={o.back} onchange={() => { if (p) p.trouble = '' }}><option value="keep">Keep it</option><option value="clear">Take it away</option><option value="colour">Make it one colour</option><option value="blur">Blur it</option></select>
        </label>
        {#if o.back === 'colour'}<label class="row"><span>Colour</span><input type="color" bind:value={o.colour} /></label>{/if}
        {#if o.back !== 'keep' && !ready && !agreed}
          <div class="get"><p>This needs the background remover, a 44 MB download from GitHub. It's fetched once and then works offline. Your photos stay on this PC.</p><button class="btn pour" onclick={() => (agreed = true)}>Get it</button></div>
        {/if}
        <label class="row"><span>Watermark</span><input class="switch" type="checkbox" role="switch" bind:checked={o.marked} /></label>
        {#if o.marked}
          <input class="input" placeholder="Your name or website" aria-label="Watermark text" maxlength="80" bind:value={o.mark.text} />
          <label><span>Place</span><select bind:value={o.mark.place}>{#each PLACES as [v, t]}<option value={v}>{t}</option>{/each}</select></label>
          <label><span>Letter size</span><input type="range" min="2" max="25" bind:value={o.mark.size} style="--at:{((o.mark.size - 2) / 23) * 100}%" /></label>
          <label><span>Strength</span><input type="range" min="10" max="100" step="5" bind:value={o.mark.strength} style="--at:{((o.mark.strength - 10) / 90) * 100}%" /></label>
        {/if}
        <label><span>Picture size</span>
          <select bind:value={o.longest}><option value={0}>Keep it</option>{#each [3840, 2560, 1920, 1280, 1080, 800, 512] as n}<option value={n}>{n} px on the longest side</option>{/each}</select>
        </label>
        <label><span>Save as</span>
          <select bind:value={o.target}><option value="same">Same kind</option><option value="jpg">JPG</option><option value="png">PNG</option><option value="webp">WebP</option><option value="avif">AVIF</option><option value="tiff">TIFF</option></select>
        </label>
        {#if bench.all.length > 1}<p class="soft">These go on all {bench.all.length} photos. Turning, mirroring and cropping are for each one.</p>{/if}
      </aside>
    </div>
  {:else if jobs.length}
    <Rows {jobs}>{#snippet row(job)}<Row {job} label={(job.outputs[0] ?? job.name).split('.').pop() ?? ''} retry={() => queue.again(job)} />{/snippet}</Rows>
  {/if}
  <div class={['empty', { hide: bench.all.length > 0 }]}>
    <Drop bind:this={drop} set="photo" title="Drop photos to edit" hint="Crop, turn, resize, add a watermark or take the background away. One photo or a whole batch, and your originals are kept." button="Choose photos" extensions={app.about?.photos ?? ['jpg', 'png']} />
  </div>
  {#snippet foot()}
    <SaveTo bind:dir={settings.photoDir} />
    {#if p && bench.all.length > 1}<button class="btn big" onclick={() => make([p])}>Save this one</button>{/if}
    <button class="btn pour big" disabled={!p} onclick={() => make(bench.all)}>{bench.all.length > 1 ? `Save ${bench.all.length} photos` : 'Save photo'}</button>
  {/snippet}
</Page>

<style>
  .split { flex: 1; margin-bottom: calc(-1 * var(--under)); min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) 17.5em; gap: 1.2em; }
  .left { min-width: 0; min-height: 0; overflow: hidden auto; padding-bottom: var(--under); display: flex; flex-direction: column; gap: 0.6em; }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5em; padding-bottom: 3px; } .tools label { flex-direction: row; align-items: center; gap: 0.5em; margin-left: 0.4em; }
  .stage { position: relative; flex: 1 0 14em; display: grid; place-items: center; overflow: hidden; border-radius: var(--round); background: var(--sunk); box-shadow: inset 0 0 0 1px var(--line); }
  .picture { position: relative; } canvas { display: block; width: 100%; height: 100%; }
  .clear { background: repeating-conic-gradient(#fff 0 25%, #d4d4d4 0 50%) 0 0 / 18px 18px; }
  .wait { position: absolute; display: flex; align-items: center; gap: 0.8em; max-width: 90%; padding: 0.6em 1.2em; border-radius: calc(var(--round) + 4px); font-weight: 500; }
  ol { list-style: none; margin: 0; padding: 4px; display: flex; flex-wrap: wrap; gap: 0.6em; flex: none; max-height: 8.6em; overflow: auto; }
  ol::before { border-radius: calc(var(--round) * 0.7 + 2px); outline-color: var(--pour); outline-offset: 0; }
  li { position: relative; } .pick { display: block; padding: 0; border: 0; background: none; border-radius: calc(var(--round) * 0.7); } .pick :global(.thumb) { display: block; width: 52px; height: 52px; }
  .pick i { position: absolute; left: 4px; bottom: 4px; width: 9px; height: 9px; border-radius: 50%; background: var(--pour); box-shadow: 0 0 0 1.5px var(--on-pour); }
  .gone { position: absolute; z-index: 3; top: -4px; right: -4px; display: grid; place-items: center; width: 19px; height: 19px; padding: 0; border: 1px solid var(--line); border-radius: 50%; background: var(--surface); opacity: 0; }
  li:hover .gone, .gone:focus-visible, .here .gone { opacity: 1; }
  aside { display: flex; flex-direction: column; gap: 1em; overflow: auto; padding: 1.1em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); align-self: start; max-height: calc(100% - var(--under)); }
  aside > * { flex: none; }
  label { display: flex; flex-direction: column; gap: 0.35em; font-weight: 500; } .row { flex-direction: row; justify-content: space-between; align-items: center; }
  input[type='color'] { width: 3.4em; height: 2.2em; padding: 3px; border: 1px solid var(--line); border-radius: calc(var(--round) * 0.7); background: var(--surface); }
  .get { display: grid; gap: 0.8em; padding: 0.9em; border-radius: var(--round); background: var(--sunk); } .get p { text-wrap: pretty; }
  .empty { flex: 1; display: flex; min-height: 0; } .hide { display: none; }
</style>
