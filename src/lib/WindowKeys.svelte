<script lang="ts">
  // Minimise, maximise and close, sitting on the page itself instead of in a bar above it.
  import { listen } from '@tauri-apps/api/event'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { onMount } from 'svelte'
  import { api } from './api'
  import { close, frame, maximise, minimise } from './frame.svelte'
  import { settings } from './settings.svelte'
  const straight = $derived(['plain', 'deck', 'pixel'].includes(settings.look))
  let box = $state<HTMLElement>()
  let middle = $state<HTMLElement>()
  // Windows sits over the middle button to offer its snap layouts, so it has to tell us what the mouse is doing there.
  let native = $state('')

  function cover() {
    if (!middle) return
    const r = middle.getBoundingClientRect(), k = devicePixelRatio
    // The top few pixels stay free for resizing, except when there's nothing to resize.
    const top = frame.big ? 0 : 6
    api.coverMaximise(frame.full ? null : [r.left * k, top * k, r.width * k, (r.bottom - top) * k].map(Math.round)).catch(() => {})
  }
  $effect(() => { void frame.big; void frame.full; cover() })
  onMount(() => {
    const o = new ResizeObserver(cover)
    o.observe(box!)
    listen<string>('maximise', ({ payload }) => {
      if (payload === 'click') { if (native === 'down') maximise(); native = '' } else native = payload === 'out' ? '' : payload
    })
    return () => o.disconnect()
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

<!-- Three little glass wells. Liquid rises in the one you point at. -->
{#snippet well(kind: 'min' | 'max' | 'back' | 'shut')}
  <span>
    <svg class="fill" viewBox="0 0 28 28" preserveAspectRatio="none" aria-hidden="true"><path d="M-28 4q7-4 14 0t14 0 14 0 14 0 14 0V34H-28z" /></svg>
    <svg class="mark" viewBox="0 0 16 16" aria-hidden="true">
      {#if straight}<path d={{ min: 'M3 8h10', max: 'M3.500 3.500h9v9h-9z', back: 'M3 6h7v7H3zM6 3h7v7', shut: 'M3.500 3.500l9 9M12.500 3.500l-9 9' }[kind]} />
      {:else if kind === 'min'}<path d="M2.500 10.300c1.800-1.500 3.700-1.500 5.500 0s3.700 1.500 5.500 0" />
      {:else if kind === 'max'}<path d="M3 3.200v7.600A2.200 2.200 0 0 0 5.200 13h5.600a2.200 2.200 0 0 0 2.200-2.200V3.200M1.900 3.200h12.200" /><path class="level" d="M5.800 9.700h4.400" />
      {:else if kind === 'back'}<path d="M2.400 7.200v4.600A1.700 1.700 0 0 0 4.100 13.500h4a1.700 1.700 0 0 0 1.700-1.700V7.200M1.500 7.200h9.200M6.200 4.500V2.700h8.300M13.600 2.700v5a1.700 1.700 0 0 1-1.200 1.600" />
      {:else}<path d="M3.700 3.700c2 1 2.800 2.300 4.300 4.300s2.300 3.300 4.300 4.300M12.300 3.700c-2 1-2.800 2.300-4.300 4.300s-2.300 3.300-4.300 4.300" />{/if}
    </svg>
  </span>
{/snippet}

<div class={['keys', { away: frame.away }]} role="group" aria-label="Window" bind:this={box}>
  <button aria-label="Minimise" title="Minimise" tabindex="-1" onclick={minimise}>{@render well('min')}</button>
  <button class={native} aria-label={frame.full ? 'Exit full screen' : frame.big ? 'Restore' : 'Maximise'} tabindex="-1" bind:this={middle} onclick={maximise}>{@render well(frame.big || frame.full ? 'back' : 'max')}</button>
  <button class="shut" aria-label="Close" title="Close" tabindex="-1" onclick={close}>{@render well('shut')}</button>
</div>

<style>
  /* Each button reaches the very top, and Close the corner, so they're easy to hit. Only the middle of each is drawn. */
  .keys { position: fixed; z-index: 40; top: 0; right: 0; height: var(--top); display: flex; }
  button { display: grid; place-items: center; width: 2.75em; height: 100%; padding: 0; border: 0; background: none; color: var(--ink); }
  .shut { width: 3.6em; padding-right: 0.85em; --pour: #d8402f; --on-pour: #fff; }
  span {
    position: relative; display: grid; place-items: center; width: 2.15em; height: 2.15em; overflow: hidden; border-radius: calc(var(--round) * 0.75);
    background: color-mix(in oklch, var(--ink) 5%, transparent);
    box-shadow: inset 0 1px 2.5px oklch(0.1 0.02 var(--h) / 0.22), inset 0 0 0 1px color-mix(in oklch, var(--ink) 11%, transparent), 0 1px 0 color-mix(in oklch, var(--surface) 70%, transparent);
    transition: scale 0.2s var(--spring);
  }
  .fill { position: absolute; inset: 0 auto auto 0; width: 200%; height: 115%; fill: var(--pour); translate: 0 105%; transition: translate 0.24s var(--settle); }
  .mark { position: relative; width: 1.15em; height: 1.15em; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; transition: color 0.08s, translate 0.2s var(--spring); }
  :global([data-look='plain']) .mark { stroke-width: 1.2; } :global([data-look='deck']) .mark { stroke-width: 1.9; stroke-linecap: butt; stroke-linejoin: miter; } :global([data-look='pixel']) .mark { stroke-width: 2; stroke-linecap: butt; stroke-linejoin: miter; shape-rendering: crispEdges; }
  .level { stroke: var(--pour); transition: stroke 0.08s, translate 0.2s var(--spring); }
  button:hover .fill, .over .fill, .down .fill { translate: -22% -8%; }
  button:hover .mark, .over .mark, .down .mark { color: var(--on-pour); }
  button:hover .level, .over .level, .down .level { stroke: var(--on-pour); translate: 0 -2.5px; }
  button:active span, .down span { scale: 0.9; transition-duration: 0.04s; box-shadow: inset 0 3px 5px oklch(0.1 0.02 var(--h) / 0.45); }
  .away .mark { opacity: 0.5; } .away button:hover .mark { opacity: 1; }
</style>
