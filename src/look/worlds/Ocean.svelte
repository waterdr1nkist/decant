<script lang="ts">
  // Behind Ocean: sunlight through the water, kelp and coral, and something swimming by. Fish by day, jellyfish at night. Drawn by scripts/worlds/ocean.mjs.
  import { untrack } from 'svelte'
  import { app } from '../../lib/app.svelte'
  import { lite, still } from '../../lib/feel'
  import { tone } from '../../lib/settings.svelte'
  import art from './ocean.json'

  const night = $derived(tone() === 'dark' || tone() === 'oled')
  /** Bubbles: [across %, where it rests %, px, seconds, how far along it starts]. */
  const AIR = [[6, 34, 9, 19, 0.2], [13, 72, 16, 15, 0.62], [21, 18, 7, 23, 0.9], [34, 58, 11, 18, 0.4], [44, 84, 7, 24, 0.05], [52, 30, 13, 16, 0.75], [63, 66, 8, 21, 0.33], [71, 12, 10, 19, 0.55], [79, 48, 19, 13, 0.12], [87, 78, 9, 20, 0.84], [94, 26, 12, 17, 0.47]]
  let air = $state<HTMLElement>()
  let calm: ReturnType<typeof setTimeout>
  // Another page stirs up the water: the bubbles hurry to the top, and slow down again.
  function stir() {
    if (!air || still() || lite()) return
    const all = air.getAnimations({ subtree: true })
    clearTimeout(calm)
    const go = (rates: number[]) => { const [now, ...rest] = rates; for (const a of all) a.updatePlaybackRate(now); if (rest.length) calm = setTimeout(go, 110, rest) }
    go([8, 10, 8, 6, 4, 2.8, 1.9, 1.3, 1])
  }
  $effect(() => { void app.view; untrack(stir); return () => clearTimeout(calm) })
</script>

<div class="sun">{#each [0, 1, 2, 3, 4] as i}<i style="--i:{i}"></i>{/each}</div>
<div class="floor"><i></i><i></i></div>
{#if night}
  <svg class="deep one" viewBox="-60 -50 120 190">{@render jelly(art.jelly[0])}</svg>
  <svg class="deep two" viewBox="-60 -50 120 190">{@render jelly(art.jelly[1])}</svg>
{:else}
  <svg class="school" viewBox="-10 -70 320 140">{#each art.school as [x, y, k]}<g transform="translate({x} {y}) scale({k})"><path class="fish" d={art.fish} /><path class="fin" d={art.fins} /><path class="gill" d={art.gill} /><circle class="eye" cx="8.500" cy="-2.200" r="1.700" /></g>{/each}</svg>
{/if}
<svg class="weed left" viewBox="0 -350 200 350">{#each art.left as d, i}<path class="k{i}" {d} />{/each}</svg>
<svg class="weed right" viewBox="0 -290 160 290">{#each art.right as d, i}<path class="k{i}" {d} />{/each}</svg>
<svg class="reef" viewBox="0 -210 290 210">{#each art.coral as d, i}<path class="c{i}" {d} />{/each}</svg>
<div class="air" bind:this={air}>{#each AIR as [x, y, s, t, at]}<i style="left:{x}%;top:{y}%;--y:{y};--s:{s}px;--t:{t}s;--at:{-at * t}s"><b></b></i>{/each}</div>

{#snippet jelly(j: { bell: string; arms: string; ribs: string })}<path class="arms" d={j.arms} /><path class="bell" d={j.bell} /><path class="ribs" d={j.ribs} />{/snippet}

<style>
  .sun, .floor, .air { position: absolute; inset: 0; }
  .sun i { position: absolute; top: -12%; left: calc(4% + var(--i) * 19%); width: calc(9% + var(--i) * 1.5%); height: 96%; transform-origin: 50% 0; background: linear-gradient(var(--s-ray), #0000 88%); transform: skewX(-20deg); opacity: 0.75; animation: shaft calc(9s + var(--i) * 2.3s) calc(var(--i) * -4s) ease-in-out infinite alternate; }
  @keyframes shaft { from { transform: translateX(-3vw) skewX(-24deg); opacity: 0.35; } to { transform: translateX(3vw) skewX(-16deg); opacity: 0.9; } }
  .floor { mask: linear-gradient(#000, #0005 42%, #0000 78%); } .floor i { position: absolute; inset: -310px -430px; background: var(--s-light); mask: var(--light) 0 0 / 420px 300px; opacity: 0.55; animation: drift 34s linear infinite; }
  .floor i + i { mask-size: 630px 450px; inset: -460px -640px; opacity: 0.4; animation: drift-2 47s linear infinite; }
  @keyframes drift { to { transform: translate(420px, 300px); } } @keyframes drift-2 { to { transform: translate(-630px, 450px); } }
  .school { position: absolute; top: 24%; left: 58%; width: clamp(190px, 21vw, 340px); animation: pass 64s -20s linear infinite; }
  @keyframes pass { from { transform: translateX(62vw); } to { transform: translateX(-92vw) translateY(7vh); } }
  .fish { fill: var(--s-fish); } .fin { fill: var(--s-fish-2); } .gill { fill: none; stroke: var(--s-fish-2); stroke-width: 1.3; } .eye { fill: var(--s-eye); }
  .deep { position: absolute; width: clamp(110px, 13vw, 210px); overflow: visible; } .one { right: 11%; top: 17%; animation: rise 15s ease-in-out infinite alternate; } .two { left: 22%; top: 42%; width: clamp(70px, 8vw, 130px); animation: rise 19s -8s ease-in-out infinite alternate-reverse; }
  @keyframes rise { from { transform: translate(-12px, 34px) rotate(-5deg); } to { transform: translate(18px, -38px) rotate(6deg); } }
  .bell { fill: var(--s-jelly); stroke: var(--s-jelly-2); stroke-width: 1.4; transform-origin: 0 0; animation: pulse 3.8s ease-in-out infinite; } @keyframes pulse { 50% { transform: scale(0.93, 1.06); } } .arms { fill: var(--s-jelly-2); opacity: 0.55; } .ribs { fill: none; stroke: var(--s-jelly-2); stroke-width: 1.2; }
  .weed, .reef { position: absolute; bottom: 74px; overflow: visible; } .left { left: -14px; height: min(46vh, 430px); } .right { right: 128px; height: min(34vh, 320px); scale: -1 1; } .reef { right: -34px; height: min(25vh, 240px); }
  .weed path { fill: var(--s-weed); transform-box: fill-box; transform-origin: 50% 100%; animation: give 8s ease-in-out infinite alternate; } .weed .k1 { fill: var(--s-weed-2); animation-duration: 6.6s; animation-delay: -3s; } .weed .k2 { fill: var(--s-weed-3); animation-duration: 5.4s; animation-delay: -1.5s; }
  @keyframes give { from { transform: skewX(-3.5deg) rotate(-1deg); } to { transform: skewX(4.5deg) rotate(1.2deg); } }
  .c0 { fill: var(--s-coral); } .c1 { fill: var(--s-coral-2); }
  .air i, .air b { display: block; width: var(--s); height: var(--s); } .air i { position: absolute; animation: up var(--t) var(--at) linear infinite; }
  @keyframes up { from { transform: translateY(calc(102vh - 1vh * var(--y))); } to { transform: translateY(calc(-1vh * var(--y) - 40px)); } }
  .air b { border-radius: 50%; background: radial-gradient(circle at 32% 28%, var(--s-gleam) 0 9%, #0000 24%), radial-gradient(circle, #0000 58%, var(--s-rim) 92%); box-shadow: inset 0 0 0 1px var(--s-rim); animation: wobble calc(var(--t) * 0.15) ease-in-out infinite alternate; }
  @keyframes wobble { from { transform: translateX(-7px) scale(1, 0.94); } to { transform: translateX(7px) scale(0.95, 1); } }
  :global([data-lite]) :is(.sun i, .floor i, .school, .deep, .bell, .weed path, .air i, .air b) { animation: none; }
</style>
