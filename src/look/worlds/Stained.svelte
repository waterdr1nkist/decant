<script lang="ts">
  // Behind Stained Glass: a limestone wall, and the sidebar's own window thrown across it by the sun, pane by pane and as long as the light is low.
  // The pane you're using throws the brightest patch, which goes wherever you go. Colours are in stained.css, and the loose pieces in scripts/worlds/stained.mjs.
  import { onMount } from 'svelte'
  import { still } from '../../lib/feel'
  import { ink, type Art } from './ink'
  import { onpage } from './moves.svelte'
  import { hue } from './stained.cut'
  import { glass } from './StainedFront.svelte'
  import drawn from './stained.json'
  const COLOURS = { lead: '--lead', came: '--came', shine: '--gloss-lead', bevel: '--bevel', milk: '--milk-2', clear: '--milk-1', dim: '--milk-3', joint: '--joint', rock1: '--rock-1', rock2: '--rock-2', pour: '--pour', ruby: '--ruby', cobalt: '--cobalt', azure: '--azure', emerald: '--emerald', violet: '--violet', honey: '--honey' }
  onMount(() => ink(drawn.art as Art, COLOURS, (name) => ({ came: '2px', press: '2px', thick: '6px' })[name] ?? '0px'))

  // ---- the window, as the sun throws it: wider than it is, and leaning away, so its arch and its rose land where a page has room for them
  const LEAN = 0.4, FALL = 0.05
  const cut = $derived(glass.cut), wide = $derived(cut?.plan.slim ? 3.6 : 1.9), lies = $derived(cut ? `transform:matrix(${wide}, ${wide * FALL}, ${-LEAN}, 1, ${LEAN * cut.plan.h}, 0)` : '')
  const arch = $derived.by(() => { if (!cut) return ''; const { w, h, head } = cut.plan, e = 16, r = ((w / 2 - e) ** 2 + (head - e) ** 2) / (w - 2 * e); return `M${e} ${h - e}V${head}A${r} ${r} 0 0 1 ${w / 2} ${e}A${r} ${r} 0 0 1 ${w - e} ${head}V${h - e}z` })
  const petals = $derived.by(() => { if (!cut) return []; const { x, y, r } = cut.plan.eye; return Array.from({ length: 8 }, (_, i) => { const a = ((i + 0.5) * Math.PI) / 4; return [x + Math.cos(a) * r * 1.72, y + Math.sin(a) * r * 1.72, r * 0.58] }) })
  const panes = $derived(cut?.panes.map((p) => ({ ...p, dy: p.listed ? cut.plan.list!.box.y : 0 })) ?? []), lit = $derived(panes.find((p) => p.id === glass.here) ?? null)
  // The bright patch slides from the pane that was lit to the one that is.
  let patch: SVGElement | undefined = $state(), was: readonly number[] | null = null, sweep: HTMLElement
  $effect(() => {
    if (!lit || !patch) return
    const y = lit.y + lit.dy, at = [lit.x * wide - y * LEAN, lit.x * wide * FALL + y] as const, from = was
    was = at
    if (from && !still() && Math.hypot(from[0] - at[0], from[1] - at[1]) > 4) patch.animate({ transform: [`translate(${from[0] - at[0]}px, ${from[1] - at[1]}px)`, 'none'] }, { duration: 420, easing: 'cubic-bezier(0.22, 0.9, 0.24, 1)' })
  })
  // A page comes in with a bar of light that crosses the wall from the window.
  onpage(() => { sweep.animate({ transform: ['translateX(-70%) rotate(14deg)', 'translateX(250%) rotate(14deg)'], opacity: [0, 1, 1, 0] }, { duration: 560, easing: 'cubic-bezier(0.3, 0.3, 0.4, 1)' }) })
</script>

<div class="wall"></div>
{#if cut}
  <div class="throw">
    <svg class="cast"><g style={lies}><path class="day" d={arch} /><path class="leaf" d={arch} style="clip-path:inset(0 0 {cut.plan.h - cut.plan.head * 0.72 - 16}px 0)" /><circle class="day" cx={cut.plan.eye.x} cy={cut.plan.eye.y} r={cut.plan.eye.r * 2.5} />
      {#each petals as [x, y, r], i (i)}<circle cx={x} cy={y} {r} style="fill:var(--{i % 2 ? 'ruby' : 'cobalt'})" />{/each}{#each panes as p (p.id)}<path d={p.d} transform="translate(0 {p.dy})" style="fill:color-mix(in oklab, var(--{hue(p.id)}), #fff var(--tint))" />{/each}</g></svg>
    {#if lit}<svg class="patch" bind:this={patch}><g style={lies}><path d={lit.d} transform="translate(0 {lit.dy})" /></g></svg>{/if}
  </div>
{/if}
<div class="way"><div class="sweep" bind:this={sweep}></div></div>
<div class="corner"></div>

<style>
  .wall { position: absolute; inset: 0; background: linear-gradient(100deg, var(--near), #0000 46%), var(--i-wall) 0 0 / 1120px 624px; }
  .throw { position: absolute; top: 0; inset-inline-start: calc(17em + 92px); width: 100%; height: 100%; } :is(.throw, .way):dir(rtl) { scale: -1 1; } .way { position: absolute; inset: 0; }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; }
  .cast { opacity: var(--sun); filter: blur(5px); animation: stained-clouds 47s ease-in-out infinite; } .patch { filter: blur(6px); } .patch path { fill: var(--spill); } .day { fill: color-mix(in oklab, var(--pour), #fff 72%); } .leaf { fill: var(--teal); opacity: 0.8; }
  .sweep { position: absolute; inset-block: -20%; left: 0; width: 42%; opacity: 0; background: linear-gradient(90deg, #0000, var(--spill) 46%, #fff3 52%, #0000); }
  .corner { position: absolute; inset: 0; background: radial-gradient(130% 110% at 24% 24%, #0000 48%, var(--dusk)); }
  :global([data-lite]) .cast { animation: none; filter: none; opacity: calc(var(--sun) * 0.5); } :global([data-lite]) .patch { filter: none; opacity: 0.5; }
</style>
