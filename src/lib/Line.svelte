<script lang="ts">
  // One setting: what it's called, a word about it, and what changes it. While something is being looked for, it's only there if it fits.
  import { getContext, type Snippet } from 'svelte'
  import { fits } from './sift.svelte'
  let { label, hint = '', value, group = false, children }: { label: string; hint?: string; /** What a slider is set to. */ value?: string | number; /** It has more than one control, or a button, so a click on its name does nothing. */ group?: boolean; children: Snippet } = $props()
  const part = getContext<(() => string) | undefined>('part')
  const shown = $derived(fits(label, `${hint} ${part?.() ?? ''}`))
</script>

{#if shown}
  <svelte:element this={group ? 'div' : 'label'} class="line" data-find={label}>
    <span>{label}{#if hint}<small class="soft num">{hint}</small>{/if}</span>
    {@render children()}{#if value !== undefined}<output class="num">{value}</output>{/if}
  </svelte:element>
{/if}

<style>
  .line { display: flex; align-items: center; gap: 1em; min-height: 2.2em; }
  .line > span { flex: 1 1 11em; min-width: 9em; font-weight: 500; } small { display: block; max-width: 44em; font-weight: 400; text-wrap: pretty; }
  .line > :global(:not(span:first-child)) { flex: none; max-width: 60%; }
  .line > :global(input[type='range']) { flex: 0 1 15em; min-width: 6em; }
  /* As wide as its longest number, so the slider stays put while it's dragged. */
  .line > output { min-width: 3.1em; text-align: end; font-weight: 600; }
  .line > :global(.to) { flex: 0 1 auto; justify-content: flex-end; } .line :global(.to > .soft:first-child) { display: none; }
  @container page (width < 34em) { .line:has(> :global(:is(select, .seg, .to, .btn))) { flex-wrap: wrap; row-gap: 0.35em; } .line > :global(:not(span:first-child)) { max-width: 100%; } }
  @container page (width < 24em) { .line:has(> :global(input[type='range'])) { flex-wrap: wrap; row-gap: 0; } }
</style>
