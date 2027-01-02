<script lang="ts">
  // A shortcut that can be changed: press it, then press the new keys.
  import { t } from '../lang/index.svelte'
  import { api } from './api'
  import { Pencil, Save, X } from '../look/icons'
  import { choose, readLayout, sign } from './keynames'
  let { value = $bindable(), label, others, optional = false, big = false }: { value: string; label: string; /** Shortcuts that are already taken by something else here. */ others: string[]; /** It can be without one. */ optional?: boolean; /** The one the whole page is about: as wide as there's room, with its name on it. */ big?: boolean } = $props()
  let listening = $state(false)
  let hint = $state('')
  function listen() { listening = true; hint = ''; void readLayout() }
  // Otherwise trying a shortcut that's in use would save a clip.
  $effect(() => { if (listening) { void api.record.hold(true).catch(() => {}); return () => void api.record.hold(false).catch(() => {}) } })
  function press(e: KeyboardEvent) {
    if (!listening) return
    e.preventDefault()
    e.stopPropagation()
    if (e.key === 'Escape') { listening = false; return }
    const made = choose(e)
    if ('hint' in made) { hint = made.hint; return }
    if (others.includes(made.keys)) { hint = 'Already in use'; return }
    value = made.keys
    listening = false
  }
  const again = () => { if (listening) listening = false; else listen() }
  // Print Screen only says when it's let go.
  function release(e: KeyboardEvent) { if (listening && e.code === 'PrintScreen') hint = 'Choose a different key' }
</script>

{#if big}
  <button class={['btn hero', { listening }]} aria-label="{label}: {value}. Change shortcut" onclick={again} onkeydown={press} onkeyup={release} onblur={() => (listening = false)}>
    <span class="what"><i><Save size={20} strokeWidth={2.1} /></i><span><b>{label}</b><small class="soft">{listening ? 'Press Esc to cancel' : 'Works in any game or app'}</small></span></span>
    {#if listening}<span class="ask" role="status">{hint ? t(hint) : 'Press the new shortcut'}</span>
    {:else}{#key value}<span class="caps">{#each value.split('+') as k, i}{#if i}<em>+</em>{/if}<kbd class={{ sign: sign(k) }} style:--n={i}>{k}</kbd>{/each}</span>{/key}{/if}
    <span class="edit"><Pencil size={15} /><span>Change</span></span>
  </button>
{:else}
<span class="small">{#if optional && value && !listening}<button class="btn bare icon" title="Remove shortcut" aria-label="Remove the shortcut for {label}" onclick={() => (value = '')}><X size={14} /></button>{/if}<button class="btn num" aria-label={value ? `${label}: ${value}. Change shortcut` : `${label}: not set. Choose a shortcut`} title="Change shortcut" onclick={again} onkeydown={press} onkeyup={release} onblur={() => (listening = false)}>
  {#if listening}<span class="small soft" role="status">{hint ? t(hint) : 'Press the new shortcut'}</span>{:else if !value}<span class="small soft">Not set</span>{:else}{#each value.split('+') as k}<kbd class={{ sign: sign(k) }}>{k}</kbd>{/each}{/if}
</button></span>
{/if}

<style>
  .small { display: inline-flex; align-items: center; gap: 0.3em; } .icon { width: 1.9em; min-height: 1.9em; padding: 0; }
  .num { gap: 0.3em; padding: 0 0.6em; } .num:has(kbd) { direction: ltr; }
  kbd { min-width: 1.9em; padding: 0 0.45em; border-radius: calc(var(--round) * 0.5); background: var(--sunk); box-shadow: inset 0 0 0 1px var(--line); font: 500 0.9em/1.7 'Segoe UI Variable Text', 'Segoe UI', sans-serif; text-align: center; }
  .sign { font-size: 1.25em; font-weight: 800; line-height: 1.224; min-width: 1.37em; padding: 0 0.3em; }
  /* A wide key with the shortcut's own keys standing on it. */
  .hero { justify-content: flex-start; flex-wrap: wrap; gap: 0.7em 1.2em; width: 100%; min-height: 4.7em; padding: 0.75em 1.1em; border-radius: calc(var(--round) * 1.1); text-align: start; white-space: normal; }
  .what { flex: 1 1 11em; display: flex; align-items: center; gap: 0.8em; min-width: 0; } .what > span { display: grid; min-width: 0; line-height: 1.3; } .what b { font-size: 1.15em; font-weight: 650; } .what small { font-weight: 400; }
  /* The same icon and colour as in the sidebar. */
  i { flex: none; display: grid; place-items: center; width: 2.5em; height: 2.5em; border-radius: calc(var(--round) * 0.8); background: color-mix(in oklch, var(--keep) 17%, transparent); color: var(--keep); --keep: oklch(0.5 0.13 154); } :global([data-mode='dark']) i { --keep: oklch(0.8 0.16 154); }
  .caps { display: flex; align-items: center; gap: 0.4em; direction: ltr; } em { font-style: normal; color: var(--soft); }
  .hero kbd { min-width: 2.1em; padding: 0 0.6em; border-radius: calc(var(--round) * 0.55 + 1px); background: var(--bg); box-shadow: inset 0 0 0 1px var(--edge), 0 3px 0 -0.5px var(--edge); font-size: 1.25em; font-weight: 600; line-height: 1.85; transition: translate 0.2s var(--spring), box-shadow 0.2s var(--spring); animation: land 0.3s var(--spring) backwards; animation-delay: calc(var(--n) * 45ms); } .hero .sign { font-size: 1.5em; line-height: 1.54; }
  .hero:active kbd { translate: 0 2px; box-shadow: inset 0 0 0 1px var(--edge), 0 1px 0 -0.5px var(--edge); transition-duration: 0.04s; } @keyframes land { from { translate: 0 -7px; scale: 1.12; opacity: 0; } }
  .ask { padding: 0.45em 0.95em; border-radius: calc(var(--round) * 0.7); background: color-mix(in oklch, var(--pour) 18%, var(--surface)); color: var(--ink); box-shadow: 0 0 0 1.5px var(--pour-line); font-weight: 600; animation: wait 1.5s ease-in-out infinite; } @keyframes wait { 50% { box-shadow: 0 0 0 4px color-mix(in oklch, var(--pour-line) 38%, transparent); } }
  .hero.listening { border-color: var(--pour-line); }
  .edit { display: inline-flex; align-items: center; gap: 0.4em; padding-inline-start: 1.1em; border-inline-start: 1px solid var(--line); min-height: 2em; color: var(--soft); } .hero:hover .edit { color: var(--ink); } .listening .edit { visibility: hidden; }
  @container page (width < 46em) { .edit > span { display: none; } }
</style>
