<script lang="ts">
  // The floor indicator: half a dial of brass over the tools, hanging from the top edge. From each place on it a ray runs out to one tool, whatever their number
  // and however wide the window is, and the needle swings to the one you're in. Where the tools are is measured, so they can be hidden, moved and scrolled.
  import { onMount, untrack } from 'svelte'
  import { app } from '../../lib/app.svelte'
  import { lite, still } from '../../lib/feel'

  type Floor = { id: string; from: number; to: number; angle: number }
  let el: HTMLElement
  let wide = $state(0), high = $state(0), em = $state(14), sill = $state(40), floors = $state.raw<Floor[]>([]), mid = $state(0), ends = $state.raw<[number, number]>([0, 0])

  /** The dial: how big it is, and how far its middle is from the top. */
  const r = $derived(Math.min(sill - 11, em * 2.5)), hub = $derived(Math.round(em * 0.6))
  /** Degrees kept clear at both ends, for what isn't a tool: Clips and Record, and Settings. */
  const SPARE = 13

  function measure() {
    const nav = el.closest('nav'), slot = nav?.querySelector('.scroll')
    if (!nav) return
    const n = nav.getBoundingClientRect(), s = slot?.getBoundingClientRect(), all = [...(slot?.querySelectorAll<HTMLElement>('[data-tool]') ?? [])]
    wide = n.width; high = n.height; em = parseFloat(getComputedStyle(nav).fontSize)
    const from = (s?.left ?? n.left) - n.left, to = (s?.right ?? n.right) - n.left
    mid = Math.round((from + to) / 2); ends = [from, to]
    const at = all.map((b) => ({ id: b.dataset.tool!, box: b.getBoundingClientRect() })).sort((a, b) => a.box.left - b.box.left)
    if (at[0]) sill = Math.round(at[0].box.top - n.top)
    floors = at.map(({ id, box }, i) => ({ id, from: Math.max(from, box.left - n.left), to: Math.min(to, box.right - n.left), angle: 180 - SPARE - ((i + 0.5) * (180 - 2 * SPARE)) / at.length }))
  }
  onMount(() => {
    const nav = el.closest('nav')!, sized = new ResizeObserver(measure)
    const hold = () => { sized.disconnect(); sized.observe(nav); nav.querySelectorAll('.scroll, [data-tool]').forEach((e) => sized.observe(e)) }
    const changed = new MutationObserver(hold)
    hold(); measure()
    changed.observe(nav, { childList: true, subtree: true })
    nav.addEventListener('scroll', measure, { capture: true, passive: true })
    return () => { sized.disconnect(); changed.disconnect(); nav.removeEventListener('scroll', measure, { capture: true }) }
  })

  const on = (angle: number, far: number) => { const f = (angle * Math.PI) / 180; return [mid + far * Math.cos(f), hub + far * Math.sin(f)].map((v) => v.toFixed(1)).join(' ') }
  const half = $derived((180 - 2 * SPARE) / Math.max(1, floors.length) / 2)
  const seen = $derived(floors.filter((f) => f.to - f.from > 6))
  const ray = (f: Floor) => `M${on(f.angle + half, r)}L${f.from.toFixed(1)} ${sill - 4}H${f.to.toFixed(1)}L${on(f.angle - half, r)}z`
  /** Where the needle rests. Whatever isn't one of the tools is at one end or the other, on the side it's on. */
  const turn = $derived.by(() => {
    const f = floors.find((f) => f.id === app.view)
    if (f) return f.angle
    const way = el ? getComputedStyle(el).direction === 'rtl' : false
    return (app.view === 'settings') !== way ? 0 : 180
  })

  // The lamps it passes on the way light up one after another.
  let lamps = $state<Record<string, SVGElement | undefined>>({}), was = 0
  $effect(() => {
    const to = turn
    untrack(() => {
      const from = was; was = to
      if (from === to || still() || lite()) return
      for (const f of floors) {
        const part = (f.angle - from) / (to - from)
        if (part > 0.02 && part < 0.98) lamps[f.id]?.animate({ opacity: [0, 1, 1, 0], offset: [0, 0.18, 0.35, 1] }, { duration: 420, delay: 30 + part * 190 })
      }
    })
  })
</script>

<div class="dial" bind:this={el} style="--r:{r}px;--x:{mid}px;--y:{hub}px">
  <svg width={wide} height={high} aria-hidden="true">
    <defs>
      <radialGradient id="deco-beam" gradientUnits="userSpaceOnUse" cx={mid} cy={hub} r={Math.max(200, wide * 0.3)}><stop offset="0.08" class="near" /><stop offset="1" class="far" /></radialGradient>
      <radialGradient id="deco-lit" gradientUnits="userSpaceOnUse" cx={mid} cy={hub} r={Math.max(200, wide * 0.3)}><stop offset="0.06" class="warm" /><stop offset="1" class="cool" /></radialGradient>
    </defs>
    {#each seen as f, i (f.id)}<path class={['ray', { odd: i % 2 }]} d={ray(f)} /><path class={['ray', 'lit', { on: f.id === app.view }]} d={ray(f)} />{/each}
    <path class="edge" d={seen.map((f) => `M${on(f.angle + half, r)}L${f.from.toFixed(1)} ${sill - 4}M${on(f.angle - half, r)}L${f.to.toFixed(1)} ${sill - 4}`).join('')} />
    {#each seen as f (f.id)}
      <rect class="lamp" x={(f.from + f.to) / 2 - 3} y={sill - 7} width="6" height="6" /><rect class={['lamp', 'glow', { on: f.id === app.view }]} x={(f.from + f.to) / 2 - 3} y={sill - 7} width="6" height="6" bind:this={lamps[f.id]} />
    {/each}
    <!-- Two rails along the top, to what isn't a tool: Clips and Record at one end, and Settings at the other. -->
    {#each [{ angle: 180, d: `M${ends[0]} ${hub}H${mid - r - 10}M${ends[0] + 22} ${hub + 3}H${mid - r - 4}` }, { angle: 0, d: `M${ends[1]} ${hub}H${mid + r + 10}M${ends[1] - 22} ${hub + 3}H${mid + r + 4}` }] as rail (rail.angle)}<path class={['rail', { on: turn === rail.angle }]} d={rail.d} />{/each}
    <g transform="translate({mid} {hub})">
      <path class="face" d="M{-r} 0A{r} {r} 0 0 0 {r} 0z" />
      <path class="fine" d={Array.from({ length: 13 }, (_, i) => { const f = ((i + 1) * Math.PI) / 14; return `M${(r * 0.3 * Math.cos(f)).toFixed(1)} ${(r * 0.3 * Math.sin(f)).toFixed(1)}L${(r * 0.72 * Math.cos(f)).toFixed(1)} ${(r * 0.72 * Math.sin(f)).toFixed(1)}` }).join('')} />
      <path class="ring" d="M{-r * 0.76} 0A{r * 0.76} {r * 0.76} 0 0 0 {r * 0.76} 0" />
      {#each floors as f (f.id)}<circle class={['stud', { on: f.id === app.view }]} cx={r * 0.88 * Math.cos((f.angle * Math.PI) / 180)} cy={r * 0.88 * Math.sin((f.angle * Math.PI) / 180)} r="1.5" />{/each}
      <path class="rim" d="M{-r} 0A{r} {r} 0 0 0 {r} 0" />
      <path class="bar" d="M{-r - 9} -1.500h{2 * r + 18}v2h{-2 * r - 18}zM{-r - 3} -4.500h{2 * r + 6}v2h{-2 * r - 6}z" />
    </g>
  </svg>
  <svg class="needle" style:rotate="{turn}deg" viewBox="-12 -7 48 14" aria-hidden="true"><path class="cast" d="M-10 1.500L-6-1.500 0-2.600 22-1.200 24-3.500 34 0 24 3.500 22 1.200 0 2.600-6 1.500-10 1.500z" /><path class="arm" d="M-10 0L-6-2.200 0-2.800 22-1.100 24-3.600 34 0 24 3.600 22 1.100 0 2.800-6 2.200z" /><path class="cut" d="M2 0H21" /></svg>
  <i class="hub"></i>
</div>

<style>
  .dial { position: absolute; inset: 0; }
  svg { position: absolute; top: 0; left: 0; overflow: visible; }
  .near { stop-color: var(--brass); stop-opacity: 0.34; } .far { stop-color: var(--brass); stop-opacity: 0.03; }
  .warm { stop-color: var(--glow); stop-opacity: 0.95; } .cool { stop-color: var(--glow); stop-opacity: 0.28; }
  .ray { fill: none; } .odd { fill: url(#deco-beam); } .lit { fill: url(#deco-lit); opacity: 0; transition: opacity 0.22s 0.1s; } .lit.on { opacity: 1; }
  .edge { fill: none; stroke: var(--brass); stroke-width: 0.8; opacity: 0.55; }
  .rail { fill: none; stroke: var(--brass); stroke-width: 1; opacity: 0.5; transition: stroke 0.2s 0.1s, opacity 0.2s 0.1s; } .rail.on { stroke: var(--glow); opacity: 1; }
  .lamp { fill: var(--lacquer); stroke: var(--brass); stroke-width: 1; transform-box: fill-box; transform-origin: center; rotate: 45deg; scale: 0.8; } .glow { fill: var(--glow); stroke: var(--high); opacity: 0; transition: opacity 0.16s 0.12s; filter: drop-shadow(0 0 3px var(--glow)); } .glow.on { opacity: 1; }
  .face { fill: var(--dial); } .fine { stroke: var(--brass); stroke-width: 0.8; opacity: 0.7; } .ring { fill: none; stroke: var(--brass); stroke-width: 0.8; } .rim { fill: none; stroke: var(--brass); stroke-width: 2.2; } .bar { fill: var(--brass); }
  .stud { fill: var(--low); transition: fill 0.2s 0.1s; } .stud.on { fill: var(--glow); }
  /* It's a picture of its own, so the graphics card can turn it. The numbers are a spring that's nearly done, with a last quiver in it. */
  .needle { left: calc(var(--x) - var(--r) * 0.333); top: calc(var(--y) - var(--r) * 0.194); width: calc(var(--r) * 1.333); height: calc(var(--r) * 0.389); transform-origin: 25% 50%; will-change: rotate; transition: rotate 0.62s var(--swing); }
  .arm { fill: var(--high); } .cast { fill: #0006; transform: translateY(1px); } .cut { stroke: var(--low); stroke-width: 0.8; fill: none; }
  .hub { position: absolute; left: calc(var(--x) - 5px); top: calc(var(--y) - 5px); width: 10px; height: 10px; border-radius: 50%; corner-shape: round; background: radial-gradient(circle, var(--lacquer) 1.500px, var(--high) 2px 3px, var(--low) 3.500px 4px, var(--brass) 4.500px); }
</style>
