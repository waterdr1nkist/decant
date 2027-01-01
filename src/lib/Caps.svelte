<script lang="ts">
  // The keys of a shortcut, drawn as keys.
  import { sign } from './keynames'
  import { caps } from './shortcuts'
  let { keys }: { keys: string } = $props()
</script>

<span class="caps">{#each caps(keys) as way, i}{#if i}<i></i>{/if}{#each way as k}<kbd class={{ sign: sign(k) }}>{k}</kbd>{/each}{/each}</span>

<style>
  /* Read the same way round in every language. */
  .caps { direction: ltr; flex: none; display: flex; align-items: center; gap: 3px; }
  i { width: 1px; height: 1em; margin: 0 4px; background: color-mix(in oklch, currentColor 35%, transparent); }
  kbd { min-width: 1.9em; padding: 0 0.45em; border-radius: calc(var(--round) * 0.5); background: var(--sunk); color: var(--ink); box-shadow: inset 0 0 0 1px var(--line), 0 1.5px 0 var(--side); font: 500 0.88em/1.7 'Segoe UI Variable Text', 'Segoe UI', sans-serif; text-align: center; }
  .sign { font-size: 1.1em; font-weight: 700; line-height: 1.36; min-width: 1.52em; padding: 0 0.3em; }
</style>
