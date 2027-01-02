<script lang="ts">
  // Behind Parchment: an open book. Its left page is the contents, and its right one is an old map. Drawn by scripts/worlds/parchment.mjs, in the colours of parchment.css.
  import { onMount, tick, untrack } from 'svelte'
  import { app } from '../../lib/app.svelte'
  import { lite, still } from '../../lib/feel'
  import { ink, type Art } from './ink'
  import drawn from './parchment.json'

  const { art, map } = drawn
  const COLOURS = { ink: '--k-ink', pale: '--k-pale', soft: '--k-soft', edge: '--edge', page: '--surface', wash: '--k-wash', sheet: '--k-sheet', shade: '--k-shade', pour: '--pour', deep: '--k-deep', glint: '--k-glint', onpour: '--on-pour', focus: '--focus' }
  onMount(() => ink(art as Art, COLOURS, (name) => (/^(btn|over|down|pour)/.test(name) ? '5px 5px 8px' : /^plate/.test(name) ? '5px 11px 11px 5px' : /^(mark|scroll)/.test(name) ? '0px' : '5px')))

  let star = $state<SVGGElement>()
  let first = true
  // A new page turns over, and the compass swings round before it finds north again.
  function turn() {
    if (first) { first = false; return }
    if (still() || lite()) return
    const back = document.querySelector('.frame')?.classList.contains('up'), way = getComputedStyle(document.documentElement).direction === 'rtl' ? -1 : 1, main = document.querySelector('main')
    const at = (deg: number, o: number) => ({ transform: `perspective(1900px) rotateY(${deg * way}deg)`, opacity: o })
    main?.animate(back ? [at(-96, 1), { ...at(-22, 1), offset: 0.62 }, at(0, 0)] : [at(0, 1), { ...at(-72, 1), offset: 0.66 }, at(-97, 0.6)], { duration: back ? 330 : 400, easing: back ? 'cubic-bezier(.3,.6,.4,1)' : 'cubic-bezier(.45,.05,.55,.95)', pseudoElement: '::after' })
    star?.animate([0, back ? -34 : 34, back ? 21 : -21, back ? -11 : 11, back ? 5 : -5, 0].map((a) => ({ transform: `rotate(${a}deg)` })), { duration: 2200, easing: 'ease-out' })
  }
  $effect(() => { void app.view; untrack(() => void tick().then(turn)) })
</script>

<div class="leaf left"></div>
<div class="leaf right">
  <svg class="land" viewBox="0 -112 365 145"><path class="skin" d={map.land.skin} /><path d={map.land.lines} /><path d={map.land.fine} /></svg>
  <svg class="way" viewBox="-5 -90 495 125"><path d={map.way} /></svg>
  <svg class="worm" viewBox="-35 -100 300 125"><g><path class="skin" d={map.worm.skin} /><path class="skin" d={map.worm.holes} /><path d={map.worm.lines} /><path d={map.worm.fine} /></g><path d={map.worm.water} /></svg>
  <svg class="ship" viewBox="-70 -98 145 135"><g><path class="skin" d={map.ship.skin} /><path d={map.ship.lines} /><path d={map.ship.fine} /></g><path d={map.ship.water} /></svg>
  <svg class="rose" viewBox="-100 -122 200 222"><path d={map.rose.ring} /><g bind:this={star}>{#each [map.rose.small, map.rose.big] as s}<path class="skin" d={s.back} /><path d={s.star} /><path d={s.dark} />{/each}</g><path d={map.rose.lily} /></svg>
</div>
<div class="gutter"></div>

<style>
  .leaf { position: absolute; inset-block: 9px 12px; border: 1px solid #0000; border-image: var(--f-leaf); }
  .left { inset-inline-start: 11px; width: calc(var(--spine) - 11px); } .right { inset-inline: var(--spine) 12px; }
  /* The edges of the pages underneath. */
  .leaf::before, .leaf::after { content: ''; position: absolute; z-index: -1; inset: 3px -4px -4px; background: var(--b-under); border: 1px solid #0000; border-image: var(--f-leaf); } .leaf::after { z-index: -2; inset: 6px -7.500px -7px; }
  .gutter { position: absolute; inset-block: 9px 12px; inset-inline-start: calc(var(--spine) - 46px); width: 100px; background: linear-gradient(90deg, #0000, var(--b-fold) 44%, var(--b-crease) 46%, var(--b-crease) 46.800%, var(--b-fold) 49%, #0000); }
  svg { position: absolute; overflow: visible; fill: var(--b-map); } .skin { fill: var(--b-page); }
  .land { bottom: 96px; inset-inline-start: 30px; width: clamp(170px, 23vw, 350px); } .way { bottom: 22%; inset-inline-start: 27%; width: 38%; fill: var(--b-way); }
  .ship { top: 41%; inset-inline-start: 3.5%; width: clamp(86px, 10vw, 165px); } .worm { top: 12%; inset-inline-end: 5%; width: clamp(160px, 20vw, 310px); } .rose { bottom: 88px; inset-inline-end: 24px; width: clamp(130px, 15vw, 230px); }
  .ship g { transform-origin: 0 10px; animation: rock 7s ease-in-out infinite alternate; } @keyframes rock { from { transform: rotate(-2.200deg) translateY(1px); } to { transform: rotate(2.200deg) translateY(-1px); } }
  .worm g { animation: dive 6.500s ease-in-out infinite alternate; } @keyframes dive { from { transform: translateY(0); } to { transform: translateY(5px); } }
  :global([data-lite]) :is(.ship g, .worm g) { animation: none; }
</style>
