<script lang="ts">
  // Minimise, maximise and close, sitting on the page itself instead of in a bar above it.
  import { listen } from '@tauri-apps/api/event'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { onMount } from 'svelte'
  import { api } from './api'
  import { close, frame, maximise, minimise } from './frame.svelte'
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

<div class={['keys', { away: frame.away }]} role="group" aria-label="Window" bind:this={box}>
  <button aria-label="Minimise" title="Minimise" tabindex="-1" onclick={minimise}><span><svg viewBox="0 0 10 10"><path d="M0 5.500h10" /></svg></span></button>
  <button class={native} aria-label={frame.full ? 'Leave full screen' : frame.big ? 'Restore' : 'Maximise'} tabindex="-1" bind:this={middle} onclick={maximise}><span><svg viewBox="0 0 10 10">
    {#if frame.big || frame.full}<path d="M.5 3h6.500v6.500H.5zM3 3V.5h6.500V7H7" />{:else}<rect x=".5" y=".5" width="9" height="9" rx="1.200" />{/if}</svg></span></button>
  <button class="shut" aria-label="Close" title="Close" tabindex="-1" onclick={close}><span><svg viewBox="0 0 10 10"><path d="M.5.5l9 9M9.500.5l-9 9" /></svg></span></button>
</div>

<style>
  /* Each button reaches the very top, and Close the corner, so they're easy to hit. Only the middle of each is drawn. */
  .keys { position: fixed; z-index: 40; top: 0; right: 0; height: var(--top); display: flex; padding-right: 0; }
  button { display: grid; place-items: center; width: 2.95em; height: 100%; padding: 0; border: 0; background: none; color: var(--ink); }
  .shut { width: 3.5em; padding-right: 0.55em; }
  span { display: grid; place-items: center; width: 2.4em; height: 2.4em; border-radius: calc(var(--round) * 0.8); transition: background-color 0.12s, box-shadow 0.12s, color 0.1s; }
  svg { width: 10px; height: 10px; overflow: visible; fill: none; stroke: currentColor; stroke-width: 1.1; transition: scale 0.2s var(--spring), translate 0.2s var(--spring); }
  button:hover span, .over span, .down span { background: color-mix(in oklch, var(--ink) 9%, transparent); }
  button:active span, .down span { background: color-mix(in oklch, var(--ink) 14%, transparent); box-shadow: inset 0 2px 4px oklch(0.1 0.02 var(--h) / 0.35); }
  button:active svg, .down svg { scale: 0.88; translate: 0 1px; transition-duration: 0.04s; }
  .shut:hover span { background: #c42b1c; color: #fff; } .shut:active span { background: #a32116; }
  .away svg { opacity: 0.45; } .away button:hover svg { opacity: 1; }
</style>
