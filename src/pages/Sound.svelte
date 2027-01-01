<script lang="ts">
  import { Pause, Play, Plus } from '@lucide/svelte'
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { onDestroy } from 'svelte'
  import { api, precise } from '../lib/api'
  import { app, Job, queue, say } from '../lib/app.svelte'
  import Drop from '../lib/Drop.svelte'
  import Page from '../lib/Page.svelte'
  import Pieces from '../lib/Pieces.svelte'
  import Row from '../lib/Row.svelte'
  import Rows from '../lib/Rows.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import { settings } from '../lib/settings.svelte'
  import TimeBox from '../lib/TimeBox.svelte'
  import Trim from '../lib/Trim.svelte'
  import { mix } from '../sound/mix.svelte'

  const o = $derived(settings.sound)
  const piece = $derived(mix.now)
  const jobs = $derived(queue.of('sound'))
  const total = $derived(mix.all.reduce((a, c) => a + c.length, 0))
  const untouched = $derived(mix.all.length === 1 && piece!.length > piece!.info.duration - 0.05 && !piece!.gain && !o.fadeIn && !o.fadeOut && !o.even)
  let drop = $state<Drop>()
  let audio = $state<HTMLAudioElement>()
  let src = $state('')
  let now = $state(0)
  let playing = $state(false)
  let plays = $state(true)
  /** Carry on into the next piece. */
  let onward = false
  let box = $state({ w: 0 })
  let canvas = $state<HTMLCanvasElement>()

  $effect(() => {
    if (!app.incoming.length) return
    const paths = app.incoming
    app.incoming = []
    api.inspect(paths).then((files) => {
      const good = files.filter((f) => f.kind === 'audio' || f.kind === 'video')
      if (good.length < files.length || !files.length) say('Only audio and video files can be edited here.', true)
      return mix.add(good)
    })
  })
  $effect(() => {
    const c = piece
    src = ''
    playing = false
    plays = true
    now = c?.start ?? 0
    if (c) api.allowPreview(c.path).then(() => { if (mix.now === c) src = convertFileSrc(c.path) })
  })

  // Louder than the file itself is only possible through the mixer. It also plays the fades.
  let mixer: { ctx: AudioContext; gain: GainNode } | null = null
  function level() {
    if (!mixer || !piece) return
    const i = mix.all.indexOf(piece)
    let k = 10 ** (piece.gain / 20)
    if (i === 0 && o.fadeIn) k *= Math.min(1, Math.max(0, (now - piece.start) / o.fadeIn))
    if (i === mix.all.length - 1 && o.fadeOut) k *= Math.min(1, Math.max(0, (piece.end - now) / o.fadeOut))
    mixer.gain.gain.value = k
  }
  $effect(() => { void now; level() })
  onDestroy(() => mixer?.ctx.close())
  $effect(() => {
    if (!playing || !piece) return
    const c = piece
    let id = requestAnimationFrame(function tick() {
      if (!audio) return
      now = audio.currentTime
      if (now < c.end) { id = requestAnimationFrame(tick); return }
      audio.pause()
      const i = mix.all.indexOf(c)
      if (i < mix.all.length - 1) { onward = true; mix.at = i + 1 } else seek(c.end)
    })
    return () => cancelAnimationFrame(id)
  })
  function seek(t: number) {
    now = Math.min(Math.max(0, t), piece!.info.duration)
    if (audio && src) audio.currentTime = now
  }
  function play() {
    if (!mixer) {
      const ctx = new AudioContext(), gain = new GainNode(ctx)
      ctx.createMediaElementSource(audio!).connect(gain).connect(ctx.destination)
      mixer = { ctx, gain }
    }
    mixer.ctx.resume()
    level()
    audio!.play().catch(() => {})
  }
  function toggle() {
    if (!audio || !piece || !plays) return
    if (!audio.paused) return audio.pause()
    if (now >= piece.end - 0.05 || now < piece.start) seek(piece.start)
    play()
  }
  function loadedIt() { seek(piece!.start); if (onward) { onward = false; play() } }

  // The wave, as bars of liquid. Fades and loudness show as you set them.
  $effect(() => {
    const el = canvas, c = piece
    if (!el || !c || !box.w) return
    const k = devicePixelRatio, w = Math.round(box.w * k), h = Math.round(el.clientHeight * k)
    el.width = w; el.height = h
    const g = el.getContext('2d')!
    void settings.glass; void settings.pour; void settings.mode; void settings.oled
    g.fillStyle = getComputedStyle(el).color
    if (!c.wave) return
    const step = 4 * k, up = 10 ** (c.gain / 20), i = mix.all.indexOf(c), d = c.info.duration
    for (let x = 0; x < w; x += step) {
      const t = (x / w) * d
      let v = 0
      for (let n = Math.floor((x / w) * 1000); n <= Math.min(999, ((x + step) / w) * 1000); n++) v = Math.max(v, c.wave[n])
      v = Math.min(1, (v / 255) * up)
      if (i === 0 && o.fadeIn && t >= c.start) v *= Math.min(1, (t - c.start) / o.fadeIn)
      if (i === mix.all.length - 1 && o.fadeOut && t <= c.end) v *= Math.min(1, (c.end - t) / o.fadeOut)
      const tall = Math.max(2 * k, v * h * 0.86)
      g.beginPath(); g.roundRect(x, (h - tall) / 2, step * 0.62, tall, step * 0.3); g.fill()
    }
  })

  function make() {
    if (untouched) return say('Nothing to export yet. Trim the audio, or set a fade or volume first.')
    audio?.pause()
    const first = mix.all[0].name.replace(/\.[^.]+$/, '')
    const job = new Job('sound', mix.all.length > 1 ? `${first} and ${mix.all.length - 1} more` : first, { duration: total })
    job.target = o.target
    queue.add(job)
    queue.start(job, { kind: 'sound', mix: { pieces: mix.all.map((c) => ({ src: c.path, start: c.start, end: c.end, gain: c.gain })), fadeIn: o.fadeIn, fadeOut: o.fadeOut, even: o.even, target: o.target } }, settings.soundDir)
  }
  function keys(e: KeyboardEvent) {
    if (!piece || e.ctrlKey || e.altKey || (e.target as Element).closest('input, select, button, dialog')) return
    if (e.key === ' ') { e.preventDefault(); toggle() }
    if (e.key === 'i') piece.setStart(now)
    if (e.key === 'o') piece.setEnd(now)
  }
</script>

<svelte:window onkeydown={keys} />

<Page title="Edit audio">
  {#snippet actions()}
    {#if mix.all.length}<button class="btn" onclick={() => drop?.browse()}><Plus size={17} />Add files</button>{/if}
  {/snippet}
  {#if piece}
    <!-- svelte-ignore a11y_media_has_caption -->
    <audio bind:this={audio} src={src || undefined} crossorigin="anonymous" preload="auto" onplay={() => (playing = true)} onpause={() => (playing = false)} onloadedmetadata={loadedIt} onerror={() => { if (src) plays = false }}></audio>
    <div class="bench" bind:clientWidth={box.w}>
      <Trim {piece} duration={piece.info.duration} {now} {seek} pause={() => audio?.pause()}><canvas bind:this={canvas}></canvas></Trim>
    </div>
    <div class="controls">
      <button class="btn icon" aria-label={playing ? 'Pause' : 'Play'} title={plays ? 'Play (Space)' : "This format can’t be previewed here, but you can still trim it"} disabled={!plays} onclick={toggle}>{#if playing}<Pause size={17} />{:else}<Play size={17} />{/if}</button>
      <span class="num at">{precise(now)}</span>
      <TimeBox label="Start" value={piece.start} title="Start at current position (I)" set={(t) => { piece.setStart(t); seek(piece.start) }} />
      <TimeBox label="End" value={piece.end} title="End at current position (O)" set={(t) => { piece.setEnd(t); seek(piece.end) }} />
      <label class="gain">Volume<input type="range" min="-24" max="18" step="1" bind:value={piece.gain} style="--at:{((piece.gain + 24) / 42) * 100}%" /><span class="num soft">{piece.gain > 0 ? '+' : ''}{piece.gain} dB</span></label>
    </div>
    <Pieces reel={mix} />
    <div class="all">
      <label>Fade in<select bind:value={o.fadeIn}>{#each [0, 0.5, 1, 2, 3, 5, 10] as n}<option value={n}>{n ? `${n} s` : 'None'}</option>{/each}</select></label>
      <label>Fade out<select bind:value={o.fadeOut}>{#each [0, 0.5, 1, 2, 3, 5, 10] as n}<option value={n}>{n ? `${n} s` : 'None'}</option>{/each}</select></label>
      <label title="Evens out quiet and loud parts, to -16 LUFS">Normalise volume<input class="switch" type="checkbox" role="switch" bind:checked={o.even} /></label>
      <label class="as">Format<select bind:value={o.target}>{#each [['mp3', 'MP3'], ['m4a', 'M4A'], ['wav', 'WAV'], ['flac', 'FLAC'], ['ogg', 'OGG'], ['opus', 'Opus']] as [v, t]}<option value={v}>{t}</option>{/each}</select></label>
    </div>
  {/if}
  {#if jobs.length}
    <Rows {jobs}>{#snippet row(job)}<Row {job} label={job.target} retry={() => queue.again(job)} />{/snippet}</Rows>
  {/if}
  <div class={['empty', { hide: mix.all.length > 0 }]}>
    <Drop bind:this={drop} set="sound" title="Drop audio to trim or join" hint="Trim, fade, change the volume, or join several files. Drop a video to use its audio." button="Choose files" extensions={app.about?.sounds ?? ['mp3']} />
  </div>
  {#snippet foot()}
    <SaveTo bind:dir={settings.soundDir} />
    {#if piece}<span class="soft num">Duration {precise(total)}</span>{/if}
    <button class="btn pour big" disabled={!piece} onclick={make}>{mix.all.length > 1 ? `Join ${mix.all.length} files` : 'Export audio'}</button>
  {/snippet}
</Page>

<style>
  .bench { flex: none; padding: 1.4em 0.4em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); }
  .bench :global(.line) { height: clamp(7em, 26vh, 13em); }
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; color: color-mix(in oklch, var(--pour), var(--ink) 18%); }
  .controls, .all { display: flex; align-items: center; flex-wrap: wrap; gap: 0.6em 1.1em; padding: 0.3em 0; }
  label { display: flex; align-items: center; gap: 0.5em; font-weight: 500; } .gain { margin-left: auto; } .gain input { width: 9em; } .gain span { min-width: 4em; font-weight: 400; }
  .at { min-width: 5.2em; font: 600 1.15em/1 var(--display); }
  .all { padding: 0.8em 1.1em 1em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); } .as { margin-left: auto; }
  .empty { flex: 1; display: flex; min-height: 0; } .hide { display: none; }
</style>
