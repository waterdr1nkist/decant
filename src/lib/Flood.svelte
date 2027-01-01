<script lang="ts">
  // While files are held over the window, liquid rises from the bottom and swells towards them.
  // The blur and contrast in the filter are what make the swell join the surface like one liquid.
  import { fade } from 'svelte/transition'
  import { app } from './app.svelte'
  import { still } from './feel'
  let { text }: { text: string } = $props()
  let el = $state<HTMLElement>()
  const spot = $derived.by(() => {
    const r = el?.getBoundingClientRect()
    return r ? { x: app.pointer.x - r.left, up: Math.max(0, r.bottom - app.pointer.y), h: r.height } : null
  })
  /** The nearer the files are, the more it reaches for them. */
  const reach = $derived(spot ? 40 + Math.min(spot.up, spot.h) * 0.22 : 0)
  const rise = (_: Element) => (still() ? { duration: 0 } : { duration: 200, css: (t: number, u: number) => `opacity:${t};transform:translateY(${u * u * 60}%)` })
</script>

<div class="flood" bind:this={el} aria-hidden="true">
  <svg width="0" height="0"><filter id="goo" color-interpolation-filters="sRGB"><feGaussianBlur stdDeviation="16" /><feColorMatrix values="1 0 0 0 0  0 1 0 0 0  0 0 1 0 0  0 0 0 26 -11" /></filter></svg>
  <div class="tint" transition:rise><div class="sea">
    <i class="wave"></i>
    {#if spot}<i class="swell" style="transform:translate({spot.x}px, {-reach}px)"></i>{/if}
  </div></div>
</div>
<p class="lg-thick" role="status" out:fade={{ duration: still() ? 0 : 80 }}>{text}</p>

<style>
  .flood { position: absolute; z-index: 20; inset: 0; pointer-events: none; overflow: hidden; }
  .tint { position: absolute; inset: 0; }
  .sea { position: absolute; inset: 0 -40px; filter: url(#goo); opacity: 0.34; }
  :global(:is([data-solid], [data-lite])) .sea { filter: none; }
  .wave { position: absolute; left: 0; right: -240px; bottom: -40px; height: calc(22% + 40px); background: var(--pour); border-radius: 0; animation: roll 2.4s linear infinite;
    mask: radial-gradient(70px 26px at 60px 0, transparent 97%, #000) 0 0 / 120px 100%; }
  .swell { position: absolute; left: -60px; bottom: -40px; width: 200px; height: calc(22% + 40px); border-radius: 100px 100px 0 0; background: var(--pour); transition: transform 0.24s var(--settle); }
  @keyframes roll { to { translate: -120px 0; } }
  p { position: absolute; z-index: 21; left: 50%; bottom: 6.4em; translate: -50% 0; padding: 0.6em 1.3em; border-radius: calc(var(--round) * 0.7 + 0.5em); font: 600 1.25em/1.3 var(--display); pointer-events: none; animation: up 0.2s var(--spring); }
  @keyframes up { from { opacity: 0; translate: -50% 14px; } }
</style>
