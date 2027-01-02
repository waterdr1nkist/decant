<script lang="ts" module>
  import type { Cut } from './stained.cut'
  /** The window as it was last cut, and the pane the sun is behind. Stained.svelte throws its light on the wall. */
  class Glass { cut = $state.raw<Cut | null>(null); here = $state('') }
  export const glass = new Glass()
</script>

<script lang="ts">
  // The window the sidebar is. It measures where the tools are and has a window cut to fit them (see stained.cut.ts), which is done again whenever anything
  // there changes: a tool hidden, a longer language, larger text, a lower window. The glass is behind the buttons, with the light between it and the lead.
  import { onMount, tick } from 'svelte'
  import { fade } from 'svelte/transition'
  import { lite, still } from '../../lib/feel'
  import { ondone } from './moves.svelte'
  import { glaze, type Box, type Cell, type Pane } from './stained.cut'
  const u = $props.id()
  let host: HTMLElement, sheets: HTMLElement[] = $state([])
  const cut = $derived(glass.cut), list = $derived(cut?.plan.list?.box ?? null)
  const here = $derived(cut?.panes.find((p) => p.id === glass.here) ?? null)

  function measure() {
    const nav = host.closest('nav')
    if (!nav || !nav.offsetWidth) return
    const o = nav.getBoundingClientRect(), all = <T extends Element = HTMLElement>(on: string, of: ParentNode = nav) => [...of.querySelectorAll<T>(on)].filter((el) => el.getClientRects().length)
    const box = (el: Element | Range, dy = 0): Box => { const r = el.getBoundingClientRect(); return { x: r.x - o.x, y: r.y - o.y + dy, w: r.width, h: r.height } }
    /** What's on a button, as large as it really is: a box of words is often wider than they are. */
    const keep = (el: HTMLElement, dy: number): Box => {
      const parts = all<HTMLElement>(':scope > svg, :scope > span, :scope > strong', el).map((p) => { if (p.tagName === 'svg') return box(p, dy); const r = document.createRange(); r.selectNodeContents(p); return box(r, dy) }).filter((p) => p.w)
      const x = Math.min(...parts.map((p) => p.x)), y = Math.min(...parts.map((p) => p.y))
      return parts.length ? { x, y, w: Math.max(...parts.map((p) => p.x + p.w)) - x, h: Math.max(...parts.map((p) => p.y + p.h)) - y } : box(el, dy)
    }
    const cells = (on: string, of: ParentNode = nav, dy = 0): Cell[] => all<HTMLElement>(on, of).map((el, i) => ({ ...box(el, dy), id: name(el, i), keep: keep(el, dy) }))
    const brand = box(nav.querySelector('.brand')!), logo = box(nav.querySelector('.brand .logo')!), seek = box(nav.querySelector('.brand .seek')!), roll = nav.querySelector<HTMLElement>('.files .scroll'), slim = !!nav.closest('.slim')
    const at = roll && box(roll), down = roll && at ? roll.scrollTop - at.y : 0
    const groups = roll ? all('.group', roll).map((g) => ({ head: all('.head', g).map((h) => box(h, down))[0] ?? null, cells: cells('button', g, down) })).filter((g) => g.cells.length) : []
    const long = Math.max(0, ...groups.flatMap((g) => g.cells.map((c) => c.y + c.h))), top = logo.y - (slim ? 5 : 7)
    glass.cut = glaze({
      w: o.width, h: o.height, slim, head: Math.min(brand.h, o.width * (slim ? 0.62 : 0.55)), eye: { x: seek.x + seek.w / 2, y: seek.y + seek.h / 2, r: seek.w / 2 },
      strips: [{ x: 0, y: top, w: o.width, h: brand.y + brand.h - top }, ...all('.handy').map((h) => box(h)).filter((b) => b.h > 6)],
      top: cells('.studio .tray button'), end: cells('.end button'), list: at && groups.length ? { box: { ...at, h: Math.min(at.h, long) }, groups } : null,
    }, u)
    glass.here = names(nav.querySelector('.here'))
    void tick().then(() => slide(roll))
  }
  const name = (el: Element, i = 0) => (el as HTMLElement).dataset.tool ?? (el.classList.contains('help') ? 'help' : el.classList.contains('new') ? `new${i}` : 'settings'), names = (el: Element | null) => (el ? name(el) : '')

  // ---- the list scrolls, and its glass goes with it. The browser does that by itself, in step with the words, so neither ever runs ahead.
  let slides: Animation[] = []
  function slide(roll: HTMLElement | null) {
    slides.forEach((a) => a.cancel()); slides = []
    const more = roll ? roll.scrollHeight - roll.clientHeight : 0
    if (!roll || more < 1) return
    const Line = (window as unknown as { ScrollTimeline: new (o: { source: Element; axis: string }) => AnimationTimeline }).ScrollTimeline
    slides = sheets.filter(Boolean).map((el) => el.animate({ transform: ['none', `translateY(${-more}px)`] }, { timeline: new Line({ source: roll, axis: 'block' }), fill: 'both' } as KeyframeAnimationOptions))
  }

  // ---- hover, press and a job that's done
  type Touch = Pane & { k: number; px: number; py: number }
  let glint = $state.raw<Touch | null>(null), fog = $state.raw<(Touch & { off: boolean }) | null>(null), k = 0
  const touch = (e: PointerEvent): Touch | null => {
    const el = (e.target as Element | null)?.closest?.('nav button') as HTMLElement | null, nav = host.closest('nav')!, roll = nav.querySelector('.files .scroll'), pane = el && cut?.panes.find((p) => p.id === name(el, [...nav.querySelectorAll('.end button')].indexOf(el)))
    if (!pane) return null
    const o = nav.getBoundingClientRect(), by = pane.listed && roll && list ? list.y - roll.scrollTop : 0
    return { ...pane, k: ++k, px: e.clientX - o.x, py: e.clientY - o.y - by }
  }
  let chase = $state(0)
  ondone(() => { chase++ })

  onMount(() => {
    const nav = host.closest('nav')!, sizes = new ResizeObserver(measure)
    const look = () => { sizes.disconnect(); for (const el of [nav, ...nav.querySelectorAll('.brand, .brand .logo, .handy, .scroll, .group, .head, .tray button, .tray button > span')]) sizes.observe(el) }
    const watch = new MutationObserver((all) => {
      // Its own drawing changes too, which has nothing to say about where the tools are.
      const real = all.filter((m) => !host.contains(m.target))
      if (real.some((m) => m.type === 'childList' || m.type === 'characterData')) look()
      if (real.some((m) => m.type === 'attributes')) { glass.here = names(nav.querySelector('.here')); if (glint?.id === glass.here) glint = null }
    })
    watch.observe(nav, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ['class'] })
    const over = (e: PointerEvent) => { const t = touch(e); if (!t || t.id === glass.here) glint = null; else if (t.id !== glint?.id && !still() && !lite()) glint = t }, away = () => (glint = null)
    const down = (e: PointerEvent) => { const t = e.button ? null : touch(e); if (t && !still()) fog = { ...t, off: false } }, up = () => { if (fog && !fog.off) fog = { ...fog, off: true } }
    nav.addEventListener('pointerover', over); nav.addEventListener('pointerleave', away); nav.addEventListener('pointerdown', down); addEventListener('pointerup', up); addEventListener('pointercancel', up)
    look(); measure()
    return () => { sizes.disconnect(); watch.disconnect(); slides.forEach((a) => a.cancel()); nav.removeEventListener('pointerover', over); nav.removeEventListener('pointerleave', away); nav.removeEventListener('pointerdown', down); removeEventListener('pointerup', up); removeEventListener('pointercancel', up); glass.cut = null }
  })
  /** How many panes are lower than this one, which is when the light gets to it. */
  const below = (cut: Cut, p: Cut['panes'][number]) => { const y = (q: typeof p) => q.y + (q.listed ? cut.plan.list!.box.y : 0); return cut.panes.filter((q) => y(q) > y(p) + 4 || (Math.abs(y(q) - y(p)) <= 4 && q.x > p.x)).length }
</script>

{#snippet lights(listed: boolean, v: string)}
  <!-- Between the glass and the lead: the pane that's lit, the glint on the one that's pointed at, and the breath of a finger on the one that's pressed. -->
  <svg class="lights">
    <defs><radialGradient id="{v}fog"><stop stop-color="#fff" stop-opacity=".8" /><stop offset=".45" stop-color="#fff" stop-opacity=".42" /><stop offset="1" stop-color="#fff" stop-opacity="0" /></radialGradient>
      <radialGradient id="{v}core" cx=".5" cy=".42" r=".6"><stop style="stop-color:var(--lift)" /><stop offset="1" style="stop-color:var(--lift)" stop-opacity="0" /></radialGradient></defs>
    {#each here && here.listed === listed ? [here] : [] as p (p.id)}<clipPath id="{v}{p.id}"><path d={p.d} /></clipPath><g class="sunlit" clip-path="url(#{v}{p.id})" in:fade={{ duration: still() ? 0 : 150, delay: still() ? 0 : 40 }} out:fade={{ duration: still() ? 0 : 190 }}>
      <path class="full" d={p.d} /><path d={p.d} fill="url(#{u}g1)" /><path d={p.d} fill="url(#{v}core)" /><path class="low" d={p.d} /><path class="high" d={p.d} /></g>{/each}
    {#if glint && glint.listed === listed}{#key glint.k}<clipPath id="{v}glint"><path d={glint.d} /></clipPath><g clip-path="url(#{v}glint)" out:fade={{ duration: still() ? 0 : 160 }}><path class="hint" d={glint.d} /><path class="glint" d="M{glint.x - glint.w / 2 - glint.h - 52} {glint.y + glint.h / 2 + 8}l{glint.h + 16} {-glint.h - 16}h24l{-glint.h - 16} {glint.h + 16}z" style="--far:{glint.w + glint.h + 90}px" /></g>{/key}{/if}
    {#if fog && fog.listed === listed}{#key fog.k}<clipPath id="{v}press"><path d={fog.d} /></clipPath><g clip-path="url(#{v}press)" class={['press', { off: fog.off }]}><path class="dull" d={fog.d} /><circle class="breath" cx={fog.px} cy={fog.py} r="42" fill="url(#{v}fog)" /></g>{/key}{/if}
    {#if chase && cut}{#key chase}{#each cut.panes as p (p.id)}{#if p.listed === listed}<path class="chase" d={p.d} style="--i:{below(cut, p)}" />{/if}{/each}{#if !listed}<circle class="chase" cx={cut.plan.eye.x} cy={cut.plan.eye.y} r={cut.plan.eye.r + 22} style="--i:{cut.panes.length};fill:url(#{v}fog)" />{/if}{/key}{/if}
  </svg>
{/snippet}

<div class="stained-window" bind:this={host}>
  {#if cut}
    <svg class="glass">{@html cut.glass}</svg>{@render lights(false, `${u}f`)}
    {#if list}<div class="list" style:top="{list.y}px" style:height="{list.h}px"><div class="sheet" bind:this={sheets[0]}><svg class="glass">{@html cut.listGlass}</svg>{@render lights(true, `${u}l`)}</div></div>
      <div class="list front" style:top="{list.y}px" style:height="{list.h}px"><div class="sheet" bind:this={sheets[1]}><svg class="leads">{@html cut.listLead}</svg></div><i class="up"></i><i class="down"></i></div>{/if}
    <svg class="leads front">{@html cut.lead}</svg>
  {/if}
</div>

<style>
  .stained-window { display: contents; }
  svg, .list, .sheet { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; }
  .glass, .lights, .list { z-index: -5; } .front { z-index: -1; }
  .list { bottom: auto; overflow: clip; overflow-clip-margin: 0px; } .sheet { will-change: transform; }
  /* There's more above or below: those panes go in behind the lead, into its shadow. */
  .list i { position: absolute; inset: 0 0 auto; height: 14px; opacity: 0; transition: opacity 0.15s; background: linear-gradient(#0009, #0000); } .list .down { inset: auto 0 0; rotate: 180deg; }
  .full { fill: var(--pour); } .low, .high { fill: none; stroke: #000; stroke-opacity: 0.2; stroke-width: 6; transform: translate(-1.5px, -1.7px); } .high { stroke: #fff; stroke-opacity: 0.6; transform: translate(1.5px, 1.7px); }
  .hint { fill: #fff; opacity: 0.13; animation: stained-kindle 0.12s; } .glint { fill: #fff; opacity: 0.4; animation: stained-glint 0.5s cubic-bezier(0.3, 0.1, 0.4, 1) both; }
  .dull { fill: #10131a; opacity: 0.22; } .breath { transform-box: fill-box; transform-origin: center; animation: stained-breathe 0.1s ease-out; } .off .breath { animation: stained-clear 0.6s ease-in both; } .off .dull { opacity: 0; transition: opacity 0.16s; }
  .chase { fill: color-mix(in oklab, var(--pour), #fff 62%); opacity: 0; animation: stained-chase 0.46s calc(var(--i) * 58ms) ease-out both; }
  :global(nav:has(.scroll.above)) .up, :global(nav:has(.scroll.below)) .down { opacity: 1; }
</style>
