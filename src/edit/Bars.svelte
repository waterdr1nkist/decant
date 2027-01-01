<script lang="ts">
  // What's playing, as a row of rounded bars from low sounds to high ones, with a mark that floats at each one's last peak.
  import { onDestroy } from 'svelte'
  import { lite, still } from '../lib/feel'
  import { settings, tone } from '../lib/settings.svelte'
  import type { Player } from './player.svelte'
  let { player, playing, mirrored = false }: { player: Player; playing: boolean; /** Grows both ways from the middle. */ mirrored?: boolean } = $props()
  let el = $state<HTMLCanvasElement>()
  let box = $state({ w: 0, h: 0 })
  let now: number[] = [], tops: number[] = []
  let frame = 0
  // Made once and kept: this runs on every frame.
  let data = new Uint8Array(0)
  let paint: CanvasGradient | null = null
  const mix = (g: CanvasRenderingContext2D, h: number) => {
    const ink = getComputedStyle(el!), calm = ink.getPropertyValue('--calm'), warm = ink.getPropertyValue('--warm'), hot = ink.getPropertyValue('--hot')
    const p = g.createLinearGradient(0, 0, 0, h)
    for (const [at, c] of (mirrored ? [[0, hot], [0.16, warm], [0.34, calm], [0.66, calm], [0.84, warm], [1, hot]] : [[0, hot], [0.3, warm], [0.62, calm], [1, calm]]) as [number, string][]) p.addColorStop(at, c)
    return p
  }
  $effect(() => { void settings.glass; void settings.pour; void settings.oled; void settings.look; void settings.pack; void tone(); void box.h; paint = null })
  function step(run: boolean) {
    if (!el || !box.w || !box.h) return
    const k = devicePixelRatio, w = Math.round(box.w * k), h = Math.round(box.h * k)
    if (el.width !== w || el.height !== h) { el.width = w; el.height = h; paint = null }
    const g = el.getContext('2d')!, pitch = mirrored ? 9 : 5, count = Math.max(4, Math.floor(box.w / pitch))
    const m = player.meter
    if (m && data.length !== m.frequencyBinCount) data = new Uint8Array(m.frequencyBinCount)
    if (run) m?.getByteFrequencyData(data); else data.fill(0)
    g.clearRect(0, 0, w, h)
    g.fillStyle = paint ??= mix(g, h)
    let moving = false
    const wide = pitch * (mirrored ? 0.6 : 0.62) * k, low = 2, high = Math.min(data.length, 720)
    for (let i = 0; i < count; i++) {
      // Octaves get equal room, as ears hear them.
      const a = low * (high / low) ** (i / count), b = Math.max(a + 1, low * (high / low) ** ((i + 1) / count))
      let v = 0
      for (let n = Math.floor(a); n < b && n < data.length; n++) v = Math.max(v, data[n])
      // High sounds are quieter by nature, so they get a little help.
      v = Math.min(1, ((v / 255) ** 1.5) * (0.86 + (0.4 * i) / count))
      const was = now[i] ?? 0
      now[i] = v > was ? was + (v - was) * 0.6 : Math.max(v, was - 0.035)
      tops[i] = Math.max(now[i], (tops[i] ?? 0) - 0.008)
      if (now[i] > 0.004 || tops[i] > 0.01) moving = true
      const size = Math.max(wide, now[i] * h), x = i * pitch * k + (pitch * k - wide) / 2
      g.globalAlpha = 1
      g.beginPath()
      g.roundRect(x, mirrored ? (h - size) / 2 : h - size, wide, size, wide / 2)
      g.fill()
      if (!mirrored && tops[i] > 0.06 && !lite()) { g.globalAlpha = 0.55; g.beginPath(); g.roundRect(x, Math.max(0, h - tops[i] * h - 3 * k), wide, 1.6 * k, k); g.fill() }
    }
    frame = (run || (moving && !still())) ? requestAnimationFrame(() => step(run)) : 0
  }
  $effect(() => { void box.w; void box.h; cancelAnimationFrame(frame); const run = playing; frame = requestAnimationFrame(() => step(run)) })
  onDestroy(() => cancelAnimationFrame(frame))
</script>

<div class="bars" bind:clientWidth={box.w} bind:clientHeight={box.h} aria-hidden="true"><canvas bind:this={el}></canvas></div>

<style>
  .bars { position: relative; width: 100%; height: 100%; }
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; }
</style>
