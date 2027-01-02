<script lang="ts">
  // Behind Parchment: an open book. Its left page is the contents, and its right one is an old map with a ship on it. Drawn by scripts/worlds/parchment.mjs, in the colours of parchment.css.
  import { onMount } from 'svelte'
  import { ink, type Art } from './ink'
  import { ondone, onpage } from './moves.svelte'
  import drawn from './parchment.json'

  const { map } = drawn, art = { ...drawn.art } as Art
  const again = (from: string, body: (b: string) => string) => ({ ...art[from], body: body(art[from].body) })
  // Some boxes are others in different colours: what you point at is on darker paper, and what deletes is in the red of warnings whatever the main colour is.
  for (const i of [0, 1, 2]) art[`over${i}`] = again(`btn${i}`, (b) => b.replace(/\{page\}(?!.*\{page\})/s, '{wash}'))
  for (const d of ['', '-down']) art[`harm${d}`] = again(`pour${d}`, (b) => b.replace(/\{pour\}/g, '{bad}').replace(/\{deep\}/g, '{badly}').replace(/\{glint\}/g, '{badlit}'))
  art.hold = again('ring', (b) => b.replace(/\{focus\}/g, '{pour}')); art.score = again('under', (b) => b.replace(/\{pale\}/g, '{pour}'))
  const COLOURS = { ink: '--k-ink', pale: '--k-pale', soft: '--k-soft', edge: '--edge', page: '--surface', wash: '--k-wash', sheet: '--k-sheet', shade: '--k-shade', pour: '--k-pour', deep: '--k-deep', glint: '--k-glint', onpour: '--on-pour', focus: '--focus', bad: '--bad', badly: '--k-badly', badlit: '--k-badlit' }
  const reach = (name: string) => /^(btn|over|down|pour|harm)/.test(name) ? '5px 5px 8px' : /^plate/.test(name) ? '5px 11px 11px 5px' : /^(mark|slip|sheet|roll|thumb)/.test(name) ? '0px' : /^(under|score)/.test(name) ? '0px 0px 5px 0px' : name === 'pull' ? '0px 0px 0px 1200px' : '5px'

  let needle = $state<SVGSVGElement>(), sail = $state<HTMLElement>(), run = $state<HTMLElement>(), wake = $state<SVGSVGElement>(), seal = $state<HTMLElement>()
  // ---- the ship. Every page of the book has a place along the way, and it sails there as the page is opened.
  const high = (x: number) => { const y = map.way.y, at = Math.max(0, Math.min(1, x)) * (y.length - 1), i = Math.min(y.length - 2, Math.floor(at)); return y[i] + (y[i + 1] - y[i]) * (at - i) }
  const place = () => { const all = [...document.querySelectorAll('nav button')], i = all.findIndex((b) => b.classList.contains('here')); return i < 0 ? 0.5 : 0.03 + (0.9 * i) / (all.length - 1) }
  const ship = (x: number) => ({ transform: `translate(${x * 100}%, ${high(x) * 100}%)` })
  // The red part of the way is a window that slides along it, with the line inside sliding back just as fast. Both are the graphics card's work.
  const shown = (x: number) => ({ transform: `translateX(${x * 100 - 100}%)` }), back = (x: number) => ({ transform: `translateX(${100 - x * 100}%)` })
  let from = 0.5, at = 0.5, going: Animation[] = []
  function go(to: number, calm = false) {
    if (!sail || !run || !wake) return
    const now = going[0]?.playState === 'running' ? from + (at - from) * (going[0].effect?.getComputedTiming().progress ?? 1) : at
    for (const a of going) a.cancel()
    from = now; at = to; going = []
    sail.style.transform = ship(to).transform; run.style.transform = shown(to).transform; wake.style.transform = back(to).transform
    if (calm || Math.abs(to - now) < 0.004) return
    sail.classList.toggle('home', to < now)
    const o = { duration: 800 + 1700 * Math.min(1, Math.abs(to - now) * 1.5), easing: 'cubic-bezier(.35,.05,.25,1)' }
    going = [sail.animate(Array.from({ length: 13 }, (_, i) => ship(now + ((to - now) * i) / 12)), o), run.animate([shown(now), shown(to)], o), wake.animate([back(now), back(to)], o)]
  }
  onMount(() => { go(place(), true); return ink(art, COLOURS, reach) })

  // ---- a new page: the leaf turns over, the bookmark is pulled along with its tail behind it, the compass swings, and the ship sets off
  onpage((back) => {
    const way = getComputedStyle(document.documentElement).direction === 'rtl' ? -1 : 1, main = document.querySelector('main'), nav = document.querySelector('nav')
    const leaf = (deg: number, o: number) => ({ transform: `perspective(1900px) rotateY(${deg * way}deg)`, opacity: o })
    main?.animate(back ? [leaf(-96, 1), { ...leaf(-22, 1), offset: 0.62 }, leaf(0, 0)] : [leaf(0, 1), { ...leaf(-72, 1), offset: 0.66 }, leaf(-97, 0.6)], { duration: back ? 300 : 340, easing: back ? 'cubic-bezier(.3,.6,.4,1)' : 'cubic-bezier(.3,.3,.5,1)', pseudoElement: '::after' })
    const s = back ? 1 : -1, bent = (deg: number, x: number, offset: number) => ({ transform: `skewY(${deg * s}deg) scaleX(${x})`, offset })
    if (nav?.querySelector('.studio .here')) nav.animate([{ transform: 'scale(1.06, .9)' }, { transform: 'scale(.985, 1.03)', offset: 0.5 }, { transform: 'none' }], { duration: 300, easing: 'ease-out', pseudoElement: '::before' })
    else nav?.animate([bent(0, 1, 0), bent(6.5, 0.96, 0.26), bent(-3, 1.02, 0.55), bent(1.2, 0.995, 0.78), bent(0, 1, 1)], { duration: 480, easing: 'ease-out', pseudoElement: '::before' })
    needle?.animate([0, back ? -34 : 34, back ? 21 : -21, back ? -11 : 11, back ? 5 : -5, 0].map((a) => ({ transform: `rotate(${a}deg)` })), { duration: 2000, easing: 'ease-out' })
    go(place())
  })
  // ---- a job's done: a seal is pressed beside the title, and then it's signed again. It lies on the page, under everything that's somebody's work.
  ondone(() => {
    const title = document.querySelector('main section > header h1'), box = title?.getBoundingClientRect(), page = seal?.parentElement?.getBoundingClientRect()
    if (!seal || !title || !box || !page) return
    seal.style.left = `${Math.min(box.right + 26, innerWidth - 200) - page.left}px`; seal.style.top = `${box.top + box.height / 2 - 24 - page.top}px`
    const at = (scale: number, turn: number, opacity: number, offset: number) => ({ transform: `scale(${scale}) rotate(${turn}deg)`, opacity, offset })
    seal.animate([at(2, -26, 0, 0), at(0.9, -10, 1, 0.11), at(1.05, -12, 1, 0.17), at(1, -11, 1, 0.23), at(1, -11, 1, 0.84), at(1, -11, 0, 1)], { duration: 1450, easing: 'ease-out' })
    title.animate({ clipPath: ['inset(0 100% 0 0)', 'inset(0 0 0 0)'] }, { duration: 420, delay: 200, fill: 'backwards', easing: 'cubic-bezier(.3,.7,.3,1)', pseudoElement: '::after' })
  })
</script>

<div class="leaf left"></div>
<div class="leaf right">
  <svg class="land" viewBox="0 -112 365 145"><path class="skin" d={map.land.skin} /><path d={map.land.lines} /><path d={map.land.fine} /></svg>
  <div class="worm"><div class="dip"><svg class="body" viewBox="-35 -100 300 100"><path class="skin" d={map.worm.skin} /><path class="skin" d={map.worm.holes} /><path d={map.worm.lines} /><path d={map.worm.fine} /></svg></div><svg viewBox="-35 -4 300 26"><path d={map.worm.water} /></svg></div>
  <div class="bottle"><svg class="float" viewBox="-50 -36 110 75"><path class="skin" d={map.bottle.skin} /><path d={map.bottle.lines} /></svg><svg class="water" viewBox="-50 -36 110 75"><path d={map.bottle.water} /></svg></div>
  <svg class="rose" viewBox="-100 -122 200 222"><path d={map.rose.ring} /><path d={map.rose.lily} /></svg><svg class="rose needle" viewBox="-100 -122 200 222" bind:this={needle}>{#each [map.rose.small, map.rose.big] as s}<path class="skin" d={s.back} /><path d={s.star} /><path d={s.dark} />{/each}</svg>
  <div class="way">
    <svg class="dots" viewBox="0 0 1000 100" preserveAspectRatio="none"><path d={map.way.d} /></svg>
    <div class="run" bind:this={run}><svg class="dots" viewBox="0 0 1000 100" preserveAspectRatio="none" bind:this={wake}><path d={map.way.d} /></svg></div>
    <svg class="cross" viewBox="-12 -12 24 24" style="top:{high(1) * 100}%"><path d={map.way.cross} /></svg>
    <div class="sail" bind:this={sail}><div class="ship"><svg class="rock" viewBox="-70 -98 145 135"><path class="skin" d={map.ship.skin} /><path d={map.ship.lines} /><path d={map.ship.fine} /></svg><svg class="water" viewBox="-70 -98 145 135"><path d={map.ship.water} /></svg></div></div>
  </div>
  <i class="candle"></i>
  <i class="seal" bind:this={seal}></i>
</div>
<div class="gutter"></div>

<style>
  .leaf { position: absolute; inset-block: 9px 12px; border: 1px solid #0000; border-image: var(--f-leaf); }
  .left { inset-inline-start: 11px; width: calc(var(--spine) - 11px); } .right { inset-inline: var(--spine) 12px; }
  /* The edges of the pages underneath. */
  .leaf::before, .leaf::after { content: ''; position: absolute; z-index: -1; inset: 3px -4px -4px; background: var(--b-under); border: 1px solid #0000; border-image: var(--f-leaf); } .leaf::after { z-index: -2; inset: 6px -7.500px -7px; }
  .gutter { position: absolute; inset-block: 9px 12px; inset-inline-start: calc(var(--spine) - 46px); width: 100px; background: linear-gradient(90deg, #0000, var(--b-fold) 44%, var(--b-crease) 46%, var(--b-crease) 46.800%, var(--b-fold) 49%, #0000); }
  .right > * { --land: clamp(150px, 23vw, 350px); --rose: clamp(110px, 15vw, 230px); } .right svg { display: block; overflow: visible; fill: var(--b-map); } .right svg .skin { fill: var(--b-page); }
  .land, .rose, .worm, .bottle, .way { position: absolute; }
  .land { bottom: 96px; inset-inline-start: 26px; width: var(--land); } .rose { bottom: 88px; inset-inline-end: 24px; width: var(--rose); } .needle { transform-origin: 50% 54.950%; }
  /* The sea lies between the mountains and the compass, clear of everything there is to read. */
  .way { bottom: 92px; height: 74px; inset-inline: calc(var(--land) + 48px) calc(var(--rose) + 52px); } .way:dir(rtl) { scale: -1 1; }
  .dots, .run, .sail { position: absolute; inset: 0; width: 100%; height: 100%; } .run { overflow: clip; } .right .dots { fill: none; stroke: var(--b-map); stroke-width: 2; stroke-linecap: round; stroke-dasharray: 7 6 8.500 6.500 6 5.500; } .dots path { vector-effect: non-scaling-stroke; } .right .run .dots { stroke: var(--b-way); stroke-width: 2.400; }
  .right .cross { position: absolute; left: 100%; width: 24px; translate: 2px -50%; fill: var(--b-way); }
  .ship { position: absolute; width: 74px; translate: -50% -74%; transition: scale 0.26s; } .ship .water { position: absolute; inset: 0; } .sail:global(.home) .ship { scale: -1 1; }
  .rock { transform-origin: 46% 82%; animation: parchment-rock 7s ease-in-out infinite alternate; } @keyframes parchment-rock { from { transform: rotate(-2.400deg) translateY(1px); } to { transform: rotate(2.400deg) translateY(-1px); } }
  .bottle { top: 41%; inset-inline-start: 2.5%; width: clamp(64px, 8.500vw, 130px); } .bottle .water { position: absolute; inset: 0; } .float { transform-origin: 50% 70%; animation: parchment-float 6s ease-in-out infinite alternate; } @keyframes parchment-float { from { transform: rotate(-5deg) translateY(1.500px); } to { transform: rotate(6deg) translateY(-1.500px); } }
  /* The serpent looks about, and then it dives for a while. */
  .worm { top: 12%; inset-inline-end: 5%; width: clamp(150px, 20vw, 310px); } .dip { overflow: clip; overflow-clip-margin: 0; padding-top: 6px; } .body { animation: parchment-dive 38s ease-in-out infinite; }
  @keyframes parchment-dive { 0%, 14%, 28%, 42%, 56%, 100% { transform: translateY(0); } 7%, 21%, 35%, 49% { transform: translateY(4%); } 64%, 80% { transform: translateY(108%); } 91% { transform: translateY(-3%); } }
  /* By candlelight, in the dark tone only. */
  .candle { display: none; position: absolute; inset: 0; background: radial-gradient(60% 70% at 88% 4%, #f0a04026, #d9822b12 45%, #0000 75%); animation: parchment-candle 7s ease-in-out infinite; } :global([data-tone='dark']) .candle { display: block; }
  @keyframes parchment-candle { 0%, 100% { opacity: 0.95; } 18% { opacity: 0.72; } 31% { opacity: 1; } 52% { opacity: 0.8; } 60% { opacity: 0.92; } 82% { opacity: 0.66; } }
  .seal { position: absolute; width: 48px; height: 48px; opacity: 0; background: var(--i-seal) center / contain no-repeat; }
  :global([data-lite]) :is(.rock, .float, .body, .candle) { animation: none; }
</style>
