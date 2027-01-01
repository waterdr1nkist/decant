<script lang="ts">
  // A shortcut that can be changed: press it, then press the new keys.
  import { t } from '../lang/index.svelte'
  import { api } from './api'
  import { X } from '../look/icons'
  import { choose, readLayout, sign } from './keynames'
  let { value = $bindable(), label, others, optional = false }: { value: string; label: string; /** Shortcuts that are already taken by something else here. */ others: string[]; /** It can be without one. */ optional?: boolean } = $props()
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
  // Print Screen only says when it's let go.
  function release(e: KeyboardEvent) { if (listening && e.code === 'PrintScreen') hint = 'Choose a different key' }
</script>

<span>{#if optional && value && !listening}<button class="btn bare icon" title="Remove shortcut" aria-label="Remove the shortcut for {label}" onclick={() => (value = '')}><X size={14} /></button>{/if}<button class="btn num" aria-label={value ? `${label}: ${value}. Change shortcut` : `${label}: not set. Choose a shortcut`} title="Change shortcut" onclick={listen} onkeydown={press} onkeyup={release} onblur={() => (listening = false)}>
  {#if listening}<span class="soft" role="status">{hint ? t(hint) : 'Press the new shortcut'}</span>{:else if !value}<span class="soft">Not set</span>{:else}{#each value.split('+') as k}<kbd class={{ sign: sign(k) }}>{k}</kbd>{/each}{/if}
</button></span>

<style>
  span { display: inline-flex; align-items: center; gap: 0.3em; } .icon { width: 1.9em; min-height: 1.9em; padding: 0; }
  .num { gap: 0.3em; padding: 0 0.6em; } .num:has(kbd) { direction: ltr; }
  kbd { min-width: 1.9em; padding: 0 0.45em; border-radius: calc(var(--round) * 0.5); background: var(--sunk); box-shadow: inset 0 0 0 1px var(--line); font: 500 0.9em/1.7 'Segoe UI Variable Text', 'Segoe UI', sans-serif; text-align: center; }
  .sign { font-size: 1.25em; font-weight: 800; line-height: 1.224; min-width: 1.37em; padding: 0 0.3em; }
</style>
