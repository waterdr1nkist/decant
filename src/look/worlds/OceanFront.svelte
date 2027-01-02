<script lang="ts">
  // The water the tools float on: three rows of waves, each slower and paler than the one before it.
  // When another tool is chosen, its bubble comes up through them, the one before bursts where it was, and a swell runs out both ways and lifts the others.
  import { onMount } from 'svelte'
  import { onpage } from './moves.svelte'

  let root = $state<HTMLElement>(), ring = $state<HTMLElement>(), spray = $state<HTMLElement>()
  let hills = $state<HTMLElement[]>([])
  /** The tool that was chosen last. Its place is asked for when it's needed, since the bar may have been laid out anew by then. */
  let was: Element | null = null
  const bar = () => root?.closest<HTMLElement>('nav') ?? null, chosen = (nav: HTMLElement) => nav.querySelector('.tray .here')
  onMount(() => { const nav = bar(); if (nav) was = chosen(nav) })

  onpage(() => {
    const nav = bar(), here = nav && chosen(nav), last = was
    if (!nav) return
    was = here
    const n = nav.getBoundingClientRect(), size = parseFloat(getComputedStyle(nav, '::before').width) || 52
    /** The middle of the bubble over a tool, in the bar's own pixels. */
    const spot = (b: Element) => { const r = b.getBoundingClientRect(); return [r.x - n.x + r.width / 2, r.y - n.y - 14 + size / 2] }
    if (last?.isConnected && last !== here) burst(spot(last), size / 2)
    if (here) { surface(nav, size); swell(nav, n, spot(here)[0]) }
  })

  function surface(nav: HTMLElement, size: number) {
    // It doesn't slide along: it goes under, and comes up where it's wanted. What slides it in the other styles is called off.
    for (const a of nav.getAnimations({ subtree: true })) if (a.effect instanceof KeyframeEffect && a.effect.target === nav && a.effect.pseudoElement === '::before') a.cancel()
    nav.animate([
      { transform: `translateY(${size * 0.72}px) scale(0.3)`, opacity: 0, easing: 'cubic-bezier(0.2, 0.7, 0.35, 1)' },
      { opacity: 1, offset: 0.1 },
      { transform: `translateY(${size * -0.2}px) scale(0.92, 1.13)`, offset: 0.36, easing: 'ease-in-out' },
      { transform: `translateY(${size * 0.07}px) scale(1.09, 0.91)`, offset: 0.58, easing: 'ease-in-out' },
      { transform: `translateY(${size * -0.025}px) scale(0.975, 1.025)`, offset: 0.79, easing: 'ease-in-out' },
      { transform: 'none' },
    ], { pseudoElement: '::before', duration: 480 })
  }
  /** The old one bursts: a ring that widens, and drops that fall back. */
  function burst([x, y]: number[], r: number) {
    const at = `translate(${x}px, ${y}px)`
    ring?.animate([{ transform: `${at} scale(1)`, opacity: 0.95 }, { transform: `${at} scale(1.5)`, opacity: 0 }], { duration: 280, easing: 'cubic-bezier(0.1, 0.6, 0.4, 1)' })
    for (const [i, d] of [...(spray?.children ?? [])].entries()) {
      const a = ((-172 + i * 27.3 + (Math.random() - 0.5) * 15) * Math.PI) / 180, out = 17 + (i % 3) * 9 + Math.random() * 9, k = 1 - (i % 3) * 0.24, dx = Math.cos(a), dy = Math.sin(a)
      d.animate([
        { transform: `${at} translate(${dx * r}px, ${dy * r}px) scale(${k})`, opacity: 1, easing: 'cubic-bezier(0.15, 0.6, 0.5, 1)' },
        { transform: `${at} translate(${dx * (r + out)}px, ${dy * (r + out) - 5}px) scale(${k * 0.9})`, opacity: 1, offset: 0.48, easing: 'cubic-bezier(0.5, 0, 0.9, 0.6)' },
        { transform: `${at} translate(${dx * (r + out * 1.35)}px, ${dy * (r + out) + 40}px) scale(${k * 0.5})`, opacity: 0 },
      ], { duration: 430 + (i % 3) * 50 })
    }
  }
  /** The swell sets off from under the new one, and the tools ride over it in turn. */
  function swell(nav: HTMLElement, n: DOMRect, x: number) {
    for (const [i, h] of hills.entries()) {
      const way = i % 2 ? 1 : -1, row = i >> 1, far = [560, 470, 400][row]
      h.animate([
        { transform: `translateX(${x + way * 20}px) scale(0.5, 0)`, easing: 'cubic-bezier(0.2, 0.7, 0.6, 1)' },
        { transform: `translateX(${x + way * far * 0.3}px) scale(0.85, 1)`, offset: 0.26, easing: 'cubic-bezier(0.3, 0.35, 0.6, 1)' },
        { transform: `translateX(${x + way * far}px) scale(1.5, 0)` },
      ], { duration: [1150, 1000, 880][row], delay: 40 })
    }
    for (const b of nav.querySelectorAll<HTMLElement>('.tray button:not(.here)')) {
      const at = b.getBoundingClientRect(), far = Math.abs(at.x - n.x + at.width / 2 - x), lift = 8 * Math.exp(-far / 300)
      if (lift > 0.7) b.animate([{ transform: 'none', easing: 'ease-out' }, { transform: `translateY(${-lift}px)`, offset: 0.34, easing: 'ease-in-out' }, { transform: `translateY(${lift * 0.42}px)`, offset: 0.68, easing: 'ease-in-out' }, { transform: 'none' }], { duration: 560, delay: 60 + far * 0.62 })
    }
  }
</script>

<div class="sea" bind:this={root}>
  <i class="a"></i><b class="a" bind:this={hills[0]}></b><b class="a" bind:this={hills[1]}></b>
  <i class="b"></i><b class="b" bind:this={hills[2]}></b><b class="b" bind:this={hills[3]}></b>
  <i class="c"></i><b class="c" bind:this={hills[4]}></b><b class="c" bind:this={hills[5]}></b>
  <div class="ring" bind:this={ring}></div>
  <div class="spray" bind:this={spray}>{#each { length: 7 }}<u></u>{/each}</div>
</div>

<style>
  /* The rows are wider than the window, so that they can roll for ever. What's over the edge is cut off here, all but the crests. */
  .sea { position: absolute; inset: -60px 0 0; overflow: clip; }
  i { position: absolute; inset: 0 -340px 0; transform: translateX(-20px); }
  i.a { top: 35px; background: var(--w-1); mask: var(--swell) 0 0 / 330px 24px repeat-x, linear-gradient(#000, #000) 0 23px / 100% 40px no-repeat; animation: roll-a 17s linear infinite; }
  i.b { top: 43px; background: var(--w-2); mask: var(--wave) 90px 0 / 240px 18px repeat-x, linear-gradient(#000, #000) 0 17px / 100% 40px no-repeat; animation: roll-b 12s linear infinite; }
  i.c { top: 54px; background: linear-gradient(var(--w-3), var(--w-4)); mask: var(--wave) 0 0 / 240px 16px repeat-x, linear-gradient(#000, #000) 0 15px / 100% 100% no-repeat; animation: roll-c 9s linear infinite; }
  @keyframes roll-a { to { transform: translateX(310px); } } @keyframes roll-b { from { transform: translateX(220px); } to { transform: translateX(-20px); } } @keyframes roll-c { to { transform: translateX(220px); } }
  :global([data-lite]) i { animation: none; }
  /* A hill of water in the colour of its row. It's flat, and so not there, until something sends it off. */
  b { position: absolute; left: -110px; width: 220px; height: 34px; transform: scaleY(0); transform-origin: 50% 100%; clip-path: path('M0 34C52 34 62 0 110 0S168 34 220 34z'); }
  b.a { top: 27px; background: var(--w-1); } b.b { top: 34px; background: var(--w-2); } b.c { top: 41px; background: var(--w-3); }
  .ring { position: absolute; left: -1.85em; top: calc(60px - 1.85em); width: 3.7em; height: 3.7em; border: 2.5px solid var(--pour); border-radius: 50%; opacity: 0; }
  .spray u { position: absolute; left: -5px; top: 55px; width: 10px; height: 10px; border-radius: 50%; background: radial-gradient(circle at 32% 28%, #ffffffb0 0 12%, #fff0 34%), var(--pour); opacity: 0; }
</style>
