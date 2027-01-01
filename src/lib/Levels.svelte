<script lang="ts" module>
  import { api, type Hearing, type Levels } from './api'
  // One request after another, or a "stop" could overtake the "start" that came after it.
  let line = Promise.resolve()
  const ask = (want: Hearing | null) => (line = line.then(() => api.record.levels(want)).then(() => {}, () => {}))
</script>

<script lang="ts">
  // How loud the microphone and the PC are right now. The engine only listens while this is on screen.
  import { listen } from '@tauri-apps/api/event'
  import { onDestroy } from 'svelte'
  import { MicVocal, Volume2 } from '../look/icons'
  let { hear }: { hear: Hearing } = $props()
  let hidden = $state(document.hidden)
  let now = $state.raw<Levels>({ sound: -100, mic: -100 })
  /** The microphone has been on for five seconds without a sound. */
  let silent = $state(false)
  let heard = 0, told = 0
  // As text, so that only a real change starts it again.
  const want = $derived(hidden || (!hear.sound && !hear.mic) ? '' : JSON.stringify(hear))
  function begin() { heard = told = performance.now(); silent = false; void ask(want ? JSON.parse(want) : null) }
  $effect(() => { void want; begin() })
  const off = listen<Levels>('levels', ({ payload: l }) => {
    if (!want) return
    told = performance.now()
    // A bar that falls slowly can be read.
    const fall = (v: number | null, was: number | null) => (v === null ? null : Math.max(v, (was ?? -100) - 3))
    now = { sound: fall(l.sound, now.sound), mic: fall(l.mic, now.mic) }
    if (l.mic !== null && l.mic > -60) heard = told
    silent = hear.mic && told - heard > 5000
  })
  onDestroy(() => { void off.then((stop) => stop()); void ask(null) })
  /** It stops by itself while the window is away, and may not have noticed that it's back. */
  function back() { hidden = document.hidden; if (want && performance.now() - told > 1000) begin() }
  const up = (v: number | null) => Math.max(0, Math.min(1, ((v ?? -60) + 60) / 60))
</script>

<svelte:window onfocus={back} />
<svelte:document onvisibilitychange={back} />

<div class="levels">
  {#if hear.mic}<div><MicVocal size={16} /><span>Microphone</span><i role="meter" aria-label="Microphone" aria-valuemin={-60} aria-valuemax={0} aria-valuenow={Math.round(Math.max(-60, now.mic ?? -60))} style="--up:{up(now.mic)}"></i></div>{/if}
  {#if hear.sound}<div><Volume2 size={16} /><span>System audio</span><i role="meter" aria-label="System audio" aria-valuemin={-60} aria-valuemax={0} aria-valuenow={Math.round(Math.max(-60, now.sound ?? -60))} style="--up:{up(now.sound)}"></i></div>{/if}
  {#if silent}<p role="status">No sound from the microphone. It may be muted or unplugged.</p>{/if}
</div>

<style>
  .levels { display: grid; gap: 0.55em; } .levels div { display: grid; grid-template-columns: auto 7.5em minmax(4em, 1fr); align-items: center; gap: 0.6em; font-weight: 500; }
  i { height: 8px; border-radius: 8px; background: var(--sunk); box-shadow: inset 0 0 0 1px var(--line); position: relative; }
  i::after { content: ''; position: absolute; inset: 0; border-radius: inherit; background: linear-gradient(to right, var(--calm) 60%, var(--warm) 85%, var(--hot) 98%); clip-path: inset(0 calc(100% - 100% * var(--up)) 0 0 round 8px); }
  p { justify-self: start; padding: 0.25em 0.9em; border-radius: 1.2em; background: var(--bad-bg); color: var(--bad); font-weight: 600; }
</style>
