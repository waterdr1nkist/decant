<script lang="ts" module>
  // Each game's icon, once the engine has found it.
  import { api } from '../lib/api'
  let found = $state.raw<Record<string, string>>({})
  const asked = new Set<string>()
  function of(game: string) {
    if (game && !asked.has(game)) {
      asked.add(game)
      api.clips.icon(game).then((b) => { if (b.byteLength) found = { ...found, [game]: URL.createObjectURL(new Blob([b], { type: 'image/png' })) } }, () => {})
    }
    return found[game]
  }
  /** After something new was recorded of this game: an icon that wasn't there may be now. */
  export function lookAgain(game: string) {
    if (!found[game] && asked.delete(game)) found = { ...found }
  }
</script>

<script lang="ts">
  /** Always beside the game's name, so it says nothing of its own. A game without one gets its first letter. */
  let { game, size = '1.45em' }: { game: string; size?: string } = $props()
  const url = $derived(of(game))
</script>

{#if url}<img class="badge" style:--size={size} src={url} alt="" draggable="false" />
{:else if game}<span class="badge" style:--size={size} aria-hidden="true">{[...game][0].toUpperCase()}</span>{/if}

<style>
  .badge { flex: none; display: inline-grid; place-items: center; width: var(--size); height: var(--size); object-fit: contain; border-radius: min(calc(var(--round) * 0.5), 24%); vertical-align: -0.34em; }
  /* Some icons are all white, and some all black. */
  img { filter: drop-shadow(0 0 0.7px color-mix(in oklch, var(--ink) 60%, transparent)); }
  span { background: color-mix(in oklch, var(--pour) 24%, var(--surface)); color: var(--ink); font-size: 0.94em; font-weight: 700; line-height: 1; }
</style>
