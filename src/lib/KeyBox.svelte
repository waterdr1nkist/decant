<script lang="ts">
  // A shortcut that can be changed: press it, then press the new keys.
  let { value = $bindable(), label }: { value: string; label: string } = $props()
  let listening = $state(false)
  let hint = $state('')
  function press(e: KeyboardEvent) {
    if (!listening) return
    e.preventDefault()
    e.stopPropagation()
    if (e.key === 'Escape') { listening = false; return }
    const key = /^F\d+$/.test(e.key) ? e.key : /^(Key|Digit)/.test(e.code) ? e.code.slice(-1) : ''
    const held = [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift'].filter(Boolean)
    if (!key) { hint = held.length ? `${held.join('+')}+` : ''; return }
    if (!held.length && !key.startsWith('F')) { hint = 'Hold Ctrl or Alt too'; return }
    value = [...held, key].join('+')
    listening = false
  }
</script>

<button class="btn num" aria-label="{label}: {value}. Press to change it" title="Press to change it" onclick={() => { listening = true; hint = '' }} onkeydown={press} onblur={() => (listening = false)}>
  {#if listening}<span class="soft">{hint || 'Press the new keys'}</span>{:else}{#each value.split('+') as k}<kbd>{k}</kbd>{/each}{/if}
</button>

<style>
  button { gap: 0.3em; padding: 0 0.6em; }
  kbd { min-width: 1.9em; padding: 0 0.45em; border-radius: calc(var(--round) * 0.5); background: var(--sunk); box-shadow: inset 0 0 0 1px var(--line); font: 500 0.9em/1.7 'Segoe UI Variable Text', 'Segoe UI', sans-serif; text-align: center; }
</style>
