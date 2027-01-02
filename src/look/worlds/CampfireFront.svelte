<script lang="ts">
  // The signpost itself: a post down the sidebar with a little shingled roof on top, and an owl on that. The boards are the tools' own buttons, in campfire.css.
  // Each hangs on one nail, so it swings when it's touched, and this is where that's worked out.
  import { onMount } from 'svelte'
  import { lite, still } from '../../lib/feel'
  import { onpage } from './moves.svelte'
  import drawn from './campfire.json'
  const { roof } = drawn
  const calm = () => still() || lite() || document.hidden, clamp = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v))

  // ---- a board on a nail. Its swing is a pendulum with friction, and that has an answer for any moment. So the whole swing is handed to the browser at once,
  // and it goes on evenly however busy the page is. Another push takes over from the angle and the speed it has by then, so it never jumps.
  type Swing = { a: number; v: number; from: number; w: number; c: number; run: Animation }
  const going = new WeakMap<Element, Swing>()
  const angle = ({ a, v, w, c }: Omit<Swing, 'from' | 'run'>, t: number) => { const b = (v + c * a) / w, e = Math.exp(-c * t), s = Math.sin(w * t), k = Math.cos(w * t); return [e * (a * k + b * s), e * (w * (b * k - a * s) - c * (a * k + b * s))] }
  /** `w` is how fast it swings, and `c` how soon it comes to rest. A short board is quicker than a long one. */
  function push(el: HTMLElement, by: number, w = 13, c = 4.4, most = 80) {
    if (calm()) return
    const old = going.get(el), [a, v] = old ? angle(old, (performance.now() - old.from) / 1000) : [0, 0], s = { a, v: clamp(v + by, -most, most), w, c }, long = 5.2 / c
    const run = el.animate({ rotate: Array.from({ length: 41 }, (_, i) => `${(i < 40 ? angle(s, (i / 40) * long)[0] : 0).toFixed(2)}deg`) }, { duration: long * 1000 })
    old?.run.cancel()
    going.set(el, { ...s, from: performance.now(), run })
    run.onfinish = () => { if (going.get(el)?.run === run) going.delete(el) }
  }
  const way = () => (document.documentElement.matches(':dir(rtl)') ? -1 : 1)
  /** Which kind of thing it is decides how it moves: signs hang on chains, slices of log turn on a peg, and boards dip. */
  function touch(b: HTMLElement, dx: number, dy: number, hard: number) {
    if (b.closest('.studio .tray')) push(b, (dx < 0 ? 1 : -1) * 26 * hard, 8.5, 2.5, 60)
    else if (b.matches('.seek, .help')) push(b, (dx < 0 ? -1 : 1) * 190 * hard, 15, 5, 260)
    else if (!b.closest('.handy')) push(b, way() * (dy < 0 ? -1 : 1) * 34 * hard, 12.5 + (b.offsetWidth < 90 ? 3 : 0))
  }

  let owl: SVGSVGElement
  const ripples = new Set<ReturnType<typeof setTimeout>>()
  onMount(() => {
    const nav = document.querySelector('nav')!, sparks = document.body.appendChild(document.createElement('div'))
    sparks.className = 'campfire-sparks'
    let x = 0, y = 0, dx = 0, dy = 1, on: Element | null = null
    const move = (e: PointerEvent) => { dx = e.clientX - x || dx; dy = e.clientY - y || dy; x = e.clientX; y = e.clientY }
    const over = (e: PointerEvent) => { const b = (e.target as Element).closest?.('button') as HTMLElement | null; if (b === on) return; on = b; if (b) { move(e); touch(b, dx, dy, 1) } }
    const out = () => (on = null)
    // Pushed near its far end, it gives more.
    const down = (e: PointerEvent) => { const b = (e.target as Element).closest?.('button') as HTMLElement | null; if (!b) return; const r = b.getBoundingClientRect(), reach = Math.abs(e.clientX - (way() > 0 ? r.left : r.right)) / r.width; touch(b, e.clientX - r.left - r.width / 2, 1, 0.5 + reach * 0.6) }
    nav.addEventListener('pointermove', move, { passive: true }); nav.addEventListener('pointerover', over); nav.addEventListener('pointerleave', out); nav.addEventListener('pointerdown', down)

    // Pressing the painted button knocks sparks out of it, as if it were a log on the fire.
    function strike(b: Element, px?: number) {
      if (calm()) return
      const r = b.getBoundingClientRect(), at = px ?? r.left + r.width / 2
      for (let i = 0; i < 11; i++) {
        const s = sparks.appendChild(document.createElement('i')), size = 2 + Math.random() * 2.5, from = clamp(at + (Math.random() - 0.5) * 70, r.left + 6, r.right - 6), side = (from - at) * 0.7 + (Math.random() - 0.5) * 46, high = 46 + Math.random() * 84
        s.style.cssText = `left:${from}px;top:${r.top + 3}px;width:${size}px;height:${size}px`
        s.animate([{ transform: 'translate(0, 0)', opacity: 1, easing: 'cubic-bezier(0.1, 0.7, 0.4, 1)' }, { transform: `translate(${side * 0.7}px, ${-high}px) scale(0.9)`, opacity: 1, offset: 0.55, easing: 'ease-in' }, { transform: `translate(${side}px, ${-high * 0.82}px) scale(0.2)`, opacity: 0 }], { duration: 520 + Math.random() * 420, fill: 'forwards' }).finished.then(() => s.remove(), () => s.remove())
      }
    }
    const main = (e: Event) => (e.target as Element).closest?.('.btn.pour:not(:disabled)')
    const press = (e: PointerEvent) => { const b = e.button ? null : main(e); if (b) strike(b, e.clientX) }
    const key = (e: KeyboardEvent) => { const b = !e.repeat && (e.key === 'Enter' || e.key === ' ') && main(e); if (b) strike(b) }
    addEventListener('pointerdown', press, true); addEventListener('keydown', key, true)
    return () => {
      ripples.forEach(clearTimeout); ripples.clear()
      sparks.remove(); removeEventListener('pointerdown', press, true); removeEventListener('keydown', key, true)
      nav.removeEventListener('pointermove', move); nav.removeEventListener('pointerover', over); nav.removeEventListener('pointerleave', out); nav.removeEventListener('pointerdown', down)
    }
  })

  // The board that's been chosen swings hardest, and the post passes some of it on to the ones beside it. The owl turns to see.
  onpage((back) => {
    const all = [...document.querySelectorAll<HTMLElement>('nav button:is([data-tool], .last > :first-child)')], n = all.findIndex((b) => b.classList.contains('here'))
    if (n < 0) return
    touch(all[n], back ? 1 : -1, back ? -1 : 1, 1.7)
    for (const [i, hard] of [[n - 1, 0.42], [n + 1, 0.42], [n - 2, 0.16], [n + 2, 0.16]]) if (all[i]) {
      const id = setTimeout(() => { ripples.delete(id); touch(all[i], 1, back ? -1 : 1, hard) }, 30 + Math.abs(i - n) * 34)
      ripples.add(id)
    }
    owl.querySelector('.face')?.animate([{ transform: 'none' }, { transform: `translate(${-1.2 * way()}px, 1.6px) rotate(${-7 * way()}deg)`, offset: 0.2 }, { transform: `translate(${-1.2 * way()}px, 1.6px) rotate(${-7 * way()}deg)`, offset: 0.7 }, { transform: 'none' }], { duration: 1500, easing: 'ease-in-out' })
  })
</script>

<div class="post"></div>
<svg class="tuft" viewBox="0 0 90 34" aria-hidden="true"><path d="M8 34C7 22 3 15 0 11c6 4 10 9 12 15C12 15 11 8 8 2c7 8 9 17 9 25 1-9 5-16 11-20-4 8-6 15-5 24 2-8 6-13 11-16-4 6-5 12-5 19zM52 34c0-9 2-16 7-22-1 7-1 11 0 15 2-9 6-16 13-21-4 9-6 16-6 22 3-7 8-11 15-13-6 5-9 11-10 19z" /></svg>
<div class="roof">
  <svg class="owl" viewBox="0 0 30 34" bind:this={owl} aria-hidden="true">
    <path class="body" d="M15 5C8 5 5 10 5 17c0 8 3 14 10 14s10-6 10-14C25 10 22 5 15 5z" /><path class="belly" d="M15 14c-4 0-6 3-6 8s2 8 6 8 6-3 6-8-2-8-6-8z" />
    <path class="wing" d="M6 13c-3 5-2 12 2 16 1-5 0-11-2-16zM24 13c3 5 2 12-2 16-1-5 0-11 2-16z" /><path class="marks" d="M12.500 21l1 1.400 1-1.400M15.500 21l1 1.400 1-1.400M14 24.600l1 1.400 1-1.400" /><path class="toes" d="M11.500 30.500v2.500M13.500 30.700v2.500M16.500 30.700v2.500M18.500 30.500v2.500" />
    <g class="face"><path class="head" d="M5 4.500c1.500 0 3 .600 4 1.500 1.800-.900 3.800-1.300 6-1.300s4.200.400 6 1.300c1-.900 2.500-1.500 4-1.500-.600 1.300-.700 2.700-.300 4.100.900 4.200-3.500 7.900-9.700 7.900S4.400 12.800 5.300 8.600C5.700 7.200 5.600 5.800 5 4.500z" /><circle class="disc" cx="10.800" cy="10.400" r="4.100" /><circle class="disc" cx="19.200" cy="10.400" r="4.100" />
      <g class="open"><circle class="iris" cx="10.800" cy="10.400" r="2.800" /><circle class="iris" cx="19.200" cy="10.400" r="2.800" /><g class="pupils"><circle cx="10.800" cy="10.400" r="1.500" /><circle cx="19.200" cy="10.400" r="1.500" /></g><g class="lids"><circle cx="10.800" cy="10.400" r="3.400" /><circle cx="19.200" cy="10.400" r="3.400" /></g></g>
      <path class="shut" d="M8.300 10.600c1.400 1.400 3.600 1.400 5 0M16.700 10.600c1.400 1.400 3.600 1.400 5 0" /><path class="beak" d="M15 11.300l1.400 1.500L15 15.200l-1.400-2.400z" /></g>
  </svg>
  <svg class="shingles" viewBox="0 0 {roof.w} {roof.h}" preserveAspectRatio="none" aria-hidden="true">
    <path class="under" d="M0 50.500L9 54H247l9-3.500-8-5H8z" />{#each roof.list as s}<path class="k{s.c}" d={s.d} />{/each}{#each roof.moss as d}<path class="moss" {d} />{/each}
    <path class="ridge" d="M22 5.200l212-.700 3 2.400-1.500 5.500-215 .300-1.500-5z" /><path class="crest" d="M22.500 5.800l211-.500" />
  </svg>
</div>

<style>
  .post { position: absolute; inset-inline-start: var(--post-x); top: calc(var(--roof) + 8px); bottom: calc(var(--foot) * -1); width: var(--post-w); background: var(--i-post) 0 0 / 100% auto; }
  .post:dir(rtl) { scale: -1 1; }
  .tuft { position: absolute; inset-inline-start: calc(var(--post-x) - 32px); bottom: calc(var(--foot) * -1 - 3px); width: 90px; height: 34px; fill: var(--front); }
  .roof { position: absolute; inset-inline: -7px -4px; top: var(--roof-y); height: calc(var(--roof) - var(--roof-y) + 9px); }
  .shingles { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; }
  .k1 { fill: var(--shake-1); } .k2 { fill: var(--shake-2); } .k3 { fill: var(--shake-3); } .k4 { fill: var(--shake-4); } .under { fill: var(--under); } .ridge { fill: var(--wood2); } .crest { fill: none; stroke: var(--hi); stroke-width: 1.2; opacity: 0.8; } .moss { fill: var(--moss); }
  .owl { position: absolute; inset-inline-end: 21%; bottom: calc(100% - 7px); width: 27px; height: 31px; overflow: visible; }
  .body, .head { fill: var(--owl-1); } .wing { fill: var(--owl-2); } .belly, .disc { fill: var(--owl-3); } .marks { fill: none; stroke: var(--owl-2); stroke-width: 1; stroke-linecap: round; stroke-linejoin: round; } .toes { stroke: #d89a45; stroke-width: 1.300; stroke-linecap: round; } .iris { fill: #ffc040; } .pupils circle { fill: #1a120b; } .lids circle { fill: var(--owl-1); } .beak { fill: #d89a45; } .shut { fill: none; stroke: var(--owl-2); stroke-width: 1.300; stroke-linecap: round; }
  .face { transform-origin: 15px 12px; } .open { display: none; } .lids { transform-origin: 15px 7px; transform: scaleY(0); animation: blink 9.700s infinite; } .pupils { animation: glance 17s ease-in-out infinite; }
  /* It sleeps through the morning. */
  :global(:root:not([data-tone='light'])) .open { display: block; } :global(:root:not([data-tone='light'])) .shut { display: none; }
  @keyframes blink { 0%, 58%, 60.400%, 93%, 95.200%, 97.400%, 100% { transform: scaleY(0); } 59%, 59.600%, 93.900%, 94.400%, 96.100%, 96.600% { transform: scaleY(1); } }
  @keyframes glance { 0%, 30%, 52%, 76%, 100% { transform: none; } 33%, 49% { transform: translate(-0.9px, 0.600px); } 79%, 92% { transform: translate(0.9px, 0.3px); } }
  :global([data-lite]) :is(.lids, .pupils) { animation: none; }
  :global(.slim) .owl { inset-inline-end: 50%; translate: calc(50% * var(--way)) 0; }
</style>
