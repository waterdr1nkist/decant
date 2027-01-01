<script lang="ts">
  // The box around the part to keep, drawn over a picture that is `w` by `h` pixels on screen.
  import type { Area } from './api'
  import { pull, slide } from './crop'
  let { area = $bindable(), w, h, ratio = null, label = 'Crop area', begin, end }: { area: Area; w: number; h: number; ratio?: number | null; label?: string; /** Around every change, for whoever keeps a list of things to undo. */ begin?: () => void; end?: () => void } = $props()
  let grab: { x: number; y: number; dx: number; dy: number; from: Area } | null = null
  /** The shape it has to keep, as fractions of the picture. */
  const k = $derived(ratio ? (ratio * h) / w : null)
  function take(e: PointerEvent, dx: number, dy: number) {
    if (e.button) return
    e.stopPropagation()
    ;(e.currentTarget as Element).setPointerCapture(e.pointerId)
    begin?.()
    grab = { x: e.clientX, y: e.clientY, dx, dy, from: { ...area } }
  }
  function move(e: PointerEvent) {
    if (!grab) return
    e.stopPropagation()
    const { from, dx, dy } = grab, mx = (e.clientX - grab.x) / w, my = (e.clientY - grab.y) / h
    area = dx || dy ? pull(from, dx, dy, mx, my, k) : slide(from, mx, my)
  }
  function drop() { if (grab) { grab = null; end?.() } }
  let keyed = false
  function steer(e: KeyboardEvent) {
    const d = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key]
    if (!d || e.ctrlKey || e.altKey) return
    e.preventDefault()
    e.stopPropagation()
    if (!keyed) { keyed = true; begin?.() }
    // With Shift, the right or the bottom edge moves instead of the whole box.
    area = e.shiftKey ? pull(area, Math.abs(d[0]), Math.abs(d[1]), d[0] * 0.01, d[1] * 0.01, k) : slide(area, d[0] * 0.01, d[1] * 0.01)
  }
  function rest() { if (keyed) { keyed = false; end?.() } }
  const GRIPS = [[-1, -1, 'nwse'], [1, -1, 'nesw'], [-1, 1, 'nesw'], [1, 1, 'nwse'], [0, -1, 'ns'], [0, 1, 'ns'], [-1, 0, 'ew'], [1, 0, 'ew']] as const
  const side = (d: number, low: string, high: string) => (d ? `${d < 0 ? low : high}:-2px;` : '')
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div class="crop" style="left:{area.x * 100}%;top:{area.y * 100}%;width:{area.w * 100}%;height:{area.h * 100}%" role="group" aria-label="{label}. Use the arrow keys to move it, and hold Shift to resize it." tabindex="0"
  onpointerdown={(e) => take(e, 0, 0)} onpointermove={move} onpointerup={drop} onpointercancel={drop} onkeydown={steer} onkeyup={rest} onblur={rest}>
  {#each GRIPS as [dx, dy, cursor]}
    <i class={{ wide: !dx, tall: !dy }} role="presentation" style="{side(dx, 'left', 'right')}{side(dy, 'top', 'bottom')}cursor:{cursor}-resize" onpointerdown={(e) => take(e, dx, dy)} onpointermove={move} onpointerup={drop} onpointercancel={drop}></i>
  {/each}
</div>

<style>
  .crop { position: absolute; border: 2px solid var(--pour); box-shadow: 0 0 0 200vmax #000a; cursor: move; touch-action: none; }
  i { position: absolute; width: 15px; height: 15px; background: var(--pour); touch-action: none; }
  /* The edges' handles are thinner, and can be taken hold of a little outside of them. */
  .wide { left: 50%; translate: -50% 0; width: min(26px, 30%); height: 5px; } .tall { top: 50%; translate: 0 -50%; height: min(26px, 30%); width: 5px; }
  :is(.wide, .tall)::before { content: ''; position: absolute; inset: -6px; }
</style>
