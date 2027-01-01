<script lang="ts">
  // The box around the part to keep, drawn over a picture that is `w` by `h` pixels on screen.
  import type { Area } from './api'
  let { area = $bindable(), w, h, ratio = null, label = 'Crop area' }: { area: Area; w: number; h: number; ratio?: number | null; label?: string } = $props()
  let grab: { x: number; y: number; dx: number; dy: number; from: Area } | null = null
  const hold = (v: number, a: number, b: number) => Math.min(Math.max(v, a), Math.max(a, b))
  function take(e: PointerEvent, dx: number, dy: number) {
    if (e.button) return
    e.stopPropagation()
    ;(e.currentTarget as Element).setPointerCapture(e.pointerId)
    grab = { x: e.clientX, y: e.clientY, dx, dy, from: { ...area } }
  }
  function pull(e: PointerEvent) {
    if (!grab) return
    e.stopPropagation()
    const { from: f, dx, dy } = grab
    const mx = (e.clientX - grab.x) / w, my = (e.clientY - grab.y) / h
    if (!dx) { area = { ...f, x: hold(f.x + mx, 0, 1 - f.w), y: hold(f.y + my, 0, 1 - f.h) }; return }
    // Pulling a corner keeps the opposite one where it is.
    const roomW = dx > 0 ? 1 - f.x : f.x + f.w, roomH = dy > 0 ? 1 - f.y : f.y + f.h
    let nw = hold(f.w + mx * dx, 0.08, roomW), nh = hold(f.h + my * dy, 0.08, roomH)
    if (ratio) {
      const k = (ratio * h) / w
      nw = Math.min(Math.max(nw, nh * k), roomW, roomH * k)
      nh = nw / k
    }
    area = { x: dx > 0 ? f.x : f.x + f.w - nw, y: dy > 0 ? f.y : f.y + f.h - nh, w: nw, h: nh }
  }
  function shift(e: KeyboardEvent) {
    const d = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key]
    if (!d) return
    e.preventDefault()
    area = { ...area, x: hold(area.x + d[0] * 0.01, 0, 1 - area.w), y: hold(area.y + d[1] * 0.01, 0, 1 - area.h) }
  }
  const CORNERS = [[-1, -1, 'nwse'], [1, -1, 'nesw'], [-1, 1, 'nesw'], [1, 1, 'nwse']] as const
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div class="crop" style="left:{area.x * 100}%;top:{area.y * 100}%;width:{area.w * 100}%;height:{area.h * 100}%" role="group" aria-label="{label}. Use the arrow keys to move it." tabindex="0"
  onpointerdown={(e) => take(e, 0, 0)} onpointermove={pull} onpointerup={() => (grab = null)} onpointercancel={() => (grab = null)} onkeydown={shift}>
  {#each CORNERS as [dx, dy, cursor]}
    <i role="presentation" style="{dx < 0 ? 'left' : 'right'}:-2px;{dy < 0 ? 'top' : 'bottom'}:-2px;cursor:{cursor}-resize" onpointerdown={(e) => take(e, dx, dy)} onpointermove={pull} onpointerup={() => (grab = null)} onpointercancel={() => (grab = null)}></i>
  {/each}
</div>

<style>
  .crop { position: absolute; border: 2px solid var(--pour); box-shadow: 0 0 0 200vmax #000a; cursor: move; touch-action: none; }
  i { position: absolute; width: 15px; height: 15px; background: var(--pour); touch-action: none; }
</style>
