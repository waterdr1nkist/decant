<script lang="ts">
  // Behind Stained Glass: a stone wall, and the light two windows throw on it. Drawn by scripts/worlds/stained.mjs, in the colours of stained.css.
  import { onMount } from 'svelte'
  import { ink, type Art } from './ink'
  import drawn from './stained.json'
  const COLOURS = { lead: '--lead', came: '--came', wire: '--wire', clear: '--clear', dim: '--dim', joint: '--joint', pour: '--pour', g1: '--g1', g2: '--g2', g3: '--g3', g4: '--g4', g5: '--g5', g6: '--g6', g7: '--g7', g8: '--g8' }
  onMount(() => ink(drawn.art as Art, COLOURS, (name) => ({ came: '2px', thick: '3px' })[name] ?? '0px'))
</script>

<div class="wall"></div>
<svg class="cast" viewBox="0 0 1060 620" preserveAspectRatio="xMinYMin slice">
  <defs><filter id="soft" x="-5%" y="-5%" width="110%" height="110%"><feGaussianBlur stdDeviation="7" /></filter></defs>
  <g filter="url(#soft)">{#each drawn.cast as p}<path d={p.d} style="fill:var(--g{p.c})" />{/each}</g>
</svg>
<div class="corner"></div>

<style>
  .wall { position: absolute; inset: 0; background: var(--i-wall) 0 0 / 420px 232px; }
  .cast { position: absolute; top: 3%; inset-inline-start: 24%; width: 88%; height: 104%; opacity: var(--sun); animation: clouds 17s ease-in-out infinite alternate; } @keyframes clouds { 0%, 20% { opacity: calc(var(--sun) * 0.62); } 60%, 100% { opacity: var(--sun); } }
  .corner { position: absolute; inset: 0; background: radial-gradient(120% 100% at 30% 30%, #0000 50%, var(--gloom)); }
  :global([data-lite]) .cast { animation: none; }
</style>
