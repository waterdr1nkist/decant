<script lang="ts">
  // Behind Star Atlas: the plate the page is printed on. The northern sky with its pole in the middle of the page, and an astrolabe standing partly off the
  // edge, whose net and rule turn to a new position with every page. Drawn by scripts/worlds/atlas.mjs, in the colours of atlas.css.
  import { onMount } from 'svelte'
  import drawn from './atlas.json'
  import { ink, type Art } from './ink'
  import { ondone, onpage } from './moves.svelte'

  const { chart, astrolabe: a, art } = drawn
  const COLOURS = { plate: '--a-dial', sheet: '--a-sheet', ink: '--a-ink', gold: '--a-gold', line: '--a-line', pour: '--pour', onpour: '--on-pour', leaf: '--a-leaf', shade: '--a-shade', deep: '--a-deep', pale: '--a-pale', dark: '--a-dark', rim: '--a-rim' }
  onMount(() => ink(art as Art, COLOURS, () => '0px'))

  let wide = $state(innerWidth), high = $state(innerHeight), turn = $state(0), comet = $state<HTMLElement>()
  /** How large a unit of the chart is. It always reaches the corners. */
  const k = $derived(Math.max(0.92, (1.12 * Math.hypot((wide - 270) / 2, high / 2)) / 600)), r = $derived(Math.max(230, Math.min(620, high * 0.46, wide * 0.36)))
  onpage((back) => (turn += back ? -1 : 1))
  // A file is ready: one star falls across the chart, towards the tool that made it.
  ondone(() => {
    const from = [wide * 0.96, high * 0.03], to = [wide * 0.3, high * 0.4], at = `rotate(${Math.atan2(to[1] - from[1], to[0] - from[0])}rad)`, step = (t: number, long: number) => ({ transform: `translate(${from[0] + (to[0] - from[0]) * t}px, ${from[1] + (to[1] - from[1]) * t}px) ${at} scaleX(${long})` })
    comet?.animate([{ ...step(0, 0.1), opacity: 0 }, { ...step(0.25, 0.8), opacity: 1, offset: 0.2 }, { ...step(0.72, 1), opacity: 1, offset: 0.66 }, { ...step(1, 0.15), opacity: 0 }], { duration: 900, easing: 'cubic-bezier(.35,.1,.55,1)' })
  })
</script>

<svelte:window bind:innerWidth={wide} bind:innerHeight={high} />

<div class="plate">
  <div class="sky">
  <svg class="chart" viewBox="-700 -700 1400 1400" style:width="{1400 * k}px">
    <g class="grid"><path d={chart.grid.hours} /><path d={chart.grid.circles} /><path class="tropic" d={chart.grid.tropic} /><path class="equator" d={chart.grid.equator} /><path class="road" d={chart.grid.ecliptic} /></g>
    <path class="numbers" d={chart.grid.numbers} /><path class="way" d={chart.galaxy} /><path class="lines" d={chart.lines} />
    <path class="star" d={chart.stars.small} /><path class="star" d={chart.stars.bright} /><path class="halo" d={chart.stars.halo} />
    {#each chart.letters as [x, y, l]}<text {x} y={+y + 3}>{l}</text>{/each}
  </svg>
  {#each chart.twinkle as [x, y, big], n}<i class="glint" style="--x:{x * k}px;--y:{y * k}px;--s:{big * k * 4.6}px;animation-delay:{-n * 2.3}s;animation-duration:{5.5 + (n % 5) * 1.3}s"></i>{/each}
  </div>
  <div class="astrolabe" style:--r="{r}px">
    <svg viewBox="-360 -360 720 720">
      <path class="limb" d={a.limb.body} /><circle class="sheet" r="300" /><path class="fine" d={a.plate.heights + a.plate.ways + a.plate.night} /><path class="firm" d={a.plate.tens + a.plate.circles + a.plate.cross} />
      <path class="mark" d={a.limb.ticks} /><path class="mark rings" d={a.limb.fives + a.limb.rings} /><path class="mark edge" d={a.limb.edge} /><path class="number" d={a.limb.numbers} />
    </svg>
    <svg viewBox="-360 -360 720 720" class="turns" style:rotate="{30 + turn * 23}deg">
      <g class="under"><path style="stroke-width:14.8" d={a.net.wide} /><path style="stroke-width:9.8" d={a.net.thin} /><path style="stroke-width:1.9" d={a.net.flames} /></g>
      <g class="over"><path style="stroke-width:12.6" d={a.net.wide} /><path style="stroke-width:7.6" d={a.net.thin} /></g><path class="brass" d={a.net.flames} /><path class="mark" d={a.net.signs + a.net.lines} /><path class="number" d={a.net.stars} />
    </svg>
    <svg viewBox="-360 -360 720 720" class="turns" style:rotate="{-62 - turn * 31}deg">
      <path class="brass edge" d={a.rule.bar} /><path class="mark" d="{a.rule.marks}M-300 0H300" /><path class="brass edge" d={a.rule.boss} /><path class="mark" d={a.rule.rose} /><path class="number" d={a.rule.pin} />
    </svg>
  </div>
  <i class="comet" bind:this={comet}></i>
</div>
<div class="neat"><i></i><i></i></div>

<style>
  .plate { position: absolute; inset: 12px; overflow: clip; }
  .sky { position: absolute; inset: 0; } .chart { position: absolute; left: calc((100vw + var(--a-side) - 0.7em - 12px) / 2 - 12px); top: calc((100vh + 2.9em) / 2 - 12px); translate: -50% -50%; aspect-ratio: 1; max-width: none; fill: none; }
  :global(:dir(rtl)) .chart { left: calc((100vw - var(--a-side) + 0.7em + 12px) / 2 - 12px); }
  .chart path { vector-effect: non-scaling-stroke; } .grid path { stroke: var(--a-grid); stroke-width: 0.8; } .grid .tropic { stroke: var(--a-eq); stroke-dasharray: 7 5; } .grid .equator { stroke: var(--a-eq); } .grid .road { stroke: var(--a-road); }
  .numbers { fill: var(--a-eq); } .way { stroke: var(--a-way); stroke-width: 1.5; stroke-linecap: round; } .lines { stroke: var(--a-join); stroke-width: 0.9; } .star { fill: var(--a-star); } .halo { stroke: var(--a-star); stroke-width: 0.8; }
  text { fill: var(--a-star); font: italic 11px 'Sitka Banner', Georgia, serif; text-anchor: middle; opacity: 0.85; }
  /* A long thin gleam over each of the brightest stars, which comes and goes. */
  .glint { position: absolute; left: calc((100vw + var(--a-side) - 0.7em - 12px) / 2 - 12px + var(--x)); top: calc((100vh + 2.9em) / 2 - 12px + var(--y)); width: var(--s); height: var(--s); margin: calc(var(--s) / -2); background: var(--a-gleam); clip-path: polygon(50% 0, 51.800% 48.200%, 100% 50%, 51.800% 51.800%, 50% 100%, 48.200% 51.800%, 0 50%, 48.200% 48.200%); opacity: 0.35; animation: atlas-twinkle 6s ease-in-out infinite; }
  @keyframes atlas-twinkle { 0%, 100% { opacity: 0.1; transform: scale(0.55); } 50% { opacity: 0.9; transform: scale(1); } }
  .astrolabe { position: absolute; inset-inline-end: calc(var(--r) * -0.84); bottom: calc(var(--r) * -0.86); width: calc(var(--r) * 2.07); aspect-ratio: 1; }
  .astrolabe svg { position: absolute; inset: 0; width: 100%; height: 100%; fill: none; } .astrolabe path { vector-effect: non-scaling-stroke; } .under path, .over path { vector-effect: none; stroke-linejoin: round; }
  .turns { transition: rotate 1.15s var(--heavy); }
  .limb { fill: var(--a-limb); } .sheet { fill: var(--a-tympan); } .fine { stroke: var(--a-fine); stroke-width: 0.7; } .firm { stroke: var(--a-fine); stroke-width: 1.2; } .mark { stroke: var(--a-cut); stroke-width: 0.7; } .rings { stroke-width: 1; } .edge { stroke: var(--a-cut); stroke-width: 1.5; } .number { fill: var(--a-cut); }
  .under { stroke: var(--a-cut); } .under path:last-child { fill: none; } .over { stroke: var(--a-brass); } .brass { fill: var(--a-brass); }
  .comet { position: absolute; left: -210px; top: -7px; width: 210px; height: 14px; transform-origin: 100% 50%; opacity: 0; background: linear-gradient(90deg, #0000, var(--a-gleam)) 0 50% / 190px 2px no-repeat; } .comet::after { content: ''; position: absolute; right: 0; top: -5px; width: 24px; height: 24px; background: var(--a-gleam); clip-path: polygon(50% 0, 57% 43%, 100% 50%, 57% 57%, 50% 100%, 43% 57%, 0 50%, 43% 43%); }
  /* The edge of the plate, with a bar for every other degree. */
  .neat { --bar: var(--a-neat); position: absolute; inset-block: 5px; inset-inline: 30px 5px; border: 1px solid var(--bar); background: repeating-linear-gradient(90deg, var(--bar) 0 14px, #0000 0 28px) 0 0 / 100% 3px no-repeat, repeating-linear-gradient(90deg, var(--bar) 0 14px, #0000 0 28px) 0 100% / 100% 3px no-repeat, repeating-linear-gradient(var(--bar) 0 14px, #0000 0 28px) 0 0 / 3px 100% no-repeat, repeating-linear-gradient(var(--bar) 0 14px, #0000 0 28px) 100% 0 / 3px 100% no-repeat; }
  .neat::before { content: ''; position: absolute; inset: 3px; border: 1px solid var(--bar); }
  .neat i { position: absolute; inset-inline-end: -5px; width: 15px; height: 15px; background: var(--i-speck) center / 11px no-repeat, var(--bg); border: 1px solid var(--bar); } .neat i:first-child { top: -5px; } .neat i:last-child { bottom: -5px; }
  :global([data-lite]) .glint { animation: none; } :global([data-lite]) .turns { transition: none; }
</style>
