<script lang="ts">
  // A sound as rounded bars. Calm while there's room to spare, then amber, and red where it peaks.
  // Only the part on screen is drawn, so a long file costs no more than a short one.
  import { onDestroy } from 'svelte'
  import { Tween } from 'svelte/motion'
  import { cubicOut } from 'svelte/easing'
  import { still } from '../lib/feel'
  import { settings, tone } from '../lib/settings.svelte'
  import { tiles } from './pace'
  let { wave, duration, start, end, gain, scale, view, fadeIn = 0, fadeOut = 0 }:
    { wave: Uint8Array | undefined; duration: number; start: number; end: number; gain: number; /** Pixels for each second. */ scale: number; /** What's on screen, in pixels from the left of this piece. */ view: [number, number]; fadeIn?: number; fadeOut?: number } = $props()
  let el = $state<HTMLCanvasElement>()
  let tall = $state(0)
  // svelte-ignore state_referenced_locally
  const up = new Tween(gain, { duration: () => (still() ? 0 : 320), easing: cubicOut })
  $effect(() => { up.target = gain })
  const width = $derived((end - start) * scale)
  const ends = $derived(tiles(view, width))
  const left = $derived(Math.floor(ends[0]))
  const right = $derived(Math.ceil(ends[1]))
  /** One step of the wave is 48 dB / 255. */
  const PER_DB = 255 / 48
  let frame = 0
  /** The colours, for a picture this high. Kept until either changes. */
  let paint: { h: number; fill: CanvasGradient } | null = null
  $effect(() => { void settings.glass; void settings.pour; void settings.oled; void settings.look; void settings.pack; void tone(); paint = null })
  $effect(() => {
    void settings.glass; void settings.pour; void settings.oled; void settings.look; void settings.pack; void tone()
    const now = { wave, duration, start, end, lift: up.current * PER_DB, scale, left, right, tall, fadeIn, fadeOut }
    cancelAnimationFrame(frame)
    frame = requestAnimationFrame(() => draw(now))
  })
  onDestroy(() => cancelAnimationFrame(frame))
  function draw(o: { wave?: Uint8Array; duration: number; start: number; end: number; lift: number; scale: number; left: number; right: number; tall: number; fadeIn: number; fadeOut: number }) {
    if (!el || o.right <= o.left || !o.tall) return
    const k = devicePixelRatio, w = Math.round((o.right - o.left) * k), h = Math.round(o.tall * k)
    if (el.width !== w) el.width = w
    if (el.height !== h) el.height = h
    const g = el.getContext('2d')!
    g.clearRect(0, 0, w, h)
    if (!o.wave?.length) return
    if (paint?.h !== h) {
      const ink = getComputedStyle(el), calm = ink.getPropertyValue('--calm'), warm = ink.getPropertyValue('--warm'), hot = ink.getPropertyValue('--hot')
      paint = { h, fill: g.createLinearGradient(0, 0, 0, h) }
      for (const [at, c] of [[0, hot], [0.045, hot], [0.13, warm], [0.25, calm], [0.75, calm], [0.87, warm], [0.955, hot], [1, hot]] as const) paint.fill.addColorStop(at, c)
    }
    g.fillStyle = paint.fill
    const step = 4, each = o.duration / o.wave.length, long = o.end - o.start
    g.beginPath()
    // Bars keep their place in the file, so they don't shimmer while the timeline scrolls.
    for (let n = Math.floor(o.left / step); n * step < o.right; n++) {
      const t = (n * step) / o.scale, a = Math.floor((o.start + t) / each), b = Math.max(a + 1, Math.ceil((o.start + t + step / o.scale) / each))
      if (t >= long) break
      let v = 0
      for (let i = a; i < b && i < o.wave.length; i++) v = Math.max(v, o.wave[i])
      if (v) v += o.lift
      if (o.fadeIn && t < o.fadeIn) v *= t / o.fadeIn
      if (o.fadeOut && t > long - o.fadeOut) v *= Math.max(0, (long - t) / o.fadeOut)
      const size = Math.max(2.5, Math.min(1, Math.max(0, v) / 255) * (o.tall - 4))
      g.roundRect((n * step - o.left + 0.6) * k, ((o.tall - size) / 2) * k, 2.7 * k, size * k, 1.35 * k)
    }
    g.fill()
  }
</script>

<div class="wave" bind:clientHeight={tall}><canvas bind:this={el} style="left:{left}px;width:{right - left}px"></canvas></div>

<style>
  .wave { position: absolute; inset: 0; pointer-events: none; }
  canvas { position: absolute; top: 0; height: 100%; }
</style>
