<script lang="ts">
  import type { Snippet } from 'svelte'
  import { lens } from './glass'
  let { title, wide = false, inert = false, actions, children, foot }: { title: string; /** Uses all the room there is, however big the window. Lists are easier to read when they stop somewhere. */ wide?: boolean; /** Something lies over it for now. */ inert?: boolean; actions?: Snippet; children: Snippet; foot?: Snippet } = $props()
  let bar = $state(0)
</script>

<!-- --under is the room the floating bar needs, so the last thing on the page can scroll clear of it. --rise is how far a style's own bar reaches up over the page. -->
<section class={{ wide }} {inert} style:--under="calc({foot ? bar + 24 : 0}px + var(--rise, 0px))">
  <header class={['arrive', { more: !!actions }]} data-tauri-drag-region="deep"><h1>{title}</h1><div>{@render actions?.()}</div></header>
  <div class="body arrive">{@render children()}</div>
  {#if foot}<footer class="lg" bind:offsetHeight={bar} {@attach lens}>{@render foot()}</footer>{/if}
</section>

<style>
  /* On a very wide window everything keeps to the middle: --centre is what stays empty on either side. */
  section { --centre: max(0px, (100cqi - 104em) / 2); position: relative; height: 100%; display: flex; flex-direction: column; }
  header { display: flex; align-items: center; justify-content: space-between; gap: 1em; height: var(--top); flex: none; padding-block: 0; padding-inline: calc(1.2em + var(--centre)) max(var(--keys), 1.9em + var(--centre)); } .wide { --centre: 0px; }
  header div { display: flex; gap: 0.5em; min-width: 0; }
  .body { flex: 1; min-height: 0; overflow: auto; display: flex; flex-direction: column; gap: 0.6em; padding-block: 0.4em max(1.6em + var(--rise, 0px), var(--under)); padding-inline: calc(1.2em + var(--centre)) calc(1.9em + var(--centre)); }
  @container page (width < 40em) { .body { padding-inline: 0.9em; } header { padding-inline-start: 0.9em; } }
  /* With no room beside the window's buttons, a page's own buttons go under its name. */
  @container page (width < 36em) { .more { height: auto; display: grid; grid-template: var(--top) / minmax(0, 1fr); gap: 0; padding: 0 0.9em 0.5em; } .more h1 { padding-inline-end: calc(var(--keys) - 0.9em); } .more div { flex-wrap: wrap; margin-inline-start: -0.15em; } footer { gap: 0.6em; padding-inline-start: 0.9em; } }
  /* Long names, as in German, get two lines there. */
  @container page (width < 36em) { h1 { font-size: 1.55em !important; line-height: 1.1 !important; white-space: normal; text-wrap: balance; overflow-wrap: anywhere; } }
  /* Two buttons with long names, as in Settings, need that sooner in some languages. */
  @container page (width < 52em) { .more:has(:global(.btn.bare:not(.icon) + .btn.bare:not(.icon))) { height: auto; display: grid; grid-template: var(--top) / minmax(0, 1fr); gap: 0; padding-bottom: 0.5em; } }
  footer { --in: 0.55em; position: absolute; z-index: 5; inset-block: auto calc(10px + var(--rise, 0px)); inset-inline: calc(1.2em + var(--centre) - var(--in)) calc(1.9em + var(--centre) - var(--in)); display: flex; align-items: center; gap: 1.2em; padding-block: var(--in); padding-inline: 1.2em var(--in); border-radius: calc(var(--round) * 0.8 + var(--in)); }
</style>
