<script lang="ts">
  import { untrack } from 'svelte'
  import { t } from '../lang/index.svelte'
  import { Eraser, EyeOff, FlipVertical2, ScanFace, Type, Plus, Redo2, RotateCcw, RotateCw, SquareSplitHorizontal, Undo2, X, ZoomIn, ZoomOut } from '../look/icons'
  import { mb, toGet } from '../lib/addon'
  import { addons } from '../lib/addons.svelte'
  import { api, type Cut, type PhotoEdit, type Stroke } from '../lib/api'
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
  import { erasures, flick, hideAll, plain, showAll, shown, tag, type Kind } from '../photo/spots'
  import { back } from '../photo/tone'
  import { ratioOf, SHAPES, type Shape } from '../lib/crop'
  import { letter } from '../lib/keynames'
  import Seg from '../lib/Seg.svelte'
  import Way from '../lib/Way.svelte'

  const PLACES = [['br', 'Bottom right'], ['bl', 'Bottom left'], ['b', 'Bottom'], ['c', 'Centre'], ['tl', 'Top left'], ['tr', 'Top right'], ['t', 'Top'], ['tile', 'Tile']]
  const o = $derived(settings.photo)
  const p = $derived(bench.now)
  const jobs = $derived(queue.of('photo'))
  let drop = $state<Drop>()
  let stage = $state({ w: 0, h: 0 })
  let canvas = $state<HTMLCanvasElement>()
  const REMOVER: Record<Cut, string> = { standard: 'bg-remover', high: 'bg-remover-hd' }
  /** What still has to be downloaded to cut a subject out this closely. */
  const lacks = (how: Cut) => { const a = addons.of(REMOVER[how]), need = a && toGet(a, addons.all); return !need || (a.installed && !need.also.length) ? '' : mb(need.size - (a.installed ? a.size : 0)) }
  /** Whether the background remover is on this PC yet. It isn't fetched until someone asks. */
  const ready = $derived(!lacks(o.detail))
  let agreed = $state<Partial<Record<Cut, boolean>>>({})
  const cutting = $derived(o.back !== 'keep' && (ready || !!agreed[o.detail]))
  /** How large it's shown: as large as fits, times the zoom, and how far it's been moved from the middle. */
  let zoom = $state(1)
  let pan = $state({ x: 0, y: 0 })
  const whole = $derived.by(() => {
    if (!p?.pic) return { w: 0, h: 0 }
    const { w, h } = p.size, k = Math.min(stage.w / w, stage.h / h)
    return { w: w * k, h: h * k }
  })
  const fit = $derived({ w: whole.w * zoom, h: whole.h * zoom })
  const room = (v: number, size: number, stage: number) => { const r = Math.max(0, (size - stage) / 2 + 12); return size > stage ? Math.max(-r, Math.min(r, v)) : 0 }
  const shift = $derived({ x: room(pan.x, fit.w, stage.w), y: room(pan.y, fit.h, stage.h) })
  /** What's under `at`, measured from the middle of the stage, stays there. */
  function closer(k: number, at = { x: 0, y: 0 }) {
    const to = Math.min(8, Math.max(1, zoom * k)), by = to / zoom
    pan = { x: at.x - (at.x - shift.x) * by, y: at.y - (at.y - shift.y) * by }
    zoom = to
  }
  const unzoom = () => { zoom = 1; pan = { x: 0, y: 0 } }
  const id = $derived(p?.id)
  $effect(() => { void id; unzoom(); before = false; spots = '' })
  function wheel(e: WheelEvent) {
    if (!p?.pic || (!e.ctrlKey && zoom === 1)) return
    e.preventDefault()
    const r = (e.currentTarget as Element).getBoundingClientRect()
    if (e.ctrlKey) closer(e.deltaY < 0 ? 1.2 : 1 / 1.2, { x: e.clientX - r.left - r.width / 2, y: e.clientY - r.top - r.height / 2 })
    else pan = { x: shift.x - (e.shiftKey ? e.deltaY : e.deltaX), y: shift.y - (e.shiftKey ? 0 : e.deltaY) }
  }

  /** The photo as it was, for comparing. */
  let before = $state(false)
  /** Whose boxes are on the photo: each can be clicked to show what's in it again, or to hide it. */
  let spots = $state<Kind | ''>('')
  const found = $derived(spots ? p?.found[spots] : undefined)
  const hidden = $derived(new Set(p?.look.hide.map((s) => s.spot)))
  const count = $derived(found?.filter((_, i) => hidden.has(tag(spots as Kind, i))).length ?? 0)
  const finder = $derived(addons.of('privacy-blur'))
  const getting = $derived(addons.going['privacy-blur'])
  /** The face finder has to be downloaded first. */
  const lacking = $derived(spots === 'faces' && !found && addons.known && !addons.has('privacy-blur'))
  function look(kind: Kind) {
    if (spots === kind) { spots = ''; return }
    spots = kind
    brush.on = before = false
  }
  // Looked for as soon as it can be, also when the download has just finished.
  $effect(() => {
    const kind = spots
    if (!kind || !p?.pic || p.wait || p.found[kind] || lacking || (kind === 'faces' && !addons.known)) return
    const now = p
    untrack(() => void now.find(kind, brush.pixels, () => { if (p === now) spots = '' }, () => { if (p === now && !spots) look(kind) }))
  })
  const all = (on: boolean) => { const k = spots; if (p?.pic && k && found) p.put({ hide: on ? hideAll(p.look.hide, k, found, p.pic.w, p.pic.h, brush.pixels) : showAll(p.look.hide, k) }) }
  const toggle = (n: number) => { const k = spots; if (p?.pic && k && found) p.put({ hide: flick(p.look.hide, k, n, found[n], p.pic.w, p.pic.h, brush.pixels) }) }
  /** The boxes change with the setting. What was painted by hand stays as it is. */
  function style(pixels: boolean) {
    brush.pixels = pixels
    if (p && spots && count) p.put({ hide: p.look.hide.map((s) => (s.spot?.startsWith(`${spots} `) ? { ...s, pixels } : s)) })
  }
  const byHand = () => { spots = ''; brush.on = true; brush.erase = false }
  /** The brush that hides things, or erases them, and where it is. */
  let brush = $state({ on: false, erase: false, pixels: false, size: 8 })
  const eraser = $derived(addons.of('magic-eraser'))
  const fetching = $derived(addons.going['magic-eraser'])
  /** The magic eraser has to be downloaded first, or done without. */
  const blunt = $derived(brush.on && brush.erase && o.eraser === 'ai' && addons.known && !addons.has('magic-eraser'))
  function wipe() { if (brush.on && brush.erase) { brush.on = false; return } spots = ''; before = false; brush.on = brush.erase = true }
  // A stroke is worked out when it's finished, and again if the file has changed since.
  $effect(() => { const now = p; if (now?.pic && !now.wait && now.unfinished) untrack(() => void now.erase()) })
  let tip = $state<{ x: number; y: number } | null>(null)
  let frame = $state<HTMLElement>()
  let drag: { x: number; y: number; from: { x: number; y: number } } | null = null
  let stroke: Stroke | null = null
  /** Where the pointer is on the picture, as fractions of it. */
  const spot = (e: PointerEvent): [number, number] => { const r = frame!.getBoundingClientRect(); return [(e.clientX - r.left) / r.width, (e.clientY - r.top) / r.height] }
  function press(e: PointerEvent) {
    if (!p?.pic || !frame || before || (e.target as Element).closest('.wait, .spot')) return
    const painting = brush.on && e.button === 0
    // One after another: each goes by what the last one left.
    if (painting && brush.erase && (blunt || p.wait)) return
    if (!painting && (zoom === 1 || e.button > 1)) return
    e.preventDefault()
    ;(e.currentTarget as Element).setPointerCapture(e.pointerId)
    if (!painting) { drag = { x: e.clientX, y: e.clientY, from: { ...shift } }; return }
    p.hold()
    stroke = { points: [back(spot(e), p.look.flip, p.look.turn)], size: brush.size / 100, pixels: !brush.erase && brush.pixels, ...(brush.erase && { erase: o.eraser }) }
    p.put({ hide: [...p.look.hide, stroke] })
  }
  function move(e: PointerEvent) {
    if (drag) { pan = { x: drag.from.x + e.clientX - drag.x, y: drag.from.y + e.clientY - drag.y }; return }
    if (!p || !frame || !brush.on) return
    const [x, y] = spot(e)
    tip = { x, y }
    if (!stroke) return
    const at = back([x, y], p.look.flip, p.look.turn), last = stroke.points.at(-1)!, { w, h } = p.pic!, short = Math.min(w, h)
    // Closer together than this adds nothing but work.
    if (Math.hypot((at[0] - last[0]) * w, (at[1] - last[1]) * h) < (stroke.size * short) / 8) return
    stroke = { ...stroke, points: [...stroke.points, at] }
    p.put({ hide: [...p.look.hide.slice(0, -1), stroke] })
  }
  function lift() { drag = null; if (stroke) { stroke = null; p?.release(); void p?.erase() } }

  function keys(e: KeyboardEvent) {
    const on = e.target as Element
    if (!p || e.altKey || on.closest('input:not([type=checkbox], [type=range], [type=radio]), textarea, dialog')) return
    const key = letter(e).toLowerCase()
    if (e.ctrlKey) {
      if (key === 'z') { e.preventDefault(); if (e.shiftKey) p.redo(); else p.undo() }
      if (key === 'y') { e.preventDefault(); p.redo() }
      return
    }
    if (key === ' ' && !on.closest('button, select, [type=checkbox]')) { e.preventDefault(); before = true }
    if (on.closest('select')) return
    if (key === '+' || key === '=') closer(1.4)
    else if (key === '-') closer(1 / 1.4)
    else if (key === '0') unzoom()
    else if (key === 'b') { if (brush.on && !brush.erase) brush.on = false; else byHand() }
    else if (key === 'e') wipe()
    else if (key === 'escape') { if (brush.on) brush.on = false; else spots = '' }
  }
  const LIGHT = [['exposure', 'Exposure', 3, 0.1], ['brightness', 'Brightness', 100, 1], ['contrast', 'Contrast', 100, 1]] as const
  const signed = (v: number) => `${v > 0 ? '+' : v < 0 ? '−' : ''}${Math.abs(v)}`
  /** How many pixels the crop keeps, and how many are saved. */
  const pixels = $derived.by(() => {
    if (!p?.pic) return ''
    const { w, h } = p.size, c = p.crop ?? { x: 0, y: 0, w: 1, h: 1 }, a = Math.round(c.w * w), b = Math.round(c.h * h), k = o.larger || (o.longest ? Math.min(1, o.longest / Math.max(a, b)) : 1)
    return [1, k].slice(k === 1 ? 1 : 0).map((k) => `${Math.round(a * k)} × ${Math.round(b * k)} px`).join(' → ')
  })
  let better = $state<Way>()
  /** What the list of sizes says: "ai2" is twice as large with the AI, and a number is the longest side. */
  const sized = $derived(o.larger ? `${o.how}${o.larger}` : String(o.longest))
  async function resize(el: HTMLSelectElement) {
    const [, how, n] = /^(ai|basic)?(\d+)$/.exec(el.value)!
    if (!how) Object.assign(o, { larger: 0, longest: +n })
    else { const got = how === 'ai' ? await better!.way('upscaler') : 'basic'; if (got) Object.assign(o, { larger: +n, how: got }) }
    el.value = sized
  }
  /** A JPG can't be see-through, so it's saved as something that can. */
  const asPng = $derived(!!p && o.back === 'clear' && (o.target === 'jpg' || (o.target === 'same' && !/\.(png|webp|avif|tiff?|gif|svg|ico)$/i.test(p.path))))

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
  $effect(() => {
    const now = p
    const how = o.detail
    if (!now?.pic || (now.alone && now.how === how) || !cutting || now.wait || now.trouble) return
    void now.cutOut(how).then(async () => {
      await addons.refresh()
      // Without the download there's nothing to try again yet, so the offer comes back.
      if (now.trouble && lacks(how)) { agreed[how] = false; if (now.trouble === 'Cancelled') now.trouble = '' }
    })
  })
  $effect(() => {
    if (!canvas || !p?.pic || !fit.w) return
    // Past a point, a closer look only needs the same pixels drawn larger.
    const k = Math.min(devicePixelRatio * zoom, Math.max(devicePixelRatio, 2400 / Math.max(whole.w, whole.h)))
    draw(canvas, p, Math.round(whole.w * k), Math.round(whole.h * k), { kind: cutting ? o.back : 'keep', colour: o.colour }, o.marked ? o.mark : null, before)
  })

  /** The same crop on every photo. A shape is fitted to each; a box drawn by hand keeps its place. */
  function everywhere() {
    for (const x of bench.all) {
      if (x === p) continue
      if (ratioOf(p!.look.shape)) x.setShape(p!.look.shape); else x.put({ shape: p!.look.shape, crop: p!.crop })
    }
    say(`Crop applied to all ${bench.all.length} photos.`)
  }
  const shared = $derived((o.marked && o.mark.text.trim() !== '') || o.longest > 0 || o.larger > 0 || o.back !== 'keep' || o.target !== 'same')
  function edit(x: Photo): PhotoEdit {
    const back = o.back === 'colour' ? o.colour : o.back === 'keep' ? null : o.back
    const { shape: _, hide, ...look } = x.look
    return { ...look, hide: plain(hide), longest: (!o.larger && o.longest) || null, enlarge: o.larger ? { times: o.larger as 2 | 4, how: o.how } : null, mark: o.marked && o.mark.text.trim() ? { ...o.mark } : null, back, detail: o.detail, target: o.target, quality: settings.imageQuality }
  }
  async function make(which: Photo[]) {
    const changed = shared ? which : which.filter((x) => x.touched)
    if (!changed.length) return say('Nothing to save yet. Rotate, crop or change a setting first.')
    if (o.back !== 'keep' && !cutting) return say('Download the background remover first, or set Background to Original.')
    // The add-on may have been removed since it was chosen. Nothing's downloaded without asking.
    if (changed.some((x) => erasures(x.look.hide).some((s) => s.erase === 'ai'))) { await addons.refresh(); if (!addons.has('magic-eraser')) return say('Download the magic eraser first, or undo what it erased.') }
    if (o.larger && o.how === 'ai') { const how = await better!.way('upscaler'); if (!how) return; o.how = how }
    for (const x of changed) {
      const job = new Job('photo', x.name, { path: x.path, kind: 'image' })
      queue.add(job)
      queue.start(job, { kind: 'photo', src: x.path, edit: edit(x) }, settings.photoDir)
    }
    if (changed.length < which.length) say(`Saving ${changed.length} of ${which.length} photos. The others have no changes.`)
  }
</script>

<svelte:window onkeydown={keys} onkeyup={(e) => { if (e.key === ' ') before = false }} onblur={() => (before = false)} />

<Page wide title="Edit photos">
  {#snippet actions()}
    {#if p}
      <button class="btn bare icon" aria-label="Undo" title="Undo (Ctrl+Z)" disabled={!p.canUndo} onclick={() => p.undo()}><Undo2 size={18} /></button>
      <button class="btn bare icon" aria-label="Redo" title="Redo (Ctrl+Y)" disabled={!p.canRedo} onclick={() => p.redo()}><Redo2 size={18} /></button>
      {#if bench.all.length > 1}<button class="btn bare" onclick={() => { for (const x of [...bench.all]) bench.remove(x) }}>Close all</button>{/if}
      <button class="btn" onclick={() => drop?.browse()}><Plus size={17} />Add photos</button>
    {/if}
  {/snippet}
  {#if p}
    <div class="split">
      <div class="left">
        <div class="tools">
          <button class="btn" title="Rotate 90° clockwise" onclick={() => p.rotate()}><RotateCw size={16} />Rotate</button>
          <button class="btn" title="Flip horizontally" onclick={() => p.mirror()}><FlipVertical2 size={16} />Flip</button>
          <label>Crop<select value={p.look.shape} disabled={!p.pic} onchange={(e) => p.setShape(e.currentTarget.value as Shape)}>{#each Object.entries(SHAPES) as [k, name]}<option value={k}>{t(name)}</option>{/each}</select></label>
          {#if p.crop && bench.all.length > 1}<button class="link" onclick={everywhere}>Apply crop to all</button>{/if}
          <button class="btn" title="Brush over faces, names or numbers to hide them (B)" aria-pressed={brush.on && !brush.erase} disabled={!p.pic} onclick={() => { if (brush.on && !brush.erase) brush.on = false; else byHand() }}><EyeOff size={16} />Privacy brush</button>
          <button class="btn" title="Brush over something to take it out of the photo (E)" aria-pressed={brush.on && brush.erase} disabled={!p.pic} onclick={wipe}><Eraser size={16} />Erase</button>
          <button class="btn" title="Find faces and hide them" aria-pressed={spots === 'faces'} disabled={!p.pic} onclick={() => look('faces')}><ScanFace size={16} />Blur faces</button>
          <button class="btn" title="Find text and hide it" aria-pressed={spots === 'text'} disabled={!p.pic} onclick={() => look('text')}><Type size={16} />Blur text</button>
          <button class="btn" title="Show the photo as it was. You can also hold Space." aria-pressed={before} disabled={!p.pic} onclick={() => (before = !before)}><SquareSplitHorizontal size={16} />Before / after</button>
          <button class="btn" title="Undo everything you’ve done to this photo" disabled={!p.touched} onclick={() => p.reset()}><RotateCcw size={16} />Reset</button>
          <div class="see"><span class="num soft">{pixels}</span>
            <button class="btn bare icon" aria-label="Zoom out" title="Zoom out (−)" disabled={zoom === 1} onclick={() => closer(1 / 1.4)}><ZoomOut size={17} /></button>
            {#if zoom > 1}<button class="link num" title="Fit to window (0)" onclick={unzoom}>{Math.round(zoom * 100)}%</button>{/if}
            <button class="btn bare icon" aria-label="Zoom in" title="Zoom in (+ or Ctrl+scroll)" disabled={!p.pic || zoom >= 8} onclick={() => closer(1.4)}><ZoomIn size={17} /></button></div>
        </div>
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class={['stage', { zoomed: zoom > 1, brushing: brush.on && !before && !blunt }]} bind:clientWidth={stage.w} bind:clientHeight={stage.h} onwheel={wheel} onpointerdown={press} onpointermove={move} onpointerup={lift} onpointercancel={lift} onpointerleave={() => (tip = null)}>
          <div class={['picture', { clear: cutting && o.back === 'clear' && p.alone && !before }]} bind:this={frame} style="width:{fit.w}px;height:{fit.h}px;translate:{shift.x}px {shift.y}px">
            <canvas bind:this={canvas}></canvas>
            {#if p.crop && p.pic && !before}<div class={{ idle: brush.on }}><CropBox bind:area={p.crop} w={fit.w} h={fit.h} ratio={ratioOf(p.look.shape)} begin={() => p.hold()} end={() => p.release()} /></div>{/if}
            {#if found && !before}{#each found as a, i (i)}
              {const at = $derived(shown(a, p.look.flip, p.look.turn))}
              {const on = $derived(hidden.has(tag(spots as Kind, i)))}
              <button class={['spot', { on }]} aria-pressed={on} aria-label={spots === 'faces' ? `Face ${i + 1}` : `Text ${i + 1}`} title={on ? 'Hidden. Click to show it again.' : 'Click to hide this'} onclick={() => toggle(i)} style="left:{at.x * 100}%;top:{at.y * 100}%;width:{at.w * 100}%;height:{at.h * 100}%"></button>
            {/each}{/if}
            {#if brush.on && tip && !before && !blunt}<i class="tip" style="left:{tip.x * 100}%;top:{tip.y * 100}%;width:{(brush.size / 100) * Math.min(fit.w, fit.h)}px"></i>{/if}
          </div>
          {#if before}<b class="then">Before</b>{/if}
          {#if p.wait}<div class="wait lg-thick" role="status"><Jar size={38} level={0.6} state="running" /><span class="num">{t(p.wait)}</span>{#if p.stops}<button class="btn" onclick={() => p.stop()}>Cancel</button>{/if}</div>
          {:else if p.trouble}<div class="wait lg-thick" role="alert"><span>{t(p.trouble)}</span>{#if cutting && p.pic}<button class="btn" onclick={() => (p.trouble = '')}>Try again</button>{/if}</div>{/if}
        </div>
        <ol class="glide ring">
          {#each bench.all as x, i (x.id)}
            <li class={{ here: x === p }}>
              <button class="pick" title={x.name} aria-label={x.name} aria-current={x === p ? 'true' : undefined} onclick={() => (bench.at = i)}><Thumb path={x.path} />{#if x.touched}<i title="Edited"></i>{/if}</button>
              <button class="gone" aria-label="Close {x.name}" title="Close" onclick={() => bench.remove(x)}><X size={12} strokeWidth={2.6} /></button>
            </li>
          {/each}
        </ol>
        {#if jobs.length}
          {@render made()}
          <Rows {jobs}>{#snippet row(job)}<Row {job} label={(job.outputs[0] ?? job.name).split('.').pop() ?? ''} retry={() => queue.again(job)} />{/snippet}</Rows>
        {/if}
      </div>
      <aside class="card">
        {#if blunt}
          <div class="get"><p>This needs the magic eraser, a one-time {eraser ? mb(toGet(eraser, addons.all).size) : ''} download. After that it works offline. Your photos stay on this PC.</p>
            {#if fetching}<button class="btn" onclick={() => addons.cancel(eraser!)}>Cancel</button><small class="soft" role="status">{t(fetching.text)}</small>{:else}<button class="btn pour" onclick={() => eraser && addons.install(eraser)}>Download</button><button class="btn" onclick={() => (o.eraser = 'basic')}>Use basic method</button>{/if}</div>
        {:else if brush.on && brush.erase}
          <div class="knobs"><Seg label="Method" bind:value={o.eraser} options={[['ai', 'AI model'], ['basic', 'Basic']]} />
            <label><span>Brush size</span><input type="range" min="2" max="30" bind:value={brush.size} style="--at:{((brush.size - 2) / 28) * 100}%" /></label>
            <p class="soft">{o.eraser === 'ai' ? 'Brush over the whole thing, and its shadow. The AI model draws what could be behind it.' : 'Brush over something small. The basic method blends in the colours around it.'}</p></div>
        {:else if brush.on}
          <div class="knobs"><Seg label="Privacy brush" bind:value={() => (brush.pixels ? 'pixels' : 'blur'), (v) => (brush.pixels = v === 'pixels')} options={[['blur', 'Blur'], ['pixels', 'Pixelate']]} />
            <label><span>Brush size</span><input type="range" min="2" max="30" bind:value={brush.size} style="--at:{((brush.size - 2) / 28) * 100}%" /></label>
            <p class="soft">Brush over what nobody should see. It can’t be brought back from the saved photo.</p></div>
        {/if}
        {#if lacking}
          <div class="get"><p>This needs the face finder, a one-time {finder ? mb(toGet(finder, addons.all).size) : ''} download from GitHub. After that it works offline. Your photos stay on this PC.</p>
            {#if getting}<button class="btn" onclick={() => addons.cancel(finder!)}>Cancel</button><small class="soft" role="status">{t(getting.text)}</small>{:else}<button class="btn pour" onclick={() => finder && addons.install(finder)}>Download</button><button class="btn" onclick={byHand}>Use the privacy brush</button>{/if}</div>
        {:else if found}
          <div class="knobs"><Seg label={spots === 'faces' ? 'Blur faces' : 'Blur text'} bind:value={() => (brush.pixels ? 'pixels' : 'blur'), (v) => style(v === 'pixels')} options={[['blur', 'Blur'], ['pixels', 'Pixelate']]} />
            {#if found.length}
              <div class="count"><b>{count} of {found.length} hidden</b>{#if count < found.length}<button class="link" onclick={() => all(true)}>Hide all</button>{/if}{#if count}<button class="link" onclick={() => all(false)}>Show all</button>{/if}</div>
              <p class="soft">Click a box on the photo to hide or show it. Look it over before you share it: some may have been missed.</p>
            {:else}<p class="soft">{spots === 'faces' ? 'No faces were found.' : 'No text was found.'}</p>{/if}
            <button class="btn" onclick={byHand}><EyeOff size={16} />Privacy brush</button></div>
        {/if}
        {#each LIGHT as [key, name, most, step]}
          <label><span>{t(name)} <b class="num">{signed(p.look[key])}</b></span><input type="range" min={-most} max={most} {step} value={p.look[key]} disabled={!p.pic} onpointerdown={() => p.hold()} oninput={(e) => { p.hold(); p.put({ [key]: +e.currentTarget.value }) }} onchange={() => p.release()} ondblclick={() => p.put({ [key]: 0 })} style="--at:{((p.look[key] + most) / most / 2) * 100}%" /></label>
        {/each}
        <label><span>Background</span>
          <select bind:value={o.back} onchange={() => { if (p) p.trouble = '' }}><option value="keep">Original</option><option value="clear">Remove</option><option value="colour">Solid colour</option><option value="blur">Blur</option></select>
        </label>
        {#if o.back === 'colour'}<label class="row"><span>Colour</span><input type="color" bind:value={o.colour} /></label>{/if}
        {#if o.back !== 'keep'}
          <label title="High detail keeps finer edges, such as hair and fur, and takes a little longer."><span>Quality</span>
            <select bind:value={o.detail} onchange={() => { if (p) p.trouble = '' }}>{#each ['standard', 'high'] as const as how}<option value={how}>{how === 'high' ? 'High detail' : 'Standard'}{lacks(how) ? ` (${lacks(how)})` : ''}</option>{/each}</select>
          </label>
          {#if !cutting}
            <div class="get"><p>{o.detail === 'high' ? `This needs the high-detail background remover, a one-time ${lacks('high')} download. After that it works offline. Your photos stay on this PC.` : 'This needs the background remover, a one-time 44 MB download from GitHub. After that it works offline. Your photos stay on this PC.'}</p><button class="btn pour" onclick={() => (agreed[o.detail] = true)}>Download</button></div>
          {/if}
        {/if}
        <label class="row"><span>Watermark</span><input class="switch" type="checkbox" role="switch" bind:checked={o.marked} /></label>
        {#if o.marked}
          <input class="input" placeholder="Your name or website" aria-label="Watermark text" maxlength="80" bind:value={o.mark.text} />
          <label><span>Position</span><select bind:value={o.mark.place}>{#each PLACES as [v, name]}<option value={v}>{t(name)}</option>{/each}</select></label>
          <label><span>Text size</span><input type="range" min="2" max="25" bind:value={o.mark.size} style="--at:{((o.mark.size - 2) / 23) * 100}%" /></label>
          <label><span>Opacity</span><input type="range" min="10" max="100" step="5" bind:value={o.mark.strength} style="--at:{((o.mark.strength - 10) / 90) * 100}%" /></label>
        {/if}
        <label><span>Resize (longest side)</span>
          <select value={sized} onchange={(e) => void resize(e.currentTarget)}><option value="0">Original size</option>{#each [3840, 2560, 1920, 1280, 1080, 800, 512] as n}<option value={String(n)}>{n} px</option>{/each}
            {#each ['ai', 'basic'] as how}{#each [2, 4] as n}<option value="{how}{n}">{how === 'ai' ? `Upscale ${n}× (AI)` : `Upscale ${n}× (basic)`}</option>{/each}{/each}</select>
        </label>
        {#if o.larger && o.how === 'ai'}<p class="soft">AI draws fine detail that wasn’t in the photo, so faces and text may look a little different. It works on photos of up to 13 megapixels.</p>{/if}
        <label><span>Format</span>
          <select bind:value={o.target}><option value="same">Same as original</option><option value="jpg">JPG</option><option value="png">PNG</option><option value="webp">WebP</option><option value="avif">AVIF</option><option value="tiff">TIFF</option></select>
          {#if asPng}<small class="png">PNG (required for transparency)</small>{/if}
        </label>
        {#if bench.all.length > 1}<p class="soft">These settings apply to all {bench.all.length} photos. Everything you do to the photo itself changes one at a time.</p>{/if}
      </aside>
    </div>
  {:else if jobs.length}
    {@render made()}
    <Rows {jobs}>{#snippet row(job)}<Row {job} label={(job.outputs[0] ?? job.name).split('.').pop() ?? ''} retry={() => queue.again(job)} />{/snippet}</Rows>
  {/if}
  <div class={['empty', { hide: bench.all.length > 0 }]}>
    <Drop bind:this={drop} set="photo" title="Drop photos to edit" hint="Crop, rotate, resize, add a watermark or remove the background. One photo or a whole batch. Your originals are kept." button="Choose photos" extensions={app.about?.photos ?? ['jpg', 'png']} />
  </div>
  {#snippet foot()}
    <SaveTo bind:dir={settings.photoDir} />
    {#if p && bench.all.length > 1}<button class="btn big" onclick={() => make([p])}>Save this photo</button>{/if}
    <button class="btn pour big" disabled={!p} onclick={() => make(bench.all)}>{bench.all.length > 1 ? `Save ${bench.all.length} photos` : 'Save photo'}</button>
  {/snippet}
</Page>

<Way bind:this={better} />

{#snippet made()}<div class="made"><h2>Saved photos</h2><button class="btn bare" onclick={() => queue.clear('photo')}>Clear list</button></div>{/snippet}

<style>
  .split { flex: 1; margin-bottom: calc(-1 * var(--under)); min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) 17.5em; gap: 1.2em; }
  .left { min-width: 0; min-height: 0; overflow: hidden auto; padding-bottom: var(--under); display: flex; flex-direction: column; gap: 0.6em; }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5em; padding-bottom: 3px; } .tools .btn:not(.icon) { padding-inline: 0.8em; } .tools label { flex-direction: row; align-items: center; gap: 0.5em; margin-inline-start: 0.4em; }
  .stage { position: relative; flex: 1 0 14em; display: grid; grid-template: 100% / 100%; place-items: center; overflow: hidden; border-radius: var(--round); background: var(--sunk); box-shadow: inset 0 0 0 1px var(--line); }
  .zoomed { cursor: grab; } .zoomed:active { cursor: grabbing; } .brushing, .brushing:active { cursor: none; touch-action: none; } .idle { pointer-events: none; }
  .spot { position: absolute; z-index: 1; padding: 0; border: 0; border-radius: 4px; background: none; outline: 2px dashed #fff; outline-offset: 0; box-shadow: 0 0 0 3px #0008, inset 0 0 0 1px #0006; transition: scale 0.18s var(--spring), background 0.1s; }
  .spot.on { outline: 2px solid var(--pour); } .spot:hover { background: #fff3; } .spot:active { scale: 0.94; transition-duration: 0.04s; } .spot:focus-visible { outline: 3px solid var(--pour); background: #fff3; } .brushing .spot { pointer-events: none; }
  .tip { position: absolute; z-index: 2; aspect-ratio: 1; translate: -50% -50%; border-radius: 50%; border: 1.5px solid #fff; box-shadow: 0 0 0 1.5px #000a, inset 0 0 0 1px #0006; pointer-events: none; }
  .then { position: absolute; top: 0.7em; inset-inline-start: 0.7em; padding: 0.2em 0.8em; border-radius: 99px; background: #000b; color: #fff; font-weight: 600; pointer-events: none; }
  .see { display: flex; align-items: center; gap: 0.3em; margin-inline-start: auto; } .see .soft { margin-inline-end: 0.4em; }
  .made { display: flex; align-items: center; padding-top: 0.4em; } .made h2 { flex: 1; }
  .knobs { display: grid; gap: 0.9em; padding: 0.9em; border-radius: var(--round); background: var(--sunk); } .knobs :global(.seg) { background: var(--surface); }
  .count { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0.3em 0.9em; } .count b { flex: 1 0 auto; }
  .png { align-self: start; padding: 0.15em 0.7em; border-radius: 99px; background: color-mix(in oklch, var(--pour) 22%, var(--surface)); font-weight: 600; }
  .picture { position: relative; } canvas { display: block; width: 100%; height: 100%; }
  .clear { background: repeating-conic-gradient(#fff 0 25%, #d4d4d4 0 50%) 0 0 / 18px 18px; }
  .wait { position: absolute; display: flex; align-items: center; gap: 0.8em; max-width: 90%; padding: 0.6em 1.2em; border-radius: calc(var(--round) + 4px); font-weight: 500; }
  ol { list-style: none; margin: 0; padding: 4px; display: flex; flex-wrap: wrap; gap: 0.6em; flex: none; max-height: 8.6em; overflow: auto; }
  ol::before { border-radius: calc(var(--round) * 0.7 + 2px); outline-color: var(--pour-line); outline-offset: 0; }
  li { position: relative; } .pick { display: block; padding: 0; border: 0; background: none; border-radius: calc(var(--round) * 0.7); } .pick :global(.thumb) { display: block; width: 52px; height: 52px; }
  .pick i { position: absolute; inset-inline-start: 4px; bottom: 4px; width: 9px; height: 9px; border-radius: 50%; background: var(--pour); box-shadow: 0 0 0 1.5px var(--on-pour); }
  .gone { position: absolute; z-index: 3; top: -4px; inset-inline-end: -4px; display: grid; place-items: center; width: 19px; height: 19px; padding: 0; border: 1px solid var(--line); border-radius: 50%; background: var(--surface); opacity: 0; }
  li:hover .gone, .gone:focus-visible, .here .gone { opacity: 1; }
  aside { display: flex; flex-direction: column; gap: 1em; overflow: auto; padding: 1.1em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); align-self: start; max-height: calc(100% - var(--under)); }
  aside > * { flex: none; }
  label { display: flex; flex-direction: column; gap: 0.35em; font-weight: 500; } .row { flex-direction: row; justify-content: space-between; align-items: center; }
  input[type='color'] { width: 3.4em; height: 2.2em; padding: 3px; border: 1px solid var(--line); border-radius: calc(var(--round) * 0.7); background: var(--surface); }
  .get { display: grid; gap: 0.8em; padding: 0.9em; border-radius: var(--round); background: var(--sunk); } .get p { text-wrap: pretty; }
  .empty { flex: 1; display: flex; min-height: 0; } .hide { display: none; }
</style>
