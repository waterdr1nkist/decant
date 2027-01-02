<script lang="ts">
  // A card of settings. It's there on its own tab, or wherever something in it is being looked for.
  import { setContext, type Snippet } from 'svelte'
  import type { Tab } from './also'
  import { sift, TABS } from './sift.svelte'
  import { t } from '../lang/index.svelte'
  let { title, tab, children }: { title: string; tab: Tab; children: Snippet } = $props()
  // "Automation" finds everything in it.
  setContext('part', () => `${title} ${t(TABS.find(([id]) => id === tab)![1])}`)
</script>

{#if sift.typed.trim() || sift.tab === tab}
  <section class="card" data-find={title}><h2>{title}</h2>{@render children()}</section>
{/if}

<style>
  section { display: flex; flex-direction: column; align-items: stretch; gap: calc(1em * var(--gap)); padding: 1.3em 1.4em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); min-width: 0; }
  /* Nothing in it is being looked for. */
  section:not(:has(:global([data-find]))) { display: none; }
</style>
