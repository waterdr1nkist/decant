<script lang="ts">
  // The strip a video or a sound is trimmed on. What's drawn on it comes from outside.
  import type { Snippet } from 'svelte'
  import { precise } from './api'
  type Piece = { start: number; end: number; setStart(t: number): void; setEnd(t: number): void }
  let { piece, duration, now, seek, pause, children }: { piece: Piece; duration: number; now: number; seek: (t: number) => void; pause: () => void; children?: Snippet } = $props()
  let bar = $state<HTMLElement>()
  let held: 'start' | 'end' | 'now' | null = null
  const share = (t: number) => (t / duration) * 100
  function set(what: 'start' | 'end', t: number) {
    if (what === 'start') piece.setStart(t); else piece.setEnd(t)
    seek(piece[what])
  }
  function hold(e: PointerEvent, what: typeof held) {
    if (e.button) return
    e.stopPropagation()
    held = what
    pause()
    bar!.setPointerCapture(e.pointerId)
    drag(e)
  }
  function drag(e: PointerEvent) {
    if (!held) return
    const r = bar!.getBoundingClientRect()
    const t = ((e.clientX - r.left) / r.width) * duration
    if (held === 'now') seek(t); else set(held, t)
  }
  function nudge(e: KeyboardEvent, what: 'start' | 'end') {
    const by = { ArrowLeft: -0.1, ArrowRight: 0.1, PageDown: -1, PageUp: 1 }[e.key]
    if (!by) return
    e.preventDefault()
    e.stopPropagation()
    set(what, piece[what] + by)
  }
</script>

<div class="line" bind:this={bar} role="presentation" onpointerdown={(e) => hold(e, 'now')} onpointermove={drag} onpointerup={() => (held = null)} onpointercancel={() => (held = null)}>
  {@render children?.()}
  <div class="off" style="left:0;width:{share(piece.start)}%"></div>
  <div class="off" style="right:0;width:{100 - share(piece.end)}%"></div>
  <div class="keep" style="left:{share(piece.start)}%;right:{100 - share(piece.end)}%"></div>
  <div class="now" style="left:{share(now)}%"></div>
  {#each ['start', 'end'] as const as what}
    <div class="handle {what}" style="left:{share(piece[what])}%" role="slider" tabindex="0" aria-label={what === 'start' ? 'Start' : 'End'} aria-valuemin={0} aria-valuemax={duration} aria-valuenow={piece[what]} aria-valuetext={precise(piece[what])}
      onpointerdown={(e) => hold(e, what)} onkeydown={(e) => nudge(e, what)}></div>
  {/each}
</div>

<style>
  .line { position: relative; flex: none; height: 4em; margin: 0 10px; background: var(--sunk); touch-action: none; }
  .off { position: absolute; inset-block: 0; background: color-mix(in oklch, var(--bg) 78%, transparent); }
  .keep { position: absolute; inset-block: 0; border-block: 3px solid var(--pour); pointer-events: none; }
  .now { position: absolute; inset-block: -5px; width: 2px; margin-left: -1px; background: var(--ink); box-shadow: 0 0 0 1px var(--bg); pointer-events: none; }
  .handle { position: absolute; inset-block: 0; width: 12px; background: var(--pour); cursor: ew-resize; display: grid; place-items: center; touch-action: none; }
  .handle::after { content: ''; width: 2px; height: 38%; background: var(--on-pour); opacity: 0.7; }
  .handle.start { translate: -100% 0; border-radius: 6px 0 0 6px; } .handle.end { border-radius: 0 6px 6px 0; }
</style>
