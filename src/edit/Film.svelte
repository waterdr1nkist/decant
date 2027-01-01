<script lang="ts">
  // A clip's pictures in their own shape, however far the timeline is zoomed in. Draws only what's on screen.
  import { onDestroy } from 'svelte'
  import { tiles } from './pace'
  let { strip, duration, start, end, scale, view }: { strip: string; duration: number; start: number; end: number; scale: number; view: [number, number] } = $props()
  const FRAMES = 16
  let el = $state<HTMLCanvasElement>()
  let tall = $state(0)
  let img = $state.raw<HTMLImageElement | null>(null)
  $effect(() => { if (!strip) return; const i = new Image(); i.src = strip; i.decode().then(() => (img = i), () => {}) })
  const width = $derived((end - start) * scale)
  const ends = $derived(tiles(view, width))
  const left = $derived(Math.floor(ends[0]))
  const right = $derived(Math.ceil(ends[1]))
  let frame = 0
  $effect(() => {
    const o = { img, duration, start, scale, left, right, tall }
    cancelAnimationFrame(frame)
    frame = requestAnimationFrame(() => {
      if (!el || !o.img || !o.tall || o.right <= o.left) return
      const k = devicePixelRatio, w = Math.round((o.right - o.left) * k), h = Math.round(o.tall * k)
      if (el.width !== w || el.height !== h) { el.width = w; el.height = h }
      const g = el.getContext('2d')!, fw = o.img.naturalWidth / FRAMES, fh = o.img.naturalHeight, cell = (o.tall * fw) / fh
      // Cells keep their place in the file, so trimming uncovers pictures instead of squeezing them.
      const first = Math.floor((o.start * o.scale + o.left) / cell)
      for (let n = first; n * cell < o.start * o.scale + o.right; n++) {
        const t = ((n + 0.5) * cell) / o.scale
        g.drawImage(o.img, Math.max(0, Math.min(FRAMES - 1, Math.floor((t / o.duration) * FRAMES))) * fw, 0, fw, fh, (n * cell - o.start * o.scale - o.left) * k, 0, cell * k + 1, h)
      }
    })
  })
  onDestroy(() => cancelAnimationFrame(frame))
</script>

<div class="film" bind:clientHeight={tall}><canvas class={{ ready: img }} bind:this={el} style="left:{left}px;width:{right - left}px"></canvas></div>

<style>
  /* Its pictures take a second or two for a long video. Until then it's a quiet strip, not a black hole. */
  .film { position: absolute; inset: 0; pointer-events: none; background: color-mix(in oklch, var(--pour) 22%, var(--surface)); }
  canvas { position: absolute; top: 0; height: 100%; opacity: 0; transition: opacity 0.2s; } .ready { opacity: 1; }
</style>
