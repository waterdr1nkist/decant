<script lang="ts" module>
  const tab = $state({ now: 'record' as 'record' | 'clips' })
</script>

<script lang="ts">
  import { AppWindow, Circle, Crop, FolderOpen, Minimize2, Monitor, RefreshCw, Save, Scissors, Square } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import { api, clock, picture, type Source, type Sources } from '../lib/api'
  import { app, queue, say, show } from '../lib/app.svelte'
  import CropBox from '../lib/CropBox.svelte'
  import Jar from '../lib/Jar.svelte'
  import KeyBox from '../lib/KeyBox.svelte'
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
  let all = $state.raw<Sources>({ screens: [], windows: [], mics: [] })
  let shot = $state.raw<{ url: string; w: number; h: number } | null>(null)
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

  async function look() {
    trouble = ''
    try {
      all = await api.record.sources()
      const s = o.source
      if (s.kind === 'window' && !all.windows.some((w) => w.id === s.id)) Object.assign(o, { source: { kind: 'screen', id: '' }, area: null })
      const p = picture(await api.record.shot($state.snapshot(o.source)))
      if (shot) URL.revokeObjectURL(shot.url)
      shot = { url: URL.createObjectURL(p.blob), w: p.w, h: p.h }
    } catch (e) { shot = null; trouble = String(e) }
  }
  function choose(v: string) {
    const [kind, ...id] = v.split(':')
    Object.assign(o, { source: kind === 'screen' ? { kind, id: id.join(':') } : { kind, id: Number(id[0]) }, area: null })
    look()
  }
  onMount(() => {
    look()
    const t = setInterval(() => { if (rec.on) time = (performance.now() - rec.since) / 1000 }, 250)
    return () => { clearInterval(t); if (shot) URL.revokeObjectURL(shot.url) }
  })
  // Whatever was on the screen has changed by the time a recording is over.
  let was = false
  $effect(() => { if (was && !rec.on) look(); was = rec.on; time = rec.on ? time : 0 })

  const LONG = [[15, '15 seconds'], [30, '30 seconds'], [60, '1 minute'], [120, '2 minutes'], [300, '5 minutes'], [600, '10 minutes'], [1200, '20 minutes']] as const
  const long = $derived(LONG.find(([n]) => n === c.seconds)?.[1] ?? `${c.seconds} seconds`)
</script>

<Page title="Record">
  {#snippet actions()}
    <Seg label="What to do" bind:value={tab.now} options={[['record', 'Record screen'], ['clips', 'Clips']]} />
  {/snippet}
  <div class="split">
    <div class="left">
      {#if tab.now === 'record'}
        {#if rec.on}
          <div class="stage taping" role="status"><Jar size={118} level={0.35 + 0.55 * ((time % 60) / 60)} state="running" />
            <div><h2 class="num"><i></i>{clock(Math.max(1, time)) }</h2><p>Recording. Press <b>{settings.keys.record}</b> in any program to stop.</p></div></div>
        {:else}
          <div class="pick">
            <select aria-label="What to record" value={picked} onchange={(e) => choose(e.currentTarget.value)}>
              {#each all.screens as s}<option value="screen:{s.id}"><Monitor size={15} />{s.name}</option>{/each}
              {#each all.windows as w}<option value="window:{w.id}"><AppWindow size={15} /><span class="clip">{w.title}</span></option>{/each}
            </select>
            <button class="btn" aria-pressed={!!o.area} disabled={!shot} onclick={() => (o.area = o.area ? null : { x: 0.2, y: 0.2, w: 0.6, h: 0.6 })}><Crop size={16} />Just an area</button>
            <button class="btn bare icon" title="Look again" aria-label="Look again" onclick={look}><RefreshCw size={16} /></button>
          </div>
          <div class="stage" bind:clientWidth={stage.w} bind:clientHeight={stage.h}>
            {#if shot}<div class="picture" style="width:{fit.w}px;height:{fit.h}px"><img src={shot.url} alt="What will be recorded" draggable="false" />{#if o.area}<CropBox bind:area={o.area} w={fit.w} h={fit.h} label="Part to record" />{/if}</div>
            {:else if trouble}<p class="soft">{trouble}</p>{/if}
          </div>
        {/if}
      {:else}
        <div class={['clips', { on: rec.clips !== null }]}>
          <Jar size={104} level={rec.clips !== null ? 0.9 : 0.25} state={rec.clips !== null ? 'running' : 'ready'} label={rec.clips !== null ? 'ON' : 'OFF'} />
          <div>
            <h2>{rec.clips !== null ? 'Clips are on' : 'Save what just happened'}</h2>
            <p class="soft">{#if rec.clips !== null}Press <b>{settings.keys.save}</b> in any game or program to save the last {long}.{c.gamesOnly ? ' It starts by itself once a game is open.' : ''} There's a drop by the clock in the taskbar while this is on.
              {:else}Decant quietly keeps the last {long} of your screen ready. When something good happens, press a key and it's saved. Nothing else is kept, and nothing is sent anywhere.{/if}</p>
            <div class="do">
              <button class={['btn big', { pour: !c.on }]} onclick={() => (c.on = !c.on)}>{c.on ? 'Switch clips off' : 'Switch clips on'}</button>
              {#if rec.clips !== null}<button class="btn pour big" onclick={() => api.record.saveClip()}><Save size={17} />Save a clip now</button>{/if}
            </div>
          </div>
        </div>
      {/if}
      {#if jobs.length}
        <div class="made"><h2>Just recorded</h2><button class="btn bare" onclick={() => queue.clear('record')}>Clear list</button></div>
        <Rows {jobs}>{#snippet row(job)}
          <Row {job} label="mp4">{#snippet more()}
            <button class="btn" title="Trim or crop it" aria-label="Edit {job.name}" onclick={() => show('video', job.outputs)}><Scissors size={15} /><span>Edit</span></button>
            <button class="btn" title="Make it smaller" aria-label="Compress {job.name}" onclick={() => show('compress', job.outputs)}><Minimize2 size={15} /><span>Compress</span></button>
          {/snippet}</Row>
        {/snippet}</Rows>
      {/if}
    </div>
    <aside>
      {#if tab.now === 'clips'}
        <label><span>Keep the last</span><select bind:value={c.seconds}>{#each LONG as [n, t]}<option value={n}>{t}</option>{/each}</select></label>
        {#if all.screens.length > 1}<label><span>Screen</span><select value={all.screens.some((s) => s.id === c.screen) ? c.screen : all.screens[0].id} onchange={(e) => (c.screen = e.currentTarget.value)}>{#each all.screens as s}<option value={s.id}>{s.name}</option>{/each}</select></label>{/if}
        <label class="row"><span>Only while a game is open<small class="soft">Anything that fills the whole screen.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={c.gamesOnly} /></label>
        <label class="row"><span>Only the game's sound<small class="soft">Leaves out music and calls while you play.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={c.gameSound} /></label>
        <label><span>Also make a small copy</span><select bind:value={c.then}><option value="">No</option>{#each settings.presets as p}<option value={p.name}>{p.name}</option>{/each}</select></label>
        <label class="row"><span>Keep it on the drive<small class="soft">Uses less memory for long clips.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={c.onDisk} /></label>
        <div class="row"><span>Save a clip</span><KeyBox label="Save a clip" bind:value={settings.keys.save} /></div>
        <hr />
      {/if}
      <label class="row"><span>Microphone<small class="soft">Records your voice too.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={o.mic} /></label>
      {#if o.mic}
        <label><span>Which one</span><select bind:value={o.micDevice}><option value="">The one Windows uses</option>{#each all.mics as [id, name]}<option value={id}>{name}</option>{/each}</select></label>
        <label><span>Its volume <b class="num">{o.micVolume}%</b></span><input type="range" min="0" max="200" step="10" bind:value={o.micVolume} style="--at:{o.micVolume / 2}%" /></label>
      {/if}
      <label class="row"><span>Sound of the PC</span><input class="switch" type="checkbox" role="switch" bind:checked={o.sound} /></label>
      <label class="row"><span>Mouse pointer</span><input class="switch" type="checkbox" role="switch" bind:checked={o.cursor} /></label>
      <label><span>Smoothness</span><select bind:value={o.fps}>{#each [30, 60, 120] as n}<option value={n}>{n} pictures a second</option>{/each}</select></label>
      <label><span>Resolution</span><select bind:value={o.maxHeight}><option value={0}>Same as the screen</option>{#each [1440, 1080, 720] as n}<option value={n}>{n}p at most</option>{/each}</select></label>
      <label><span>Quality</span><select bind:value={o.quality}><option value={0}>Small file</option><option value={1}>Good</option><option value={2}>Best</option></select></label>
      <label><span>Plays on</span><select bind:value={o.hevc}><option value={false}>Everything</option><option value={true}>Newer devices, smaller file</option></select></label>
      {#if tab.now === 'record'}<label class="row"><span>Tuck Decant away<small class="soft">Minimises it while recording.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={settings.recordHide} /></label>{/if}
      <div class="row"><span>Start and stop<small class="soft">Stops a recording from any program. With clips on, it starts one too.</small></span><KeyBox label="Start and stop recording" bind:value={settings.keys.record} /></div>
    </aside>
  </div>
  {#snippet foot()}
    <SaveTo bind:dir={settings.recordDir} fallback="Videos, in Decant" />
    <button class="btn bare" onclick={() => api.record.folder(settings.recordDir).then(api.openFolder).catch((e) => say(String(e), true))}><FolderOpen size={16} />Open it</button>
    {#if rec.on}<button class="btn big halt" disabled={rec.stopping} onclick={stop}><Square size={14} fill="currentColor" />{rec.stopping ? 'Saving' : 'Stop recording'}</button>
    {:else if tab.now === 'record'}<button class="btn pour big" disabled={rec.starting} onclick={start}><Circle size={14} fill="currentColor" />Record {o.area ? 'the area' : o.source.kind === 'window' ? 'the window' : 'the screen'}</button>{/if}
  {/snippet}
</Page>

<style>
  .split { flex: 1; margin-bottom: calc(-1 * var(--under)); min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) 18.5em; gap: 1.2em; }
  .left { min-width: 0; min-height: 0; overflow: hidden auto; padding-bottom: var(--under); display: flex; flex-direction: column; gap: 0.7em; }
  .pick { display: flex; flex-wrap: wrap; gap: 0.5em; padding-bottom: 3px; } .pick select { flex: 1 1 12em; min-width: 0; white-space: nowrap; } option { max-width: 34em; }
  .stage { position: relative; flex: 1 0 15em; display: grid; place-items: center; overflow: hidden; border-radius: var(--round); background: #0b0d0c; text-align: center; }
  .picture { position: relative; } img { width: 100%; height: 100%; display: block; } .stage > .soft { color: #c4cac7; max-width: 30em; padding: 1em; }
  .taping { grid-auto-flow: column; justify-content: center; gap: 2em; text-align: left; background: var(--surface); box-shadow: inset 0 0 0 1px var(--line); padding: 1em; }
  .taping h2 { display: flex; align-items: center; gap: 0.35em; font-size: 3em; } .taping i { width: 0.36em; height: 0.36em; border-radius: 50%; background: #e53935; animation: beat 1.6s ease-in-out infinite; } @keyframes beat { 50% { opacity: 0.35; } }
  .clips { display: flex; align-items: center; gap: 2em; flex: 1 0 auto; padding: 2em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); }
  .clips h2 { font-size: 1.7em; } .clips p { max-width: 46ch; margin: 0.5em 0 1.3em; text-wrap: pretty; } .clips b { color: var(--ink); } .do { display: flex; flex-wrap: wrap; gap: 0.7em; }
  .made { display: flex; align-items: center; justify-content: space-between; padding-top: 0.4em; }
  .halt { background: #c62f2a; border-color: transparent; color: #fff; font-weight: 600; box-shadow: var(--shine), 0 3px 0 -0.5px #7f1a17; } .halt:hover:not(:disabled) { background: #b32823; }
  aside { display: flex; flex-direction: column; gap: 0.95em; overflow: auto; padding: 1.1em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); align-self: start; max-height: calc(100% - var(--under)); }
  aside > * { flex: none; } hr { width: 100%; margin: 0; border: 0; border-top: 1px solid var(--line); }
  label { display: flex; flex-direction: column; gap: 0.35em; font-weight: 500; } .row { display: flex; flex-direction: row; justify-content: space-between; align-items: center; gap: 0.8em; font-weight: 500; }
  small { display: block; font-weight: 400; }
</style>
