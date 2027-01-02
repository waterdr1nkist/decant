<script lang="ts">
  // The astrolabe whose rim the tools lie on. It comes in from the left edge, so only a piece of it is ever seen: its limb with a mark for every degree, and
  // the ring of the sun's road, which runs through the stars. atlas.css sets the tools along that ring. Here are the lines, the pointer and the light that flies.
  import { onMount, tick, untrack } from 'svelte'
  import { app } from '../../lib/app.svelte'
  import { ondone, onpage } from './moves.svelte'

  let box: HTMLElement, light = $state<HTMLElement>(), last: HTMLElement | null = null
  let w = $state(278), h = $state(780), em = $state(14), mid = $state(430), y = $state(390), slim = $state(false)
  /** How far the rim swells out between the top of the window and the middle, and the circle that makes. */
  const bulge = $derived(em * (slim ? 1 : 4)), R = $derived((h * h / 4 + bulge * bulge) / (2 * bulge)), cx = $derived(w - R), half = $derived(Math.asin(Math.min(0.98, (h / 2 + 24) / R)))
  const arc = (r: number) => `M${cx + r * Math.cos(half)} ${h / 2 - r * Math.sin(half)}A${r} ${r} 0 0 1 ${cx + r * Math.cos(half)} ${h / 2 + r * Math.sin(half)}`
  /** Marks are the dashes of a wide line, so they stand square to the rim at any size. They're 7 pixels apart, and five of them make one tool. */
  const STEP = 7, marks = $derived([[1, 4, 0.8], [5, 7, 1], [10, 10, 1.4]].map(([every, long, wide]) => { const r = R - 4 - long / 2, gap = (STEP * every * r) / R; return { r, long, dash: `${wide} ${gap - wide}`, turn: (STEP * 5 * r) / R } }))
  const road = $derived(em * 44), at = $derived(em * (slim ? 1.5 : 4.6) - road)

  const nav = () => box.closest('nav')!
  function measure() {
    const n = nav(), a = n.getBoundingClientRect(), tray = n.querySelector('.tray.files')?.getBoundingClientRect(), here = n.querySelector('.here')?.getBoundingClientRect()
    w = a.width; h = a.height; em = parseFloat(getComputedStyle(n).fontSize); slim = !!n.closest('.slim')
    if (tray) mid = tray.y - a.y + tray.height / 2
    if (here) y = Math.max(20, Math.min(a.height - 20, here.y - a.y + here.height / 2))
  }
  onMount(() => {
    const seen = new ResizeObserver(measure), n = nav()
    seen.observe(n); for (const e of n.querySelectorAll('.tray, .studio')) seen.observe(e)
    n.addEventListener('scroll', measure, true); last = n.querySelector('.here')
    return () => { seen.disconnect(); n.removeEventListener('scroll', measure, true) }
  })
  $effect(() => { void app.view; untrack(() => void tick().then(measure)) })

  /** Where a tool's star is, from the corner of the sidebar. */
  function star(b: HTMLElement) {
    const a = nav().getBoundingClientRect(), r = b.getBoundingClientRect(), s = getComputedStyle(b, '::before'), rtl = getComputedStyle(b).direction === 'rtl', on = parseFloat(rtl ? s.right : s.left)
    const x = b.closest('.studio') || !Number.isFinite(on) ? r.width / 2 : on
    return [(rtl ? a.right - r.right : r.left - a.left) + x, r.top - a.top + (b.closest('.studio') ? Math.min(r.height / 2, em * 2.4) : r.height / 2)]
  }
  // The light leaves the star you were at, runs along the line, lights every star it passes, and the one it ends at bursts open.
  onpage(() => {
    const here = nav().querySelector<HTMLElement>('.here'), was = last; last = here
    if (!here || !was || was === here || !was.isConnected) return
    const list = [...nav().querySelectorAll<HTMLElement>('.scroll button')], place = (b: HTMLElement) => (list.includes(b) ? list.indexOf(b) : b.closest('.studio') ? -1 : list.length), i = place(was), j = place(here)
    const between = i < j ? list.slice(i + 1, j) : list.slice(j + 1, Math.max(0, i)).reverse(), stops = [was, ...between, here], points = stops.map(star)
    const along = points.map((p, n) => (n ? Math.hypot(p[0] - points[n - 1][0], p[1] - points[n - 1][1]) : 0)), all = along.reduce((s, v) => s + v, 0) || 1, long = 110 + Math.min(190, between.length * 24)
    let gone = 0
    const when = along.map((v) => 1 - (1 - (gone += v) / all) ** 0.72)
    const way = points.map((p, n) => { const q = points[n + 1] ?? p, o = points[n + 1] ? p : points[n - 1]; return Math.atan2(q[1] - o[1], q[0] - o[0]) })
    light?.animate([...points.map((p, n) => ({ transform: `translate(${p[0]}px, ${p[1]}px) rotate(${way[n]}rad)`, opacity: 1, offset: when[n] * 0.86 })), { transform: `translate(${points.at(-1)![0]}px, ${points.at(-1)![1]}px) rotate(${way.at(-1)}rad)`, opacity: 0, offset: 1 }], { duration: long / 0.86 })
    between.forEach((b, n) => b.animate([{ scale: 1 }, { scale: 2.1, background: 'var(--a-gleam)' }, { scale: 1 }], { pseudoElement: '::before', delay: when[n + 1] * long - 30, duration: 420, easing: 'ease-out' }))
    if (list.includes(here) || here.closest('.last')) here.animate([{ scale: 0.2 }, { scale: 0.2, offset: long / (long + 300) }, { scale: 1.16, offset: (long + 130) / (long + 300) }, { scale: 1 }], { pseudoElement: '::before', duration: long + 300, easing: 'ease-out' })
    if (list.includes(was)) was.animate([{ scale: 3.4 }, { scale: 1 }], { pseudoElement: '::before', duration: 190, easing: 'ease-out' })
  })
  // The falling star in Atlas.svelte ends here, and the star of the tool flares up once.
  ondone(() => void nav().querySelector('.here')?.animate([{ scale: 1, rotate: '0deg' }, { scale: 1.3, rotate: '45deg', offset: 0.4 }, { scale: 1, rotate: '90deg' }], { pseudoElement: '::before', delay: 620, duration: 620, easing: 'ease-out' }))
</script>

<div class="all" bind:this={box}>
  <svg width={w} height={h}>
    <defs><radialGradient id="atlas-lit" gradientUnits="userSpaceOnUse" cx={w * 0.35} cy={h * 0.1} r={h * 0.75}><stop class="lit" /><stop class="nav" offset="1" /></radialGradient></defs>
    <path class="shade" d={arc(R + 5)} />
    <path fill="url(#atlas-lit)" d="M-40 -40L{cx + R * Math.cos(half)} {h / 2 - R * Math.sin(half)}{arc(R).slice(arc(R).indexOf('A'))}L-40 {h + 40}z" />
    <path class="band" d={arc(R - 9)} /><path class="line" d={arc(R - 18)} />
    <path class="line far" d={arc(R - 22)} />
    <circle class="road" cx={at} cy={mid} r={road} /><circle class="road ticks" cx={at} cy={mid} r={road - 4} style="stroke-dasharray:0.8 {em * 0.72}" />
    <path class="rim" d={arc(R)} /><path class="line" d={arc(R + 3.5)} />
  </svg>
  <!-- On their own, so that only they are drawn again while they turn. -->
  <svg width={w} height={h}>{#each marks as m}<path class="mark" d={arc(m.r)} style="stroke-width:{m.long}px;stroke-dasharray:{m.dash};--go:{m.turn}px" />{/each}</svg>
  <i class="index" style="transform-origin:{cx}px 50%;transform:rotate({Math.asin(Math.max(-1, Math.min(1, (y - h / 2) / (R - 18))))}rad)"></i>
  <i class="light" bind:this={light}></i>
</div>

<style>
  /* The pointer turns about a point far to the left, so its box would reach past the bottom of the window. */
  .all { position: absolute; inset: 0; overflow-y: clip; } :global(:dir(rtl)) .all { scale: -1 1; }
  svg { position: absolute; left: 0; top: 0; overflow: visible; fill: none; }
  .lit { stop-color: var(--nav-light); } .nav { stop-color: var(--nav); }
  .rim { stroke: var(--a-leaf); stroke-width: 2.2; } .line { stroke: var(--a-leaf); stroke-width: 0.8; } .far { opacity: 0.4; } .band { stroke: var(--nav-held); stroke-width: 17; }
  /* The shadow it throws on the page is cut with a burin too. */
  .shade { stroke: var(--a-ink); stroke-width: 9; stroke-dasharray: 0.7 2.3; opacity: 0.34; }
  .mark { stroke: var(--a-leaf); stroke-dashoffset: calc(var(--turn) * var(--go)); transition: stroke-dashoffset 1s var(--heavy); }
  .road { stroke: var(--a-leaf); stroke-width: 0.9; opacity: 0.42; } :global(.slim) .road { display: none; } .ticks { stroke-width: 5; opacity: 0.26; }
  /* What the light points at on the scale. */
  .index { position: absolute; inset: 0; transition: transform 0.55s var(--heavy); } .index::before { content: ''; position: absolute; inset-inline-end: 1px; top: calc(50% - 7px); width: 34px; height: 14px; background: var(--pour); clip-path: polygon(0 50%, 40% 34%, 52% 0, 62% 38%, 100% 50%, 62% 62%, 52% 100%, 40% 66%); }
  .light { position: absolute; left: 0; top: 0; width: 0; height: 0; opacity: 0; } .light::before { content: ''; position: absolute; right: 0; top: -1.5px; width: 58px; height: 3px; background: linear-gradient(90deg, #0000, var(--a-gleam)); } .light::after { content: ''; position: absolute; inset: -11px; background: var(--a-gleam); clip-path: polygon(50% 0, 58% 42%, 100% 50%, 58% 58%, 50% 100%, 42% 58%, 0 50%, 42% 42%); }
  :global([data-lite]) :is(.mark, .index) { transition: none; }
</style>
