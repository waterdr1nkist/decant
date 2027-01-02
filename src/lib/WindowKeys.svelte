<script lang="ts">
  // Minimise, maximise and close, sitting on the page itself instead of in a bar above it.
  import { listen } from '@tauri-apps/api/event'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { onMount } from 'svelte'
  import { api } from './api'
  import { lang } from '../lang/index.svelte'
  import { close, frame, maximise, minimise } from './frame.svelte'
  import type { OwnLook } from '../look/looks'
  import others from '../look/worlds/marks.json'
  import { isWorld, WORLDS, type World } from '../look/worlds/worlds'
  import { settings } from './settings.svelte'
  type Kind = 'min' | 'max' | 'back' | 'shut'
  type Marks = Record<Kind, { d?: string; f?: string; l?: string }>
  /** One set per look, drawn in the same hand as its icons. `f` is filled, `d` is a line, and `l` is a line that moves. */
  const MARKS: Record<OwnLook, Marks> = {
    glass: {
      min: { d: 'M2.500 10.300c1.800-1.500 3.700-1.500 5.500 0s3.700 1.500 5.500 0' },
      max: { d: 'M3 3.200v7.600A2.200 2.200 0 0 0 5.200 13h5.600a2.200 2.200 0 0 0 2.200-2.200V3.200M1.900 3.200h12.200', l: 'M5.800 9.700h4.400' },
      back: { d: 'M2.400 7.200v4.600A1.700 1.700 0 0 0 4.100 13.500h4a1.700 1.700 0 0 0 1.700-1.700V7.200M1.500 7.200h9.200M6.200 4.500V2.700h8.300M13.600 2.700v5a1.700 1.700 0 0 1-1.200 1.600' },
      shut: { d: 'M3.700 3.700c2 1 2.800 2.300 4.300 4.300s2.300 3.300 4.300 4.300M12.300 3.700c-2 1-2.800 2.300-4.300 4.300s-2.300 3.300-4.300 4.300' },
    },
    plain: {
      min: { d: 'M3 8h10' }, max: { d: 'M4.800 3h6.400A1.800 1.800 0 0 1 13 4.800v6.400a1.800 1.800 0 0 1-1.800 1.800H4.800A1.800 1.800 0 0 1 3 11.200V4.800A1.800 1.800 0 0 1 4.800 3z' },
      back: { d: 'M4.200 6h4.600A1.200 1.200 0 0 1 10 7.200v4.600A1.200 1.200 0 0 1 8.800 13H4.200A1.200 1.200 0 0 1 3 11.800V7.200A1.200 1.200 0 0 1 4.200 6zM6 3.600A1.600 1.600 0 0 1 7.300 3h3.900A1.800 1.800 0 0 1 13 4.800v3.900a1.600 1.600 0 0 1-.600 1.300' },
      shut: { d: 'M3.500 3.500l9 9M12.500 3.500l-9 9' },
    },
    // Drawn with a pen: lines overshoot, and nothing is quite level.
    paper: {
      min: { d: 'M2.300 9.300c2.300-1.100 3.900-.300 5.700-.700s3.400-1 5.800-.300' }, max: { d: 'M3.300 4.200c3.200-.700 6.300-.300 9.800-.600.400 3.100.100 6 .200 9-3.300.400-6.400-.100-9.800.300-.400-3.200.200-6.300-.500-10' },
      back: { d: 'M2.300 6.700c2.700-.400 4.900-.100 7.500-.300.200 2.400 0 4.600.100 6.900-2.600.300-4.900 0-7.400.200-.200-2.300.100-4.600-.400-7.200M6 6.300c-.200-1.400 0-2.500-.200-3.800 2.800-.400 5.200 0 7.900-.300.300 2.500 0 5 .100 7.500-1.300.200-2.400 0-3.700.200' },
      shut: { d: 'M2.900 3.300c2.700 2.700 6 5.900 9.700 9.100M13.100 2.700c-2.600 3.300-6.100 6.700-9.900 10.200' },
    },
    // The keys of a tape deck: down, eject, and a cut-out cross.
    deck: { min: { f: 'M2.500 9h11v3.200h-11z' }, max: { f: 'M8 2.600l5.500 5.900h-11zM2.500 10.200h11v2.800h-11z' }, back: { f: 'M8 8.900L2.500 3h11zM2.500 10.200h11v2.800h-11z' }, shut: { f: 'M3 5.100L5.100 3 8 5.900 10.900 3 13 5.100 10.100 8l2.900 2.900-2.100 2.100L8 10.100 5.100 13 3 10.900 5.900 8z' } },
    clay: {
      min: { d: 'M4 8.300h8' }, max: { f: 'M5.800 3h4.400A2.800 2.800 0 0 1 13 5.800v4.400a2.800 2.800 0 0 1-2.800 2.800H5.800A2.800 2.800 0 0 1 3 10.200V5.800A2.800 2.800 0 0 1 5.800 3z' },
      back: { f: 'M4.600 6.300h2.900a2.200 2.200 0 0 1 2.200 2.200v2.900a2.200 2.200 0 0 1-2.200 2.200H4.600a2.200 2.200 0 0 1-2.200-2.200V8.500a2.200 2.200 0 0 1 2.200-2.200zM8.400 2.400h3a2.200 2.200 0 0 1 2.200 2.200v3a2.200 2.200 0 0 1-2.300 2.200V8.300a3.600 3.600 0 0 0-3.600-3.600H6.300a2.200 2.200 0 0 1 2.100-2.300z' },
      shut: { d: 'M4.300 4.300l7.400 7.400M11.700 4.300l-7.400 7.400' },
    },
    // On a grid of 16 dots.
    pixel: { min: { f: 'M3 10h10v3H3z' }, max: { f: 'M2 2h12v12H2zM4 6v6h8V6z' }, back: { f: 'M6 2h8v8h-3V8h1V5H8v1H6zM2 7h8v7H2zM4 10v2h4v-2z' }, shut: { f: 'M2 2h3v2h2v2h2V4h2V2h3v3h-2v2h-2v2h2v2h2v3h-3v-2H9v-2H7v2H5v2H2v-3h2V9h2V7H4V5H2z' } },
    // Bent tubes, with a gap where the glass would meet.
    glow: {
      min: { d: 'M3 6.500V9h10V6.500' }, max: { d: 'M3 6V3h3M10 3h3v3M13 10v3h-3M6 13H3v-3' }, back: { d: 'M6 2.800V6H2.800M10 2.800V6h3.200M13.200 10H10v3.200M2.800 10H6v3.200' },
      shut: { d: 'M3 3l3.500 3.500M9.500 9.500L13 13M13 3L9.500 6.500M6.500 9.500L3 13' },
    },
  }
  // The worlds' are drawn by scripts/worlds/marks.mjs.
  const marks = $derived(((isWorld(settings.look) && (WORLDS[settings.look] as World).marks) || ({ ...others, ...MARKS } as Record<string, Marks>)[settings.look]) || MARKS.glass)
  /** `hidden`: something covers the whole page for now, these buttons too. */
  let { hidden = false }: { hidden?: boolean } = $props()
  let box = $state<HTMLElement>()
  let middle = $state<HTMLElement>()
  // Windows sits over the middle button to offer its snap layouts, so it has to tell us what the mouse is doing there.
  let native = $state('')

  function cover() {
    if (!middle) return
    const r = middle.getBoundingClientRect(), k = devicePixelRatio
    // The top few pixels stay free for resizing, except when there's nothing to resize.
    const top = frame.big ? 0 : 6
    api.coverMaximise(frame.full || hidden ? null : [r.left * k, top * k, r.width * k, (r.bottom - top) * k].map(Math.round)).catch(() => {})
  }
  $effect(() => {
    void [frame.big, frame.full, hidden, settings.look, settings.text, lang.rtl]
    const id = requestAnimationFrame(cover)
    return () => cancelAnimationFrame(id)
  })
  onMount(() => {
    const o = new ResizeObserver(cover)
    o.observe(box!)
    listen<string>('maximise', ({ payload }) => {
      if (payload === 'click') { if (native === 'down') maximise(); native = '' } else native = payload === 'out' ? '' : payload
    })
    // Another display can have another scale, and the page's own sizes don't change then.
    addEventListener('resize', cover)
    // Windows says so a moment before the page has taken on the new scale.
    let later: ReturnType<typeof setTimeout>
    const scaled = getCurrentWindow().onScaleChanged(() => { cover(); clearTimeout(later); later = setTimeout(cover, 250) })
    return () => { o.disconnect(); removeEventListener('resize', cover); clearTimeout(later); scaled.then((off) => off()) }
  })

  /** An open dialog blocks the page behind it, but a window can always be moved, minimised or closed. */
  const hit = (e: MouseEvent) => (e.target instanceof HTMLDialogElement ? [...box!.querySelectorAll('button')].find((b) => { const r = b.getBoundingClientRect(); return e.clientX >= r.left && e.clientX <= r.right && e.clientY <= r.bottom }) : undefined)
  function past(e: PointerEvent) {
    if (!(e.target instanceof HTMLDialogElement) || e.button || e.clientY > box!.offsetHeight || hit(e)) return
    const r = e.target.getBoundingClientRect()
    if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top) getCurrentWindow().startDragging()
  }
</script>

<svelte:window onresize={cover} onpointerdown={past} onclick={(e) => hit(e)?.click()} />

{#snippet well(kind: Kind)}
  {const m = $derived(marks[kind])}
  <span>
    <svg class="fill" viewBox="0 0 28 28" preserveAspectRatio="none" aria-hidden="true"><path d="M-28 4q7-4 14 0t14 0 14 0 14 0 14 0V34H-28z" /></svg>
    <svg class="mark" viewBox="0 0 16 16" aria-hidden="true">{#if m.f}<path class="solid" fill-rule="evenodd" d={m.f} />{/if}{#if m.d}<path d={m.d} />{/if}{#if m.l}<path class="level" d={m.l} />{/if}</svg>
  </span>
{/snippet}

<div class={['keys', { away: frame.away }]} role="group" aria-label="Window" bind:this={box}>
  <button aria-label="Minimise" title="Minimise" tabindex="-1" onclick={minimise}>{@render well('min')}</button>
  <button class={native} aria-label={frame.full ? 'Exit full screen' : frame.big ? 'Restore' : 'Maximise'} tabindex="-1" bind:this={middle} onclick={maximise}>{@render well(frame.big || frame.full ? 'back' : 'max')}</button>
  <button class="shut" aria-label="Close" title="Close" tabindex="-1" onclick={close}>{@render well('shut')}</button>
</div>

<style>
  /* Glass is here: three little wells, and liquid rises in the one you point at. The other looks are at the end of looks.css. */
  /* Each button reaches the very top, and Close the corner, so they're easy to hit. Only the middle of each is drawn. */
  .keys { position: fixed; z-index: 40; top: 0; inset-inline-end: 0; height: var(--top); display: flex; }
  button { display: grid; place-items: center; width: 2.75em; height: 100%; padding: 0; border: 0; background: none; color: var(--ink); }
  .shut { width: 3.6em; padding-inline-end: 0.85em; --pour: #d8402f; --on-pour: #fff; }
  span {
    position: relative; display: grid; place-items: center; width: 2.15em; height: 2.15em; overflow: hidden; border-radius: calc(var(--round) * 0.75);
    background: color-mix(in oklch, var(--ink) 5%, transparent);
    box-shadow: inset 0 1px 2.5px oklch(0.1 0.02 var(--h) / 0.22), inset 0 0 0 1px color-mix(in oklch, var(--ink) 11%, transparent), 0 1px 0 color-mix(in oklch, var(--surface) 70%, transparent);
    transition: scale 0.2s var(--spring);
  }
  .fill { position: absolute; inset: 0 auto auto 0; width: 200%; height: 115%; fill: var(--pour); translate: 0 105%; transition: translate 0.24s var(--settle); }
  .mark { position: relative; width: 1.15em; height: 1.15em; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; transition: color 0.08s, translate 0.2s var(--spring); }
  .solid { fill: currentColor; stroke: none; }
  .level { stroke: var(--pour); transition: stroke 0.08s, translate 0.2s var(--spring); }
  button:hover .fill, .over .fill, .down .fill { translate: -22% -8%; }
  button:hover .mark, .over .mark, .down .mark { color: var(--on-pour); }
  button:hover .level, .over .level, .down .level { stroke: var(--on-pour); translate: 0 -2.5px; }
  button:active span, .down span { scale: 0.9; transition-duration: 0.04s; box-shadow: inset 0 3px 5px oklch(0.1 0.02 var(--h) / 0.45); }
  .away button:not(:hover) .mark { color: var(--soft); }
</style>
