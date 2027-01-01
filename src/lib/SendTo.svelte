<script lang="ts">
  // Sends files to a phone or PC on the same network: pick one, and it says yes or no over there.
  import { listen } from '@tauri-apps/api/event'
  import { onMount } from 'svelte'
  import { t } from '../lang/index.svelte'
  import { Monitor, Smartphone } from '../look/icons'
  import { api, fileName, type Device, type JobUpdate } from './api'
  import { say } from './app.svelte'
  import { among, digits, handheld, which } from './near'
  import { near } from './near.svelte'
  const LOOK = 'lan-look', SEND = 'lan-send'
  const name = $props.id()
  let box = $state<HTMLDialogElement>()
  let found = $state.raw<Device[]>([])
  let to = $state.raw<Device | null>(null)
  let going = $state<{ text: string; progress: number | null } | null>(null)
  let pin = $state(''), asks = $state(false), address = $state('')
  let meeting = $state(false)
  let trouble = $state('')
  const files = $derived(near.sending ?? [])

  let looking = false
  async function look() {
    if (looking) return
    looking = true
    try { await api.lan.look(LOOK) } catch (e) { if (String(e) !== 'cancelled') trouble = String(e) } finally { looking = false }
    // It was closed and opened again before this one had stopped.
    if (near.sending && !to) void look()
  }
  const rest = () => void api.cancelJob(LOOK)
  $effect(() => {
    if (!near.sending || box!.open) return
    found = []; to = going = null; pin = address = trouble = ''; asks = false
    box!.showModal()
    void look()
  })
  onMount(() => {
    const off = [
      listen<[string, Device]>('lan-found', ({ payload: [id, d] }) => { if (id === LOOK) found = among(found, d) }),
      listen<JobUpdate>('job', ({ payload: u }) => { if (u.state === 'running' && u.id === SEND && going && going.text !== 'Cancelling') going = { text: u.text, progress: u.progress } }),
    ]
    return () => off.forEach((o) => void o.then((f) => f()))
  })
  async function send(d: Device) {
    if (going) return
    rest()
    to = d
    trouble = ''
    going = { text: 'Connecting', progress: null }
    try {
      const r = await api.lan.send(SEND, d, $state.snapshot(files), pin)
      if (r.what === 'pin') { asks = true; pin = ''; if (r.wrong) trouble = 'That PIN isn’t right.'; return }
      box!.close()
      say(r.files === 1 ? `1 file sent to ${d.name}.` : `${r.files} files sent to ${d.name}.`)
    } catch (e) {
      // Back to the list, with what went wrong above it.
      to = null; asks = false; pin = ''
      if (String(e) !== 'cancelled') trouble = String(e)
      if (near.sending) void look()
    } finally { going = null }
  }
  async function meet() {
    meeting = true
    trouble = ''
    try { const d = await api.lan.meet(address); if (near.sending) { found = among(found, d); void send(d) } } catch (e) { trouble = String(e) } finally { meeting = false }
  }
  function stop() { if (going) { going.text = 'Cancelling'; void api.cancelJob(SEND) } }
  function back() { to = null; asks = false; pin = trouble = ''; void look() }
  function closed() { stop(); near.sending = null; rest() }
  const focus = (el: HTMLInputElement) => el.focus()
</script>

<dialog class="lg-thick" aria-labelledby={name} bind:this={box} onclose={closed}>
  <h2 id={name}>{to ? `Send to ${to.name}` : 'Send to device'}</h2>
  <p class="soft clip" title={files.map(fileName).join('\n')}>{files.length === 1 ? fileName(files[0]) : `${files.length} files`}</p>
  {#if trouble}<p class="bad" role="alert">{t(trouble)}</p>{/if}
  {#if going}
    <div class="going" role="status"><span class="num">{t(going.text)}{going.progress !== null ? ` · ${Math.round(going.progress * 100)}%` : ''}</span><progress value={going.progress ?? undefined} max="1"></progress></div>
    <div class="row"><button class="btn" disabled={going.text === 'Cancelling'} onclick={stop}>Cancel</button></div>
  {:else if to && asks}
    <form onsubmit={(e) => { e.preventDefault(); if (pin) void send(to!) }}>
      <label><span>PIN shown on the other device</span><input class="input num" inputmode="numeric" autocomplete="off" bind:value={() => pin, (v) => (pin = digits(v))} {@attach focus} /></label>
      <div class="row"><button type="button" class="btn" onclick={back}>Back</button><button class="btn pour" disabled={!pin}>Send</button></div>
    </form>
  {:else}
    <div class="list">
      {#each found as d (d.id)}<button class="device" onclick={() => send(d)}>{#if handheld(d.kind)}<Smartphone size={20} />{:else}<Monitor size={20} />{/if}<b class="clip">{d.name}</b><small class="soft num clip">{which(d)}</small></button>{/each}
      <p class="soft look" role="status"><i></i>{found.length ? 'Looking for more devices' : 'Looking for devices. Open LocalSend on the other one, on the same Wi-Fi.'}</p>
    </div>
    <form onsubmit={(e) => { e.preventDefault(); if (address.trim()) void meet() }}>
      <label><span>Not listed? Enter its address</span><span class="typed"><input class="input num" placeholder="192.168.1.20" autocomplete="off" spellcheck="false" bind:value={address} /><button class="btn" disabled={meeting || !address.trim()}>{meeting ? 'Connecting' : 'Connect'}</button></span></label>
    </form>
    <div class="row"><button class="link" onclick={() => api.openPage('localsend').catch((e) => say(String(e), true))}>Get LocalSend</button><span></span><button class="btn" onclick={() => box!.close()}>Cancel</button></div>
  {/if}
</dialog>

<style>
  dialog { border-radius: calc(var(--round) * 0.8 + 1.2em); padding: 1.5em; width: min(29em, 90vw); outline: none; animation: open 0.22s var(--spring); }
  dialog[open] { display: grid; grid-template-columns: minmax(0, 1fr); gap: 1em; }
  dialog::backdrop { background: oklch(0.2 0.02 var(--h) / 0.42); backdrop-filter: blur(5px); } :global([data-solid]) dialog::backdrop { backdrop-filter: none; background: #0008; }
  @keyframes open { from { opacity: 0; scale: 0.96; } }
  h2 + p { margin-top: -0.7em; } .bad { color: var(--bad); }
  .list { display: grid; gap: 0.4em; max-height: 17em; overflow: auto; margin: -3px; padding: 3px; }
  .device { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 0 0.8em; align-items: center; padding: 0.6em 0.9em; border: 1px solid var(--line); border-radius: var(--round); background: var(--surface); text-align: start; transition: background-color 0.12s, scale 0.2s var(--spring); animation: in 0.2s var(--spring); }
  .device > :global(svg) { grid-row: span 2; } .device b { font-weight: 600; } .device:hover { background: color-mix(in oklch, var(--surface), var(--ink) 6%); } .device:active { scale: 0.98; transition-duration: 0.04s; }
  @keyframes in { from { opacity: 0; translate: 0 6px; } }
  .look { display: flex; align-items: center; gap: 0.8em; padding: 0.5em 0.3em; } .look i { flex: none; width: 0.6em; height: 0.6em; border-radius: 50%; background: var(--pour); animation: beat 1.4s ease-in-out infinite; } @keyframes beat { 50% { opacity: 0.25; scale: 0.7; } }
  form, label { display: grid; gap: 0.4em; } form:has(.row) { gap: 1.2em; } label > span:first-child { font-weight: 500; } .typed { display: flex; gap: 0.5em; } .typed .input { flex: 1; min-width: 0; }
  .going { display: grid; gap: 0.6em; } progress { width: 100%; }
  .row { display: flex; align-items: center; justify-content: flex-end; gap: 0.5em; } .row span { flex: 1; }
</style>
