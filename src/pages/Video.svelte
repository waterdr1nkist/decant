<script lang="ts">
  import { ArrowLeft, ArrowRight, Minimize2, Pause, Play, Plus, X } from '@lucide/svelte'
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { api, parseTime, precise } from '../lib/api'
  import { app, Job, queue, say } from '../lib/app.svelte'
  import Drop from '../lib/Drop.svelte'
  import Page from '../lib/Page.svelte'
  import Row from '../lib/Row.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import { settings } from '../lib/settings.svelte'
  import { cut, SHAPES, type Shape } from '../video/cut.svelte'

  const clip = $derived(cut.clip)
  const jobs = $derived(queue.of('video'))
  const total = $derived(cut.clips.reduce((a, c) => a + c.length, 0))
  const label = $derived(cut.clips.length > 1 ? `Join ${cut.clips.length} clips` : 'Save video')
  const untouched = $derived(cut.clips.length === 1 && !clip!.crop && clip!.length > clip!.info.duration - 0.05)
  let drop = $state<Drop>()
  let video = $state<HTMLVideoElement>()
  let now = $state(0)
  let playing = $state(false)
  let src = $state('')
  let still = $state('')
  let stage = $state({ w: 0, h: 0 })
  /** The picture's size on screen, fitted inside the stage. */
  const fit = $derived.by(() => {
    if (!clip) return { w: 0, h: 0 }
    const k = Math.min(stage.w / clip.info.width, stage.h / clip.info.height)
    return { w: clip.info.width * k, h: clip.info.height * k }
  })

  $effect(() => {
    if (!app.incoming.length) return
    const paths = app.incoming
    app.incoming = []
    const slow = setTimeout(() => say('Opening it…'), 500)
    api.inspect(paths).then((files) => {
      const videos = files.filter((f) => f.kind === 'video')
      if (videos.length < files.length || !files.length) say('Only videos can be edited here.', true)
      return cut.add(videos)
    }).then(() => { if (app.toast?.text === 'Opening it…') app.toast = null }).finally(() => clearTimeout(slow))
  })
  // Load a clip when it's chosen. The window may only play files it has been handed.
  $effect(() => {
    const c = clip
    src = still = ''
    playing = false
    now = c?.start ?? 0
    if (c) api.allowPreview(c.path).then(() => { if (cut.clip === c) src = convertFileSrc(c.path) })
  })
  $effect(() => {
    if (!clip || clip.plays) return
    const c = clip, t = now
    const wait = setTimeout(() => api.videoFrame(c.path, Math.min(t, c.info.duration - 0.1)).then((b) => {
      if (cut.clip !== c) return
      URL.revokeObjectURL(still)
      still = URL.createObjectURL(new Blob([b], { type: 'image/jpeg' }))
    }, () => {}), 120)
    return () => clearTimeout(wait)
  })
  // Runs while playing, so the marker glides and playback stops exactly at the end mark.
  $effect(() => {
    if (!playing || !clip) return
    const c = clip
    let id = requestAnimationFrame(function tick() {
      if (!video) return
      now = video.currentTime
      if (now >= c.end) { video.pause(); seek(c.end) } else id = requestAnimationFrame(tick)
    })
    return () => cancelAnimationFrame(id)
  })

  function seek(t: number) {
    now = Math.min(Math.max(0, t), clip!.info.duration)
    if (video && clip!.plays) video.currentTime = now
  }
  function toggle() {
    if (!video || !clip?.plays) return
    if (!video.paused) return video.pause()
    if (now >= clip.end - 0.05 || now < clip.start) seek(clip.start)
    video.play().catch(() => {})
  }

  // --- the timeline
  let bar = $state<HTMLElement>()
  let held: 'start' | 'end' | 'now' | null = null
  const share = (t: number) => (t / clip!.info.duration) * 100
  function hold(e: PointerEvent, what: typeof held) {
    if (e.button) return
    e.stopPropagation()
    held = what
    video?.pause()
    bar!.setPointerCapture(e.pointerId)
    drag(e)
  }
  function drag(e: PointerEvent) {
    if (!held || !clip) return
    const r = bar!.getBoundingClientRect()
    const t = ((e.clientX - r.left) / r.width) * clip.info.duration
    if (held === 'start') { clip.setStart(t); seek(clip.start) }
    else if (held === 'end') { clip.setEnd(t); seek(clip.end) }
    else seek(t)
  }
  function nudge(e: KeyboardEvent, what: 'start' | 'end') {
    const by = { ArrowLeft: -0.1, ArrowRight: 0.1, PageDown: -1, PageUp: 1 }[e.key]
    if (!by || !clip) return
    e.preventDefault()
    e.stopPropagation()
    if (what === 'start') clip.setStart(clip.start + by); else clip.setEnd(clip.end + by)
    seek(clip[what])
  }
  function type(e: Event, what: 'start' | 'end') {
    const el = e.currentTarget as HTMLInputElement, t = parseTime(el.value)
    if (t !== null) { if (what === 'start') clip!.setStart(t); else clip!.setEnd(t); seek(clip![what]) }
    el.value = precise(clip![what])
  }

  // --- the crop box
  let grab: { x: number; y: number; dx: number; dy: number; from: { x: number; y: number; w: number; h: number } } | null = null
  function take(e: PointerEvent, dx: number, dy: number) {
    if (e.button) return
    e.stopPropagation()
    ;(e.currentTarget as Element).setPointerCapture(e.pointerId)
    grab = { x: e.clientX, y: e.clientY, dx, dy, from: { ...clip!.crop! } }
  }
  function pull(e: PointerEvent) {
    if (!grab || !clip?.crop) return
    e.stopPropagation()
    const { from: f, dx, dy } = grab
    const mx = (e.clientX - grab.x) / fit.w, my = (e.clientY - grab.y) / fit.h
    const hold = (v: number, a: number, b: number) => Math.min(Math.max(v, a), Math.max(a, b))
    if (!dx) { clip.crop = { ...f, x: hold(f.x + mx, 0, 1 - f.w), y: hold(f.y + my, 0, 1 - f.h) }; return }
    // Pulling a corner keeps the opposite one where it is.
    const roomW = dx > 0 ? 1 - f.x : f.x + f.w, roomH = dy > 0 ? 1 - f.y : f.y + f.h
    let w = hold(f.w + mx * dx, 0.08, roomW), h = hold(f.h + my * dy, 0.08, roomH)
    if (clip.ratio) {
      const k = (clip.ratio * clip.info.height) / clip.info.width
      w = Math.min(Math.max(w, h * k), roomW, roomH * k)
      h = w / k
    }
    clip.crop = { x: dx > 0 ? f.x : f.x + f.w - w, y: dy > 0 ? f.y : f.y + f.h - h, w, h }
  }
  function shift(e: KeyboardEvent) {
    const d = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key]
    const c = clip?.crop
    if (!d || !c) return
    e.preventDefault()
    clip!.crop = { ...c, x: Math.min(Math.max(0, c.x + d[0] * 0.01), 1 - c.w), y: Math.min(Math.max(0, c.y + d[1] * 0.01), 1 - c.h) }
  }

  function make() {
    if (untouched) return say('Drag the ends of the strip to trim it, or choose a crop, then save.')
    video?.pause()
    const first = cut.clips[0].name.replace(/\.[^.]+$/, '')
    const job = new Job('video', cut.clips.length > 1 ? `${first} and ${cut.clips.length - 1} more` : first, { duration: total })
    queue.add(job)
    queue.start(job, { kind: 'video', gpu: settings.compress.gpu && !!app.about?.gpu,
      clips: cut.clips.map((c) => ({ src: c.path, start: c.start, end: c.end, crop: c.crop })) }, settings.videoDir)
  }
  function shrink(job: Job) { app.view = settings.last = 'compress'; app.incoming = [...job.outputs] }
  function keys(e: KeyboardEvent) {
    if (!clip || e.ctrlKey || e.altKey || (e.target as Element).closest('input, select, button, dialog')) return
    if (e.key === ' ') { e.preventDefault(); toggle() }
    if (e.key === 'i') clip.setStart(now)
    if (e.key === 'o') clip.setEnd(now)
  }
  const CORNERS = [[-1, -1, 'nwse'], [1, -1, 'nesw'], [-1, 1, 'nesw'], [1, 1, 'nwse']] as const
</script>

<svelte:window onkeydown={keys} />

<Page title="Edit video">
  {#snippet actions()}
    {#if cut.clips.length}<button class="btn" onclick={() => drop?.browse()}><Plus size={17} />Add a clip</button>{/if}
  {/snippet}
  {#if clip}
    <div class="stage" bind:clientWidth={stage.w} bind:clientHeight={stage.h}>
      <div class="picture" style="width:{fit.w}px;height:{fit.h}px">
        {#if !clip.plays}
          {#if still}<img src={still} alt="" draggable="false" />{/if}
        {:else if src}
          <!-- svelte-ignore a11y_media_has_caption -->
          <video bind:this={video} {src} preload="auto" onclick={toggle} onplay={() => (playing = true)} onpause={() => (playing = false)}
            onloadedmetadata={() => { if (video!.videoWidth) seek(clip!.start); else clip!.plays = false }} onerror={() => (clip!.plays = false)}></video>
        {/if}
        {#if clip.crop}
          {const c = $derived(clip.crop)}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
          <div class="crop" style="left:{c.x * 100}%;top:{c.y * 100}%;width:{c.w * 100}%;height:{c.h * 100}%" role="group" aria-label="Part to keep. Move it with the arrow keys." tabindex="0"
            onpointerdown={(e) => take(e, 0, 0)} onpointermove={pull} onpointerup={() => (grab = null)} onkeydown={shift}>
            {#each CORNERS as [dx, dy, cursor]}
              <i role="presentation" style="{dx < 0 ? 'left' : 'right'}:-2px;{dy < 0 ? 'top' : 'bottom'}:-2px;cursor:{cursor}-resize" onpointerdown={(e) => take(e, dx, dy)} onpointermove={pull} onpointerup={() => (grab = null)}></i>
            {/each}
          </div>
        {/if}
      </div>
    </div>
    <div class="controls">
      <button class="btn icon" aria-label={playing ? 'Pause' : 'Play'} title={clip.plays ? 'Play (Space)' : "This kind of video can't play here, but it can be cut"} disabled={!clip.plays} onclick={toggle}>{#if playing}<Pause size={17} />{:else}<Play size={17} />{/if}</button>
      <span class="num at">{precise(now)}</span>
      <label>Start<input class="input num" value={precise(clip.start)} title="Press I to start at the marker" onchange={(e) => type(e, 'start')} /></label>
      <label>End<input class="input num" value={precise(clip.end)} title="Press O to end at the marker" onchange={(e) => type(e, 'end')} /></label>
      <label class="shape">Crop<select value={clip.shape} onchange={(e) => clip!.setShape(e.currentTarget.value as Shape)}>{#each Object.entries(SHAPES) as [k, name]}<option value={k}>{name}</option>{/each}</select></label>
    </div>
    <div class="line" bind:this={bar} role="presentation" onpointerdown={(e) => hold(e, 'now')} onpointermove={drag} onpointerup={() => (held = null)} onpointercancel={() => (held = null)}>
      {#if clip.strip}<img src={clip.strip} alt="" draggable="false" />{/if}
      <div class="off" style="left:0;width:{share(clip.start)}%"></div>
      <div class="off" style="right:0;width:{100 - share(clip.end)}%"></div>
      <div class="keep" style="left:{share(clip.start)}%;right:{100 - share(clip.end)}%"></div>
      <div class="now" style="left:{share(now)}%"></div>
      {#each ['start', 'end'] as const as what}
        <div class="handle {what}" style="left:{share(clip[what])}%" role="slider" tabindex="0" aria-label={what === 'start' ? 'Start' : 'End'} aria-valuemin={0} aria-valuemax={clip.info.duration} aria-valuenow={clip[what]} aria-valuetext={precise(clip[what])}
          onpointerdown={(e) => hold(e, what)} onkeydown={(e) => nudge(e, what)}></div>
      {/each}
    </div>
    <ol class="clips glide ring">
      {#each cut.clips as c, i (c.id)}
        <li class={{ here: c === clip }}>
          <button class="pick" aria-current={c === clip} onclick={() => (cut.at = i)}><b class="num">{i + 1}</b><span class="clip">{c.name}</span><span class="num soft">{precise(c.length)}</span></button>
          {#if cut.clips.length > 1}
            <button class="btn bare icon" aria-label="Move {c.name} earlier" disabled={i === 0} onclick={() => cut.move(i, -1)}><ArrowLeft size={15} /></button>
            <button class="btn bare icon" aria-label="Move {c.name} later" disabled={i === cut.clips.length - 1} onclick={() => cut.move(i, 1)}><ArrowRight size={15} /></button>
          {/if}
          <button class="btn bare icon" aria-label="Remove {c.name}" title="Remove" onclick={() => cut.remove(c)}><X size={15} /></button>
        </li>
      {/each}
    </ol>
  {/if}
  {#if jobs.length}
    <ul>
      {#each jobs as job (job.id)}
        <Row {job} label="mp4" retry={() => queue.again(job)}>
          {#snippet more()}<button class="btn" onclick={() => shrink(job)}><Minimize2 size={15} />Compress</button>{/snippet}
        </Row>
      {/each}
    </ul>
  {/if}
  <div class={['empty', { hide: cut.clips.length > 0 }]}>
    <Drop bind:this={drop} title="Drop a video to trim or crop" hint="Keep just the part you want, or add more clips to join them together. The original is always kept." button="Choose videos" extensions={app.about?.videos ?? ['mp4']} />
  </div>
  {#snippet foot()}
    <SaveTo bind:dir={settings.videoDir} />
    {#if clip}<span class="soft num">{precise(total)} long</span>{/if}
    <button class="btn pour big" disabled={!clip} onclick={make}>{label}</button>
  {/snippet}
</Page>

<style>
  .stage { flex: 1 1 0; min-height: 12em; display: grid; place-items: center; overflow: hidden; border-radius: var(--round); background: #0b0d0c; }
  .picture { position: relative; }
  video, .picture > img { width: 100%; height: 100%; display: block; }
  .crop { position: absolute; border: 2px solid var(--pour); box-shadow: 0 0 0 200vmax #000a; cursor: move; touch-action: none; }
  .crop i { position: absolute; width: 15px; height: 15px; background: var(--pour); touch-action: none; }
  .controls { display: flex; align-items: center; flex-wrap: wrap; gap: 0.5em 1em; padding: 0.3em 0; }
  .controls label { display: flex; align-items: center; gap: 0.5em; font-weight: 500; } .controls .input { width: 6.4em; }
  .at { min-width: 5.2em; font: 600 1.15em/1 var(--display); } .shape { margin-left: auto; }
  .line { position: relative; flex: none; height: 4em; margin: 0 10px; background: var(--sunk); touch-action: none; }
  .line img { width: 100%; height: 100%; object-fit: fill; display: block; pointer-events: none; }
  .off { position: absolute; inset-block: 0; background: color-mix(in oklch, var(--bg) 78%, transparent); }
  .keep { position: absolute; inset-block: 0; border-block: 3px solid var(--pour); pointer-events: none; }
  .now { position: absolute; inset-block: -5px; width: 2px; margin-left: -1px; background: var(--ink); box-shadow: 0 0 0 1px var(--bg); pointer-events: none; }
  .handle { position: absolute; inset-block: 0; width: 12px; background: var(--pour); cursor: ew-resize; display: grid; place-items: center; touch-action: none; }
  .handle::after { content: ''; width: 2px; height: 38%; background: var(--on-pour); opacity: 0.7; }
  .handle.start { translate: -100% 0; border-radius: 6px 0 0 6px; } .handle.end { border-radius: 0 6px 6px 0; }
  ol, ul { list-style: none; margin: 0; padding: 0; } ul { display: flex; flex-direction: column; gap: calc(0.55em * var(--gap)); }
  .clips { display: flex; flex-wrap: wrap; gap: 0.5em; padding-top: 0.3em; }
  .clips li { display: flex; align-items: center; max-width: 100%; padding: 0.15em 0.2em 0.15em 0; border: 1px solid var(--line); border-radius: var(--round); background: var(--surface); }
  .clips::before { border-radius: var(--round); outline-color: var(--pour); outline-offset: -1px; }
  .pick { display: flex; align-items: center; gap: 0.6em; min-width: 0; min-height: 2.4em; padding: 0 0.4em 0 0.9em; border: 0; background: none; } .pick .clip { max-width: 14em; }
  .empty { flex: 1; display: flex; min-height: 0; } .hide { display: none; }
</style>
