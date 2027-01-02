<script lang="ts">
  // Behind Comic: the big panel that a page is in, with dots in two corners that slowly swell, and a city along the bottom whose windows go on and off. A page that files are dropped on has lines that run to its middle, too.
  // It also has every box and burst inked, in the colours of comic.css. See comic.draw.ts and scripts/worlds/comic.mjs.
  import { settings } from '../../lib/settings.svelte'
  import { COLOURS, frames } from './comic.draw'
  import drawn from './comic.json'
  import { ink } from './ink'

  $effect(() => { const { art, reach } = frames(settings.round); return ink({ ...art, ...drawn.art }, COLOURS, (name) => reach[name] ?? '0px') })
</script>

<div class="page"><i class="high"></i><i class="high swell"></i><i class="low"></i><i class="low swell"></i><i class="town"></i><i class="town now"></i><b class="rays"></b></div>

<style>
  .page { position: absolute; inset-block: 12px 15px; inset-inline: calc(var(--spine) + 2px) 16px; border: 1px solid #0000; border-image: var(--f-page); border-image-repeat: stretch; }
  .page::before { content: ''; position: absolute; z-index: 0; inset: 8px 8px 7px; background: var(--bg); }
  i { position: absolute; width: 420px; height: 320px; } .high { top: 5px; inset-inline-start: 7px; background: var(--i-high-a); } .low { bottom: 6px; inset-inline-end: 8px; background: var(--i-low-a); }
  .high.swell { background: var(--i-high-b); } .low.swell { background: var(--i-low-b); animation-delay: -4s; } .swell { animation: comic-swell 8s ease-in-out infinite alternate; }
  .town { inset-inline: 6px; bottom: 6px; width: auto; height: 150px; background: var(--i-town) 50% 100% repeat-x; } .town.now { background: var(--i-town-now) 50% 100% repeat-x; animation: comic-lamp 13s steps(1) infinite; }
  .rays { position: absolute; inset: 7px 9px 9px; opacity: 0; overflow: clip; } .rays::before { content: ''; position: absolute; inset: 0; border: 1px solid #0000; border-image: var(--i-rays) 1 fill / 1px / 0 stretch; }
  @keyframes -global-comic-swell { from { opacity: 0; } to { opacity: 1; } }
  @keyframes -global-comic-lamp { 0% { opacity: 1; } 38% { opacity: 0; } 71% { opacity: 1; } 84% { opacity: 0; } }
  :global([data-lite]) :is(.swell, .now) { animation: none; } :global([data-lite]) .swell { opacity: 0; }
</style>
