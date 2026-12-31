<script lang="ts">
  import type { Snippet } from 'svelte'
  import { lens } from './glass'
  let { title, actions, children, foot }: { title: string; actions?: Snippet; children: Snippet; foot?: Snippet } = $props()
  let bar = $state(0)
</script>

<!-- --under is the room the floating bar needs, so the last thing on the page can scroll clear of it. -->
<section style:--under="{foot ? bar + 24 : 0}px">
  <header class="arrive"><h1>{title}</h1><div>{@render actions?.()}</div></header>
  <div class="body arrive">{@render children()}</div>
  {#if foot}<footer class="lg" bind:offsetHeight={bar} {@attach lens}>{@render foot()}</footer>{/if}
</section>

<style>
  section { position: relative; height: 100%; display: flex; flex-direction: column; }
  header { display: flex; align-items: center; justify-content: space-between; gap: 1em; min-height: 5.2em; padding: 1.2em 1.9em 0.6em 1.2em; }
  header div { display: flex; gap: 0.5em; }
  .body { flex: 1; min-height: 0; overflow: auto; display: flex; flex-direction: column; gap: 0.6em; padding: 0.4em 1.9em max(1.6em, var(--under)) 1.2em; }
  footer { --in: 0.55em; position: absolute; z-index: 5; inset: auto calc(1.9em - var(--in)) 10px calc(1.2em - var(--in)); display: flex; align-items: center; gap: 1.2em; padding: var(--in) var(--in) var(--in) 1.2em; border-radius: calc(var(--round) * 0.8 + var(--in)); }
</style>
