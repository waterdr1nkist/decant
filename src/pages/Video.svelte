<script lang="ts">
  import { t } from '../lang/index.svelte'
  import { Minimize2, Pause, Play, Plus } from '../look/icons'
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { api, precise } from '../lib/api'
  import { app, Job, queue, say, show } from '../lib/app.svelte'
  import CropBox from '../lib/CropBox.svelte'
  import Drop from '../lib/Drop.svelte'
  import Page from '../lib/Page.svelte'
  import Pieces from '../lib/Pieces.svelte'
  import Row from '../lib/Row.svelte'
  import Rows from '../lib/Rows.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import TimeBox from '../lib/TimeBox.svelte'
  import Trim from '../lib/Trim.svelte'
  import { settings } from '../lib/settings.svelte'
  import { cut, ratioOf, SHAPES, type Shape } from '../video/cut.svelte'

  const clip = $derived(cut.now)
  const jobs = $derived(queue.of('video'))
  const total = $derived(cut.all.reduce((a, c) => a + c.length, 0))
  const label = $derived(cut.all.length > 1 ? `Join ${cut.all.length} clips` : 'Export video')
  const untouched = $derived(cut.all.length === 1 && !clip!.crop && clip!.length > clip!.info.duration - 0.05)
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
    const slow = setTimeout(() => say('Opening video'), 500)
    api.inspect(paths).then((files) => {
      const videos = files.filter((f) => f.kind === 'video')
      if (videos.length < files.length || !files.length) say('Only videos can be edited here.', true)
      return cut.add(videos)
    }).then(() => { if (app.toast?.text === 'Opening video') app.toast = null }).finally(() => clearTimeout(slow))
  })
  // Load a clip when it's chosen. The window may only play files it has been handed.
  $effect(() => {
    const c = clip
    src = still = ''
    playing = false
    now = c?.start ?? 0
    if (c) api.allowPreview(c.path).then(() => { if (cut.now === c) src = convertFileSrc(c.path) })
  })
  $effect(() => {
    if (!clip || clip.plays) return
    const c = clip, t = now
    const wait = setTimeout(() => api.videoFrame(c.path, Math.min(t, c.info.duration - 0.1)).then((b) => {
      if (cut.now !== c) return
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

  function make() {
    if (untouched) return say('Nothing to export yet. Trim the video or choose a crop first.')
    video?.pause()
    const first = cut.all[0].name.replace(/\.[^.]+$/, '')
    const job = new Job('video', cut.all.length > 1 ? `${first} (+${cut.all.length - 1})` : first, { duration: total })
    queue.add(job)
    queue.start(job, { kind: 'video', gpu: settings.compress.gpu, fast: settings.fastTrim,
      clips: cut.all.map((c) => ({ src: c.path, start: c.start, end: c.end, crop: c.crop })) }, settings.videoDir)
  }
  function keys(e: KeyboardEvent) {
    if (!clip || e.ctrlKey || e.altKey || (e.target as Element).closest('input, select, button, dialog')) return
    if (e.key === ' ') { e.preventDefault(); toggle() }
    if (e.key === 'i') clip.setStart(now)
    if (e.key === 'o') clip.setEnd(now)
  }
</script>

<svelte:window onkeydown={keys} />

<Page title="Edit video">
  {#snippet actions()}
    {#if cut.all.length}<button class="btn" onclick={() => drop?.browse()}><Plus size={17} />Add clips</button>{/if}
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
        {#if clip.crop}<CropBox bind:area={clip.crop} w={fit.w} h={fit.h} ratio={ratioOf(clip.shape)} />{/if}
      </div>
    </div>
    <div class="controls">
      <button class="btn icon" aria-label={playing ? 'Pause' : 'Play'} title={clip.plays ? 'Play (Space)' : "This format can’t be previewed here, but you can still trim it"} disabled={!clip.plays} onclick={toggle}>{#if playing}<Pause size={17} />{:else}<Play size={17} />{/if}</button>
      <span class="num at">{precise(now)}</span>
      <TimeBox label="Start" value={clip.start} title="Start at current position (I)" set={(t) => { clip.setStart(t); seek(clip.start) }} />
      <TimeBox label="End" value={clip.end} title="End at current position (O)" set={(t) => { clip.setEnd(t); seek(clip.end) }} />
      <label class="shape">Crop<select value={clip.shape} onchange={(e) => clip!.setShape(e.currentTarget.value as Shape)}>{#each Object.entries(SHAPES) as [k, name]}<option value={k}>{t(name)}</option>{/each}</select></label>
      {#if cut.all.length === 1 && !clip.crop}<label class="shape fast" title="Saves in seconds with no quality loss. The video may start up to a few seconds earlier than the point you chose.">Trim without re-encoding<input class="switch" type="checkbox" role="switch" bind:checked={settings.fastTrim} /></label>{/if}
    </div>
    <Trim piece={clip} duration={clip.info.duration} {now} {seek} pause={() => video?.pause()}>
      {#if clip.strip}<img class="strip" src={clip.strip} alt="" draggable="false" />{/if}
    </Trim>
    <Pieces reel={cut} />
  {/if}
  {#if jobs.length}
    <Rows {jobs}>
      {#snippet row(job)}
        <Row {job} label="mp4" retry={() => queue.again(job)}>
          {#snippet more()}<button class="btn" onclick={() => show('compress', job.outputs)}><Minimize2 size={15} /><span>Compress</span></button>{/snippet}
        </Row>
      {/snippet}
    </Rows>
  {/if}
  <div class={['empty', { hide: cut.all.length > 0 }]}>
    <Drop bind:this={drop} set="video" title="Drop a video to trim or crop" hint="Trim, crop, or join several clips into one video. The original is kept." button="Choose videos" extensions={app.about?.videos ?? ['mp4']} />
  </div>
  {#snippet foot()}
    <SaveTo bind:dir={settings.videoDir} />
    {#if clip}<span class="soft num">Duration {precise(total)}</span>{/if}
    <button class="btn pour big" disabled={!clip} onclick={make}>{t(label)}</button>
  {/snippet}
</Page>

<style>
  .stage { flex: 1 1 0; min-height: 12em; display: grid; place-items: center; overflow: hidden; border-radius: var(--round); background: #0b0d0c; }
  .picture { position: relative; }
  video, .picture > img { width: 100%; height: 100%; display: block; }
  .controls { display: flex; align-items: center; flex-wrap: wrap; gap: 0.5em 1em; padding: 0.3em 0; }
  .shape { display: flex; align-items: center; gap: 0.5em; font-weight: 500; }
  .at { min-width: 5.2em; font: 600 1.15em/1 var(--display); } .shape { margin-left: auto; } .fast { margin-left: 0; }
  .strip { width: 100%; height: 100%; object-fit: fill; display: block; pointer-events: none; }
  .empty { flex: 1; display: flex; min-height: 0; } .hide { display: none; }
</style>
