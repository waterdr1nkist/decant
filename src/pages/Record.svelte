<script lang="ts" module>
  import { t } from '../lang/index.svelte'
  import Say from '../lang/Say.svelte'
  import { tab } from '../lib/recorder.svelte'
  let runs = 0
</script>

<script lang="ts">
  import { AppWindow, Circle, Crop, FolderOpen, Monitor, Save, Scissors, Slash, Square, Pause, Play } from '../look/icons'
  import { onMount, untrack } from 'svelte'
  import { api, clock, type Source, type Sources } from '../lib/api'
  import { app, queue, say, show } from '../lib/app.svelte'
  import Brand from '../lib/Brand.svelte'
  import CropBox from '../lib/CropBox.svelte'
  import { lite } from '../lib/feel'
  import Jar from '../lib/Jar.svelte'
  import KeyBox from '../lib/KeyBox.svelte'
  import { shared } from '../lib/keynames'
  import Page from '../lib/Page.svelte'
  import { rec, start, stop } from '../lib/recorder.svelte'
  import Row from '../lib/Row.svelte'
  import Rows from '../lib/Rows.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import Seg from '../lib/Seg.svelte'
  import { settings } from '../lib/settings.svelte'

  const o = $derived(settings.record)
  const c = $derived(settings.clips)
  const jobs = $derived(queue.of('record').toReversed())
  const copy = $derived(settings.presets.find((p) => p.name === c.then))
  let all = $state.raw<Sources>({ screens: [], windows: [], mics: [], border: false })
  /** The size of what's in the preview. */
  let shot = $state.raw<{ w: number; h: number } | null>(null)
  let canvas = $state<HTMLCanvasElement>()
  let trouble = $state('')
  let stage = $state({ w: 0, h: 0 })
  let time = $state(0)
  const fit = $derived.by(() => {
    if (!shot) return { w: 0, h: 0 }
    const k = Math.min(stage.w / shot.w, stage.h / shot.h)
    return { w: shot.w * k, h: shot.h * k }
  })
  const key = (s: Source) => `${s.kind}:${s.id}`
  const picked = $derived(o.source.kind === 'screen' && !all.screens.some((s) => s.id === o.source.id) ? `screen:${all.screens[0]?.id ?? ''}` : key(o.source))

  async function list() {
    try { all = await api.record.sources() } catch { return }
    const s = o.source
    if (s.kind === 'window' && !all.windows.some((w) => w.id === s.id)) Object.assign(o, { source: { kind: 'screen', id: '' }, area: null })
  }
  const wait = (ms: number) => new Promise((ok) => setTimeout(ok, ms))

  // ---- what would be recorded, live. It asks for the next frame once it has drawn one.
  const live = $derived(tab.now === 'record' && !rec.on && !rec.starting)
  const from = $derived(key(o.source))
  function draw(b: ArrayBuffer) {
    const [w, h, width, height] = new Uint32Array(b, 0, 4)
    const c = canvas
    if (!c) return
    if (c.width !== width || c.height !== height) Object.assign(c, { width, height })
    const f = new VideoFrame(new Uint8Array(b, 16), { format: 'NV12', codedWidth: width, codedHeight: height, timestamp: 0, colorSpace: { matrix: 'bt709', primaries: 'bt709', transfer: 'bt709', fullRange: false } })
    try { c.getContext('2d', { alpha: false })!.drawImage(f, 0, 0) } finally { f.close() }
    if (shot?.w !== w || shot.h !== h) shot = { w, h }
  }
  async function watch(run: number, source: Source, cursor: boolean, going: () => boolean) {
    let hidden = false
    while (going()) {
      // Nobody sees it.
      if (document.hidden !== hidden) { hidden = document.hidden; if (hidden) stopWatching(run) }
      if (hidden) { await wait(250); continue }
      try {
        const b = await api.record.preview({ run, source, cursor, w: Math.round((stage.w || 640) * devicePixelRatio), h: Math.round((stage.h || 360) * devicePixelRatio), fps: lite() ? 15 : Math.min(o.fps, 30) })
        if (!going()) return
        if (b.byteLength) draw(b)
        trouble = ''
      } catch (e) {
        if (!going()) return
        shot = null; trouble = String(e)
        // It's back as soon as the window is.
        await wait(1200)
        if (going()) await list()
      }
    }
  }
  const stopWatching = (run: number) => void api.record.stopPreview(run).catch(() => {})
  $effect(() => {
    void from
    if (!live) return
    let on = true
    const cursor = o.cursor
    const run = ++runs
    untrack(() => void watch(run, $state.snapshot(o.source), cursor, () => on))
    return () => { on = false; stopWatching(run) }
  })
  function choose(v: string) {
    const [kind, ...id] = v.split(':')
    Object.assign(o, { source: kind === 'screen' ? { kind, id: id.join(':') } : { kind, id: Number(id[0]) }, area: null })
  }
  onMount(() => {
    list()
    const t = setInterval(() => { if (rec.on && !rec.paused) time = (performance.now() - rec.since) / 1000 }, 250)
    return () => clearInterval(t)
  })
  $effect(() => { if (!rec.on) time = 0 })

  const LONG = [[15, '15 seconds'], [30, '30 seconds'], [60, '1 minute'], [120, '2 minutes'], [300, '5 minutes'], [600, '10 minutes'], [1200, '20 minutes']] as const
  const long = $derived(LONG.find(([n]) => n === c.seconds)?.[1] ?? `${c.seconds} seconds`)
</script>

<svelte:window onfocus={list} />

<Page wide title="Record">
  {#snippet actions()}
    <Seg label="Recording mode" bind:value={tab.now} options={[['record', 'Screen recording'], ['clips', 'Instant replay']]} />
  {/snippet}
  <div class="split">
    <div class="left">
      {#if tab.now === 'record'}
        {#if rec.on}
          <div class="stage taping" role="status"><Jar size={118} level={0.35 + 0.55 * ((time % 60) / 60)} state={rec.paused ? 'ready' : 'running'} />
            <div><h2 class="num"><i></i>{clock(Math.max(1, time)) }</h2><p><Say of={rec.paused ? `Paused. Press <b>${settings.keys.record}</b> in any app to stop.` : `Recording. Press <b>${settings.keys.record}</b> in any app to stop.`} /></p></div></div>
        {:else}
          <div class="pick">
            <select aria-label="What to record" value={picked} onpointerenter={list} onfocus={list} onchange={(e) => choose(e.currentTarget.value)}>
              {#each all.screens as s}<option value="screen:{s.id}"><Monitor size={15} />{t(s.name)}</option>{/each}
              {#each all.windows.filter((w) => !w.away || picked === `window:${w.id}`) as w}<option value="window:{w.id}"><AppWindow size={15} /><span class="clip">{w.title}</span></option>{/each}
            </select>
            <button class="btn" aria-pressed={!!o.area} disabled={!shot} onclick={() => (o.area = o.area ? null : { x: 0.2, y: 0.2, w: 0.6, h: 0.6 })}><Crop size={16} />Select area</button>
          </div>
          {#if all.border && o.source.kind === 'window'}<p class="soft">Windows 10 shows a yellow border around a window while it's recorded. To avoid it, record a display or select an area of one.</p>{/if}
          <div class="stage" bind:clientWidth={stage.w} bind:clientHeight={stage.h}>
            <div class="picture" hidden={!shot} style="width:{fit.w}px;height:{fit.h}px"><canvas bind:this={canvas} aria-label="Preview of the recording"></canvas>{#if shot && o.area}<CropBox bind:area={o.area} w={fit.w} h={fit.h} label="Recording area" />{/if}</div>
            {#if !shot && trouble}<p class="soft">{t(trouble)}</p>{/if}
          </div>
        {/if}
      {:else}
        <div class={['clips', { on: rec.clips !== null }]}>
          <Jar size={104} level={rec.clips !== null ? 0.9 : 0.25} state={rec.clips !== null ? 'running' : 'ready'} label={rec.clips !== null ? 'ON' : 'OFF'} />
          <div>
            <h2>{rec.clips !== null ? 'Instant replay is on' : 'Save what just happened'}</h2>
            <p class="soft">{#if rec.clips !== null}<Say of={`Press <b>${settings.keys.save}</b> in any game or app to save the last ${long} as a clip.`} /> {#if c.gamesOnly}Instant replay starts when a game is running.{' '}{/if}An icon in the system tray shows that it’s on.
              {:else}<Say of={`Decant keeps the last ${long} of your screen ready. Press <b>${settings.keys.save}</b> to save it as a clip. Nothing else is kept, and nothing is sent anywhere.`} />{/if}</p>
            <div class="do">
              <button class={['btn big', { pour: !c.on }]} onclick={() => (c.on = !c.on)}>{c.on ? 'Turn off instant replay' : 'Turn on instant replay'}</button>
              {#if rec.clips !== null}<button class="btn pour big" onclick={() => api.record.saveClip()}><Save size={17} />Save clip</button>{/if}
            </div>
          </div>
        </div>
      {/if}
      {#if jobs.length}
        <div class="made"><h2 class="grow">Recent recordings</h2><button class="btn bare" onclick={() => show('clips')}>All clips</button><button class="btn bare" onclick={() => queue.clear('record')}>Clear list</button></div>
        <Rows {jobs}>{#snippet row(job)}
          <Row {job} label="mp4">{#snippet more()}
            <button class="btn" title="Trim or crop" aria-label="Edit {job.name}" onclick={() => show('video', job.outputs)}><Scissors size={15} /><span>Edit</span></button>
          {/snippet}</Row>
        {/snippet}</Rows>
      {/if}
    </div>
    <aside>
      {#if tab.now === 'clips'}
        <label><span>Replay length</span><select bind:value={c.seconds}>{#each LONG as [n, name]}<option value={n}>{t(name)}</option>{/each}</select></label>
        {#if all.screens.length > 1}<label><span>Display</span><select value={all.screens.some((s) => s.id === c.screen) ? c.screen : all.screens[0].id} onchange={(e) => (c.screen = e.currentTarget.value)}>{#each all.screens as s}<option value={s.id}>{t(s.name)}</option>{/each}</select></label>{/if}
        <label class="row"><span>Only during games<small class="soft">Any full-screen app counts, except known ones such as browsers and video players.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={c.gamesOnly} /></label>
        <label class="row"><span>Game audio only<small class="soft">Leaves out music, calls and other apps. Silent while no game is open.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={c.gameSound} /></label>
        <div class="copy" role="radiogroup" aria-label="Also save a compressed copy"><span>Also save a compressed copy</span>
          <div class="marks">
            <label class={{ here: !copy }}><input type="radio" name="small-copy" checked={!copy} onchange={() => (c.then = '')} /><Slash size={17} /><small>Off</small></label>
            {#each settings.presets.filter((p) => p.name !== 'Website photo') as p (p.name)}<label class={{ here: copy === p }} title={t(p.name)}><input type="radio" name="small-copy" checked={copy === p} onchange={() => (c.then = p.name)} /><Brand of={p.name} size={17} /><small class="clip num">{p.name === 'Discord clip' ? 'Discord' : t(p.name)}</small></label>{/each}
          </div>
          {#if copy}<small class="soft num">{copy.mode === 'size' ? `Every clip also gets a copy under ${copy.mb} MB.` : 'Every clip also gets a smaller copy.'}</small>{/if}
        </div>
        <label class="row"><span>Store replay on disk<small class="soft">Uses less RAM. Best for long replays.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={c.onDisk} /></label>
        <div class="row"><span>Save clip{#if shared(settings.keys.save)}<small class="soft">This key still works as usual in other apps, so typing it saves a clip too.</small>{/if}</span><KeyBox label="Save clip" bind:value={settings.keys.save} other={settings.keys.record} /></div>
        <hr />
      {/if}
      <label class="row"><span>Microphone<small class="soft">Records your voice too.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={o.mic} /></label>
      {#if o.mic}
        <label><span>Input device</span><select bind:value={o.micDevice}><option value="">Windows default</option>{#each all.mics as [id, name]}<option value={id}>{name}</option>{/each}</select></label>
        <label><span>Microphone volume <b class="num">{o.micVolume}%</b></span><input type="range" min="0" max="200" step="10" bind:value={o.micVolume} style="--at:{o.micVolume / 2}%" /></label>
      {/if}
      <label class="row"><span>System audio</span><input class="switch" type="checkbox" role="switch" bind:checked={o.sound} /></label>
      {#if o.mic && o.sound}<label class="row"><span>Separate audio tracks<small class="soft">Keeps your voice and the PC’s sound apart, so you can change each one in Edit video.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={o.separate} /></label>{/if}
      <label class="row"><span>Mouse pointer</span><input class="switch" type="checkbox" role="switch" bind:checked={o.cursor} /></label>
      <label><span>Frame rate</span><select bind:value={o.fps}>{#each [30, 60, 120] as n}<option value={n}>{n} fps</option>{/each}</select></label>
      <label><span>Resolution</span><select bind:value={o.maxHeight}><option value={0}>Native</option>{#each [1440, 1080, 720] as n}<option value={n}>Up to {n}p</option>{/each}</select></label>
      <label><span>Quality</span><select bind:value={o.quality}><option value={0}>Small file</option><option value={1}>Balanced</option><option value={2}>High quality</option></select></label>
      <label><span>Video codec</span><select bind:value={o.hevc}><option value={false}>H.264 (most compatible)</option><option value={true}>H.265 / HEVC (smaller file)</option></select></label>
      {#if tab.now === 'record'}<label class="row"><span>Minimise while recording</span><input class="switch" type="checkbox" role="switch" bind:checked={settings.recordHide} /></label>{/if}
      <div class="row"><span>Start or stop recording<small class="soft">Stops a recording from any app. Also starts one while instant replay is on.</small>{#if shared(settings.keys.record)}<small class="soft">This key still works as usual in other apps, so typing it starts or stops a recording too.</small>{/if}</span><KeyBox label="Start or stop recording" bind:value={settings.keys.record} other={settings.keys.save} /></div>
    </aside>
  </div>
  {#snippet foot()}
    <SaveTo bind:dir={settings.recordDir} fallback="Videos\Decant" />
    <button class="btn bare" onclick={() => api.record.folder(settings.recordDir).then(api.openFolder).catch((e) => say(String(e), true))}><FolderOpen size={16} /><span class="wide">Open folder</span></button>
    {#if rec.on}<button class="btn big" disabled={rec.stopping} onclick={() => api.record.pause(!rec.paused)}>{#if rec.paused}<Play size={16} />Resume{:else}<Pause size={16} />Pause{/if}</button>
      <button class="btn big halt" disabled={rec.stopping} onclick={stop}><Square size={14} fill="currentColor" />{rec.stopping ? 'Saving' : 'Stop recording'}</button>
    {:else if tab.now === 'record'}<button class="btn pour big" disabled={rec.starting} onclick={start}><Circle size={14} fill="currentColor" />{o.area ? 'Record area' : o.source.kind === 'window' ? 'Record window' : 'Record screen'}</button>{/if}
  {/snippet}
</Page>

<style>
  .split { flex: 1; margin-bottom: calc(-1 * var(--under)); min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) 18.5em; gap: 1.2em; }
  .left { min-width: 0; min-height: 0; overflow: hidden auto; padding-bottom: var(--under); display: flex; flex-direction: column; gap: 0.7em; }
  .pick { display: flex; flex-wrap: wrap; gap: 0.5em; padding-bottom: 3px; } .pick select { flex: 1 1 12em; min-width: 0; white-space: nowrap; } option { max-width: 34em; }
  .stage { position: relative; flex: 1 0 15em; display: grid; place-items: center; overflow: hidden; border-radius: var(--round); background: #0b0d0c; text-align: center; }
  .picture { position: relative; } canvas { width: 100%; height: 100%; display: block; } .stage > .soft { color: #c4cac7; max-width: 30em; padding: 1em; }
  .taping { grid-auto-flow: column; justify-content: center; gap: 2em; text-align: left; background: var(--surface); box-shadow: inset 0 0 0 1px var(--line); padding: 1em; }
  .taping h2 { display: flex; align-items: center; gap: 0.35em; font-size: 3em; } .taping i { width: 0.36em; height: 0.36em; border-radius: 50%; background: #e53935; animation: beat 1.6s ease-in-out infinite; } @keyframes beat { 50% { opacity: 0.35; } }
  .clips { display: flex; align-items: center; gap: 2em; flex: 1 0 auto; padding: 2em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); }
  .clips h2 { font-size: 1.7em; } .clips p { max-width: 46ch; margin: 0.5em 0 1.3em; text-wrap: pretty; } .clips :global(b) { color: var(--ink); } .do { display: flex; flex-wrap: wrap; gap: 0.7em; }
  .made .grow { flex: 1; } .made { display: flex; align-items: center; gap: 0.4em; padding-top: 0.4em; }
  .halt { background: #c62f2a; border-color: transparent; color: #fff; font-weight: 600; box-shadow: var(--shine), 0 3px 0 -0.5px #7f1a17; } .halt:hover:not(:disabled) { background: #b32823; }
  aside { display: flex; flex-direction: column; gap: 0.95em; overflow: auto; padding: 1.1em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); align-self: start; max-height: calc(100% - var(--under)); }
  aside > * { flex: none; } hr { width: 100%; margin: 0; border: 0; border-top: 1px solid var(--line); }
  label { display: flex; flex-direction: column; gap: 0.35em; font-weight: 500; } .row { display: flex; flex-direction: row; justify-content: space-between; align-items: center; gap: 0.8em; font-weight: 500; }
  small { display: block; font-weight: 400; } @container page (width < 40em) { .wide { display: none; } }
  .copy { display: flex; flex-direction: column; gap: 0.5em; font-weight: 500; }
  .marks { display: grid; grid-template-columns: 1fr 1fr; gap: 5px; }
  .marks label { position: relative; display: flex; flex-direction: row; align-items: center; gap: 0.45em; min-width: 0; height: 2.7em; padding: 0 0.6em; border: 0; border-radius: calc(var(--round) * 0.9); background: var(--sunk); color: var(--soft); transition: color 0.1s, background 0.12s, scale 0.2s var(--spring); }
  .marks label:hover { color: var(--ink); background: color-mix(in oklch, var(--sunk), var(--ink) 7%); } .marks label:active { scale: 0.94; transition-duration: 0.04s; }
  .marks .here { color: var(--on-pour); background: var(--pour); box-shadow: var(--latched); } .marks .here:hover { color: var(--on-pour); background: var(--pour); }
  .marks input { position: absolute; inset: 0; margin: 0; opacity: 0; } .marks label:has(:focus-visible) { outline: 2px solid var(--focus); outline-offset: 2px; }
  .marks small { min-width: 0; font-size: 0.88em; }
</style>
