<script module lang="ts">
  // Yu Gothic is airy and clear-cut, and it's in every Windows. Its Cyrillic, arrows and dots are as wide as its Japanese letters though, so only its Latin
  // is borrowed, under a name of its own. Everything else falls through to what comes after it in the list.
  const LATIN = 'U+20-7E, U+A0-A6, U+A8-AF, U+B2-B5, U+B8-D6, U+D8-F6, U+F8-24F, U+1E00-1EFF, U+2013-2014, U+2018-201A, U+201C-201E, U+20AC'
  for (const [weight, ...names] of [['100 349', 'Yu Gothic Light', 'YuGothic-Light'], ['350 549', 'Yu Gothic Medium', 'YuGothic-Medium'], ['550 900', 'Yu Gothic Bold', 'YuGothic-Bold']]) document.fonts.add(new FontFace('Polar', names.map((n) => `local('${n}')`).join(','), { weight, unicodeRange: LATIN }))
</script>
<script lang="ts">
  // Behind Northern Lights: a short winter day, a snowstorm at dusk, or a night with the aurora over the hills, seen through a window with frost on it.
  // The land is drawn by scripts/worlds/polar.mjs, the aurora by polar.sky.ts and the frost by polar.frost.ts.
  import { onMount } from 'svelte'
  import { lite, still } from '../../lib/feel'
  import { tone } from '../../lib/settings.svelte'
  import { ink, type Art } from './ink'
  import { ondone, onpage } from './moves.svelte'
  import { corner, crack, pane } from './polar.frost'
  import { aurora, NIGHTS } from './polar.sky'
  import art from './polar.json'

  const now = $derived(tone()), night = $derived(now === 'dark' || now === 'oled')
  let lights = $state<HTMLCanvasElement>(), stars = $state<HTMLCanvasElement>(), glint = $state<HTMLElement>(), gusts = $state<HTMLElement[]>([])
  const root = document.documentElement, v = art.view
  /** They last as long as the movement they stand for, and only its progress is used. So whatever slows the page's movements down slows the sky as well. */
  let breath: Animation | undefined, flare: Animation | undefined, wake = () => {}
  const part = (a?: Animation) => a?.effect?.getComputedTiming().progress ?? null
  const hold = [{ opacity: 1 }, { opacity: 1 }]
  /** What frost looks like in this light, and how much mist lies between its ferns. At night it's thin and blue, or it would be a grey veil over the sky. */
  const rime = $derived<[string, number]>(now === 'light' ? ['#ffffff', 0.62] : now === 'slate' ? ['#e3ecfa', 0.5] : ['#9fcbf2', 0.2])

  $effect(() => {
    const canvas = lights, look = now
    if (!canvas || look === 'light') return
    const storm = look === 'slate'
    let draw: ReturnType<typeof aurora>, frame = 0, last = 0, wait: ReturnType<typeof setTimeout>
    const fit = () => { canvas.width = Math.max(200, Math.round(innerWidth / 3)); canvas.height = Math.max(120, Math.round((innerHeight * 0.76) / 3)); draw = aurora(canvas) }
    const paint = () => { const f = part(flare), b = part(breath), lull = still() || lite(); draw(NIGHTS[look], 200 + (lull ? 0 : Number(document.timeline.currentTime ?? 0) / 1000), (storm ? 0 : 1) + (b === null || storm ? 0 : Math.sin(b * Math.PI) * 0.7), f === null ? -9 : -0.25 + f * 1.5) }
    // It drifts so slowly that 25 pictures a second are plenty. Through a storm it's only seen when it flares.
    const step = () => { const t = performance.now(); if (t - last > 38) { last = t; paint() } frame = storm && part(flare) === null ? 0 : requestAnimationFrame(step) }
    wake = () => { cancelAnimationFrame(frame); if (root.hasAttribute('data-idle') || document.hidden || still() || lite()) paint(); else step() }
    const size = () => { clearTimeout(wait); wait = setTimeout(() => { fit(); wake() }, 160) }, watch = new MutationObserver(() => wake())
    fit(); wake()
    watch.observe(root, { attributes: true, attributeFilter: ['data-idle', 'data-still', 'data-lite'] }); addEventListener('resize', size); document.addEventListener('visibilitychange', wake)
    return () => { cancelAnimationFrame(frame); clearTimeout(wait); watch.disconnect(); removeEventListener('resize', size); document.removeEventListener('visibilitychange', wake); wake = () => {} }
  })
  $effect(() => {
    const canvas = stars
    if (!canvas) return
    const c = canvas.getContext('2d')!
    let seed = 7
    const r = () => (seed = (seed * 16807) % 2147483647) / 2147483647
    c.fillStyle = '#e6f4ff'
    for (let i = 0; i < 260; i++) { const x = r() * canvas.width, y = r() ** 1.3 * canvas.height, s = 0.35 + r() ** 5 * 1.5; c.globalAlpha = 0.25 + r() * 0.65; c.beginPath(); c.arc(x, y, s, 0, 7); c.fill(); if (s > 1.3) { c.globalAlpha = 0.5; for (const [w, h] of [[s * 4, 0.35], [0.35, s * 4]]) { c.beginPath(); c.ellipse(x, y, w, h, 0, 0, 7); c.fill() } } }
  })
  // The pane on an empty page is part of the page, so its frost is handed over as a picture.
  $effect(() => {
    const sheet = new CSSStyleSheet(), [colour, thick] = rime
    let url = '', gone = false
    pane(1500, 920, colour, thick).toBlob((b) => { if (!b || gone) return; url = URL.createObjectURL(b); sheet.replaceSync(`:root{--p-frost:url("${url}")}`); document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet] })
    return () => { gone = true; URL.revokeObjectURL(url); document.adoptedStyleSheets = document.adoptedStyleSheets.filter((s) => s !== sheet) }
  })
  onMount(() => {
    const end = ink(art.pictures as Art, art.colours, () => '0px')
    // Ice cracks where it's pressed, and heals when it's let go.
    let heal: (() => void) | undefined
    const mend = () => { heal?.(); heal = undefined }
    const press = (e: PointerEvent) => {
      mend()
      const hit = e.button || still() || lite() ? null : (e.target as Element).closest?.('.btn, nav button, .seg label, .keys button, .presets button, .look')
      if (!hit || hit.matches(':disabled') || hit.closest('dialog, [popover]')) return
      heal = crack((hit.closest('nav .tray') && hit.querySelector('svg')) || (hit.closest('.keys') && hit.querySelector('span')) || hit, e.clientX, e.clientY)
    }
    addEventListener('pointerdown', press, true); for (const n of ['pointerup', 'pointercancel', 'blur'] as const) addEventListener(n, mend, true)
    return () => { end(); mend(); removeEventListener('pointerdown', press, true); for (const n of ['pointerup', 'pointercancel', 'blur'] as const) removeEventListener(n, mend, true) }
  })
  onpage((back) => {
    const way = (back ? -1 : 1) * (getComputedStyle(root).direction === 'rtl' ? -1 : 1)
    breath = lights?.animate(hold, 900)
    gusts.forEach((g, i) => g.animate([{ transform: `translateX(${way * 100}vw)`, opacity: 0 }, { opacity: 1, offset: 0.35 }, { transform: `translateX(${way * -900}px)`, opacity: 0 }], { duration: 560 + i * 110, delay: i * 30, easing: 'cubic-bezier(0.3, 0.2, 0.45, 1)' }))
  })
  ondone(() => {
    flare = lights?.animate(hold, 1400); wake()
    if (!night) glint?.animate([{ transform: 'translateX(-60vw)', opacity: 0 }, { opacity: 1, offset: 0.3 }, { opacity: 1, offset: 0.7 }, { transform: 'translateX(100vw)', opacity: 0 }], 1400)
  })
</script>

<div class="sky"></div>
{#if night}<canvas class="stars" width="1600" height="760" bind:this={stars}></canvas>{/if}
{#if now === 'light'}<div class="sun"><i class="halo"></i><i class="dog"></i><i class="dog far"></i><i class="disc"></i></div>{:else}<canvas class="lights" bind:this={lights}></canvas>{/if}
<svg class="view" viewBox="0 0 1600 470" preserveAspectRatio="xMidYMax slice">
  {#each v.far as m}<path class="f0" d={m.all} /><path class="f1" d={m.lit} />{/each}
  {#each v.hills as m}<path class="h0" d={m.all} /><path class="h3" d={m.gleam} /><path class="h1" d={m.lit} /><path class="h2" d={m.rock} />{/each}
  <path class="s0" d={v.field} /><path class="t0" d={v.woods.dark} /><path class="t1" d={v.woods.snow} />
  <g class="home" transform="translate(1168 319) scale(1.250)"><path class="smoke" d="M24-49c-3-7 4-11 1-18s5-12 2-20" /><path class="t0" d={art.cabin.gable} /><path class="tn" d={art.cabin.wall} /><path class="logs" d={art.cabin.logs} /><path class="tn" d={art.cabin.door} /><path class="tn" d={art.cabin.stack} /><path class="spill" d={art.cabin.light} /><path class="pane" d={art.cabin.pane} /><path class="cross" d={art.cabin.cross} /><path class="t1" d={art.cabin.roof} /><path class="t2" d={art.cabin.under} /><path class="t1" d={art.cabin.hat} /></g>
  <path class="s1" d={v.slope} /><path class="tn" d={v.edge.dark} /><path class="t1" d={v.edge.snow} /><path class="tn" d={v.brink.dark} /><path class="t1" d={v.brink.snow} />
</svg>
{#each [0, 2, 1] as n, i}<svg class="tree t-{i}" viewBox="-90 -304 180 310"><path class="tn" d={art.spruce[n].dark} /><path class="t1" d={art.spruce[n].snow} /><path class="t2" d={art.spruce[n].shade} /></svg>{/each}
<div class={['snow', { storm: now === 'slate' }]}><i></i><i></i><i></i></div>
{#each [18, 47, 74] as y, i}<i class="gust" style="top:{y}%" bind:this={gusts[i]}></i>{/each}
{#if !night}<i class="glint" bind:this={glint}></i>{/if}
{#each [3, 11, 23, 31] as seed, i}<canvas class="frost c{i}" width="420" height="420" {@attach (el) => corner(el, seed, ...rime)}></canvas>{/each}

<style>
  .sky, .stars, .lights { position: absolute; inset: 0; width: 100%; height: 100%; } .sky { background: var(--p-sky); } .stars { object-fit: cover; object-position: 50% 0; opacity: var(--p-stars); } .lights { height: 76%; }
  .sun { position: absolute; left: 78%; top: 43%; } .sun i { position: absolute; translate: -50% -50%; }
  .disc { width: 62px; height: 62px; background: radial-gradient(closest-side, #fffdf4 0 54%, #fff3d6d9 62%, #ffe9c200); border-radius: 50%; }
  .halo { width: 470px; height: 470px; background: radial-gradient(closest-side, #fff6e4 0, #ffefd780 16%, #ffe8d01f 52%, #ffe0cf08 82%, #ffb9a45e 86.500%, #fff3cf8f 89.500%, #cfe6ff57 93%, #fff0 100%); }
  .dog { left: -205px; width: 74px; height: 96px; background: radial-gradient(closest-side, #fff8e8 0 8%, #ffe2a8d9 24%, #ffbfa285 48%, #ffc9b000); } .dog.far { left: 205px; }
  .view { position: absolute; left: 0; bottom: calc(var(--bank) + 34px); width: 100%; height: clamp(230px, 46%, 620px); overflow: visible; }
  .f0 { fill: var(--p-far); } .f1 { fill: var(--p-far-lit); } .h0 { fill: var(--p-hill); } .h1 { fill: var(--p-hill-lit); } .h2 { fill: var(--p-hill-rock); } .h3 { fill: var(--p-hill-gleam); } .s0 { fill: var(--p-field); } .s1 { fill: var(--p-slope); }
  .t0 { fill: var(--p-tree); } .tn { fill: var(--p-tree-near); } .t1 { fill: var(--p-tree-snow); } .t2 { fill: var(--p-tree-shade); }
  .logs { fill: none; stroke: var(--p-tree-shade); stroke-width: 0.6; opacity: 0.45; } .pane { fill: var(--p-glow); } .cross { fill: none; stroke: var(--p-tree-near); stroke-width: 1; } .spill { fill: var(--p-glow); opacity: 0.34; } .smoke { fill: none; stroke: var(--p-tree-snow); stroke-width: 2.4; stroke-linecap: round; opacity: 0.3; transform-origin: 24px -49px; animation: polar-smoke 7s ease-in-out infinite alternate; }
  @keyframes -global-polar-smoke { from { transform: skewX(-5deg); } to { transform: skewX(9deg); } }
  .tree { position: absolute; overflow: visible; bottom: calc(var(--bank) + 4px); } .t-0 { left: -46px; height: clamp(170px, 41%, 470px); } .t-1 { left: 92px; height: clamp(90px, 21%, 240px); } .t-2 { right: -34px; height: clamp(130px, 32%, 380px); }
  .snow, .snow i { position: absolute; inset: 0; } .snow { opacity: var(--p-falls); } .snow i { inset: -320px -40px 0; background: var(--i-flakes-1) 0 0 / 320px; animation: polar-fall-1 13s linear infinite; } .snow i + i { background: var(--i-flakes-2) 90px 0 / 260px; animation: polar-fall-2 17s linear infinite; } .snow i + i + i { background: var(--i-flakes-3) 20px 0 / 200px; animation: polar-fall-3 20s linear infinite; }
  @keyframes -global-polar-fall-1 { to { transform: translate(0, 320px); } } @keyframes -global-polar-fall-2 { to { transform: translate(0, 260px); } } @keyframes -global-polar-fall-3 { to { transform: translate(0, 200px); } }
  .storm i, .storm i + i, .storm i + i + i { inset: -300px 0 0 -420px; background: var(--i-storm) 0 0 / 420px; animation: polar-storm 2.3s linear infinite; } .storm i + i { opacity: 0.6; background-position: 170px 90px; animation-duration: 3.4s; } .storm i + i + i { opacity: 0.4; background-position: 300px 210px; animation-duration: 4.9s; }
  @keyframes -global-polar-storm { to { transform: translate(420px, 300px); } }
  .gust { position: absolute; left: 0; width: 900px; height: 130px; background: var(--i-wisp); opacity: 0; } .glint { position: absolute; top: 4%; left: 0; width: 60vw; height: 46%; background: var(--i-glints); mask: linear-gradient(90deg, #0000, #000 40% 60%, #0000); opacity: 0; }
  .frost { position: absolute; top: 0; left: 0; width: min(420px, 44vw); height: auto; opacity: var(--p-corner); } .c1 { left: auto; right: 0; scale: -1 1; } .c2 { top: auto; bottom: calc(var(--bank) + 4px); scale: 1 -1; } .c3 { top: auto; left: auto; right: 0; bottom: calc(var(--bank) + 4px); scale: -1 -1; } .c2, .c3 { width: min(300px, 34vw); }
  :global([data-lite]) :is(.snow i, .smoke) { animation: none; } :global(:root[data-still]) .storm { opacity: 0.5; }
</style>
