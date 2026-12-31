<script lang="ts">
  import type { Snippet } from 'svelte'
  let { title, actions, children, foot }: { title: string; actions?: Snippet; children: Snippet; foot?: Snippet } = $props()
</script>

<section>
  <header><h1>{title}</h1><div>{@render actions?.()}</div></header>
  <div class="body">{@render children()}</div>
  {#if foot}<footer>{@render foot()}</footer>{/if}
</section>

<style>
  section { height: 100%; display: flex; flex-direction: column; }
  header { display: flex; align-items: center; justify-content: space-between; gap: 1em; min-height: 5.2em; padding: 1.2em 1.9em 0.6em; }
  header div { display: flex; gap: 0.5em; }
  .body { flex: 1; min-height: 0; overflow: auto; display: flex; flex-direction: column; gap: 0.6em; padding: 0.4em 1.9em 1.6em; }
  footer { display: flex; align-items: center; gap: 1.2em; padding: 0.9em 1.9em; border-top: 1px solid var(--line); background: var(--surface); }
</style>
