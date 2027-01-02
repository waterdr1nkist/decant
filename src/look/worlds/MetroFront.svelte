<script lang="ts">
  // The train on the map. It stands at the tool you're using, and when you choose another it drives there along the track, bends and all.
  // The track itself is drawn by the buttons, in metro.css, which also says how big everything on the map is: the --metro- lengths read below.
  import { untrack } from 'svelte'
  import { app } from '../../lib/app.svelte'
  import { still } from '../../lib/feel'
  import { CAPTURE, type Tool } from '../../lib/order'
  import drawn from './metro.json'

  type Point = [x: number, y: number]
  let train: SVGSVGElement
  let last = app.view, run: Animation | null = null
  /** The journey it's on: from where along the track to where, since when, and how long it takes. */
  let trip: { from: number; to: number; since: number; time: number } | null = null

  /** Picks up speed over the first third of the way, and brakes over the rest. */
  const pace = (t: number) => (t >= 1 ? 1 : t < 0.3 ? t - (0.6 / (2 * Math.PI)) * Math.sin((2 * Math.PI * t) / 0.6) : t + (1.4 / (2 * Math.PI)) * Math.sin((2 * Math.PI * (t - 0.3)) / 1.4))

  /** The whole track from its end under the signs down to the depot, and how far along it each tool is. All measured from the sidebar's leading edge. */
  function survey(nav: HTMLElement) {
    const css = getComputedStyle(nav), size = (name: string) => parseFloat(css.getPropertyValue(`--metro-${name}`)) || 0
    const [x, low, bend, ring] = ['x', 'low', 'bend', 'ring'].map(size), rtl = css.direction === 'rtl', home = nav.getBoundingClientRect()
    const lead = (r: DOMRect) => (rtl ? home.right - r.right : r.left - home.left), down = (y: number) => y - home.top
    const points: Point[] = [], stops = new Map<string, number>()
    let long = 0
    const go = (px: number, py: number) => { const p = points.at(-1); if (p) long += Math.hypot(px - p[0], py - p[1]); points.push([px, py]); return long }
    const signs = [...nav.querySelectorAll<HTMLElement>('.studio [data-tool]')], flat = !nav.closest('.slim')
    if (flat) {
      for (const b of signs.toReversed()) { const r = b.getBoundingClientRect(); stops.set(b.dataset.tool!, go(lead(r) + r.width / 2, down(r.bottom) + low)) }
      const r = signs[0]?.getBoundingClientRect()
      if (r) { go(lead(r) + x + bend, down(r.bottom) + low); go(lead(r) + x, down(r.bottom) + low + bend) }
    }
    const rows = [...(flat ? [] : signs), ...nav.querySelectorAll<HTMLElement>('.files [data-tool], .last > :first-child')]
    for (const b of rows) {
      const r = b.getBoundingClientRect(), at = lead(r) + x, before = points.at(-1)?.[0] ?? at, head = b.previousElementSibling
      if (before !== at && head?.classList.contains('head')) { const y = down(head.getBoundingClientRect().top) + ring; go(before, y); go(at, y + Math.abs(at - before)) }
      stops.set(b.dataset.tool ?? 'settings', go(at, down(r.top + r.height / 2)))
    }
    const list = nav.querySelector('.scroll')?.getBoundingClientRect()
    return { points, stops, long, way: rtl ? -1 : 1, list: list && [down(list.top), down(list.bottom)], top: nav.querySelector('.files [data-tool]')?.getBoundingClientRect() }
  }
  /** The place `s` along a line, straight on past its ends. */
  function along(points: Point[], s: number): Point {
    let i = 1
    for (let d; i < points.length - 1 && s > (d = Math.hypot(points[i][0] - points[i - 1][0], points[i][1] - points[i - 1][1])); i++) s -= d
    const [a, b] = [points[i - 1], points[i]], d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1
    return [a[0] + ((b[0] - a[0]) * s) / d, a[1] + ((b[1] - a[1]) * s) / d]
  }

  function drive(from: string, to: string) {
    const nav = train.closest<HTMLElement>('nav')
    if (!nav || still() || document.hidden) return
    const { points, stops, way, list } = survey(nav), end = stops.get(to)
    // If it's caught on the way, it sets off from wherever it had got to.
    const caught = trip && performance.now() < trip.since + trip.time ? trip.from + (trip.to - trip.from) * pace((performance.now() - trip.since) / trip.time) : undefined
    const start = caught ?? stops.get(from)
    run?.cancel(); trip = null
    if (start === undefined || end === undefined || points.length < 2 || Math.abs(end - start) < 2) return
    const far = end - start, time = Math.min(430, 185 + Math.abs(far) * 0.62), half = train.clientWidth * 0.3, rest = along(points, end), tools = new Set([...CAPTURE, 'settings'] as string[])
    const first = [...stops].find(([t]) => !tools.has(t))?.[1] ?? Infinity, final = stops.get('settings') ?? -Infinity
    const frames = Array.from({ length: 25 }, (_, k) => {
      // Its two ends each follow the track, so it leans into a bend the way a real one does.
      const s = start + far * pace(k / 24), a = along(points, s - half), b = along(points, s + half), x = (a[0] + b[0]) / 2, y = (a[1] + b[1]) / 2
      // Where the list has been scrolled out of sight, so has its track.
      const gone = list && s > first - 1 && s < final - 1 && (y < list[0] || y > list[1])
      return { transform: `translate(${(way * (x - rest[0])).toFixed(2)}px, ${(y - rest[1]).toFixed(2)}px) scaleX(${way}) rotate(${((Math.atan2(a[1] - b[1], a[0] - b[0]) * 180) / Math.PI).toFixed(2)}deg)`, opacity: gone ? 0 : 1 }
    })
    trip = { from: start, to: end, since: performance.now(), time }
    run = train.animate(frames, { duration: time })
    // The stations it goes through light up one after another. The two signs at the top are lit as it is.
    for (const [tool, s] of stops) {
      const t = (s - start) / far
      if (t <= 0.02 || t >= 0.98 || CAPTURE.includes(tool as Tool)) continue
      let when = 0
      while (pace(when) < t) when += 0.01
      nav.querySelector(tool === 'settings' ? '.last > :first-child' : `[data-tool='${tool}']`)?.animate({ opacity: [0, 1, 0] }, { duration: 260, delay: Math.max(0, when * time - 70), easing: 'ease-out', pseudoElement: '::after' })
    }
  }
  $effect(() => { const to = app.view; untrack(() => { const from = last; last = to; if (from !== to) drive(from, to) }) })
  const lying = $derived(CAPTURE.includes(app.view as Tool))
</script>

<svg class={['metro-car train', { lying }]} viewBox="0 0 80 36" bind:this={train}>{@html drawn.car}</svg>

<style>
  .train {
    position: absolute; z-index: 2; position-anchor: --here; position-visibility: anchors-visible; top: anchor(center); inset-inline-start: calc(anchor(start) + var(--metro-x)); width: var(--metro-train); height: calc(var(--metro-train) * 0.45); --hull: var(--nav);
    margin-block-start: calc(var(--metro-train) * -0.225); margin-inline-start: calc(var(--metro-train) / -2); transform: scaleX(var(--way)) rotate(-90deg);
  }
  :global(.frame:not(.slim)) .lying { top: calc(anchor(bottom) + var(--metro-low)); inset-inline-start: anchor(center); transform: scaleX(var(--way)); }
</style>
