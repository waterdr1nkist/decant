<script lang="ts">
  // Behind Ocean: the water itself. Sunlight and a school of fish by day, rain on the surface when it's grey, jellyfish and a whale in the deep,
  // and where no light reaches, only what shines by itself. Drawn by scripts/worlds/ocean.mjs.
  import { untrack } from 'svelte'
  import { app } from '../../lib/app.svelte'
  import { still } from '../../lib/feel'
  import { tone } from '../../lib/settings.svelte'
  import art from './ocean.json'
  import { ondone, onpage } from './moves.svelte'

  const now = $derived(tone())
  /** Bubbles: [across %, where it rests %, px, seconds, how far along it starts]. */
  const AIR = [[6, 34, 9, 19, 0.2], [13, 72, 16, 15, 0.62], [21, 18, 7, 23, 0.9], [34, 58, 11, 18, 0.4], [44, 84, 7, 24, 0.05], [52, 30, 13, 16, 0.75], [63, 66, 8, 21, 0.33], [71, 12, 10, 19, 0.55], [79, 48, 19, 13, 0.12], [87, 78, 9, 20, 0.84], [94, 26, 12, 17, 0.47]]
  /** Drops on the surface, seen from below: [across %, down %, px wide, seconds, how far along it starts]. */
  const RAIN = [[8, 3, 150, 3.6, 0.1], [22, 11, 110, 4.3, 0.55], [37, 2, 190, 3.9, 0.8], [49, 9, 120, 4.8, 0.3], [63, 4, 170, 3.5, 0.65], [76, 13, 130, 4.4, 0], [90, 5, 180, 4, 0.42]]
  /** The shoal: how far behind its leader each one swims, above or below it, and how large it is. */
  const SHOAL = Array.from({ length: 20 }, (_, i) => { const t = i / 19, side = [0, -0.72, 0.64, -0.3, 0.36, -1, 0.95][i % 7]; return [t * 300 + (i % 3) * 11, side * 62 * Math.sin(Math.PI * (0.16 + t * 0.72)), 1 - 0.42 * Math.abs(side) - (i % 4) * 0.05, t] })
  let air = $state<HTMLElement>(), dip = $state<HTMLElement>(), burst = $state<HTMLElement>(), shoal = $state<HTMLElement>()

  // ---- another page: we dip under. The surface goes up past us, air streams after it, and the bubbles that were there already hurry along for a moment.
  let calm: ReturnType<typeof setTimeout>
  function stir(rates: number[]) {
    const [rate, ...rest] = rates
    for (const a of air?.getAnimations({ subtree: true }) ?? []) a.updatePlaybackRate(rate)
    if (rest.length) calm = setTimeout(stir, 110, rest)
  }
  onpage((back) => {
    clearTimeout(calm)
    stir([7, 8, 6, 4, 2.8, 1.9, 1.3, 1])
    dip?.animate([{ transform: 'translateY(96vh) scaleY(1)', opacity: 1 }, { opacity: 0.8, offset: 0.5 }, { transform: 'translateY(-46vh) scaleY(1.2)', opacity: 0 }], { duration: 620, easing: 'cubic-bezier(0.25, 0.4, 0.35, 1)' })
    // Most of it comes up from the tool that was chosen.
    const from = document.querySelector('nav .tray .here')?.getBoundingClientRect(), at = from ? from.x + from.width / 2 : innerWidth / 2
    for (const [i, b] of [...(burst?.children ?? [])].entries()) {
      const near = i % 3 !== 2, x = near ? at + (Math.random() + Math.random() - 1) * 260 : Math.random() * innerWidth, size = near ? 0.3 + Math.random() * 0.6 : 0.4 + Math.random() * 0.8
      const far = (near ? 0.3 : 0.5) + Math.random() * 0.5, aside = (Math.random() - 0.5) * 70 + (back ? 26 : -26)
      b.animate([{ transform: `translate(${x}px, 0) scale(${size * 0.4})`, opacity: 0 }, { opacity: 1, offset: 0.14 }, { opacity: 0.9, offset: 0.7 }, { transform: `translate(${x + aside}px, ${-far * innerHeight}px) scale(${size})`, opacity: 0 }],
        { duration: 560 + far * 420, delay: Math.random() * 130, easing: 'cubic-bezier(0.15, 0.55, 0.45, 1)' })
    }
  })

  // ---- a file is ready: a shoal comes in, turns as one, flashes silver, and is gone.
  ondone(() => {
    const wide = innerWidth * 0.62 + 200, high = innerHeight
    for (const [i, f] of [...(shoal?.children ?? [])].entries()) {
      const [behind, y, k, t] = SHOAL[i], place = (x: number, up: number, turn: number, tilt: number) => `translate(${x}px, ${y + up}px) rotate(${tilt}deg) scale(${k * turn}, ${k})`
      f.animate([
        { transform: place(wide + behind, high * 0.1, 1, 9), opacity: 0.55, easing: 'cubic-bezier(0.15, 0.55, 0.5, 1)' },
        { transform: place(behind * 0.62, 4, 1, 3), opacity: 0.6, offset: 0.43, easing: 'ease-in' },
        { transform: place(behind * 0.6 - 16, -4, 0.14, 0), opacity: 1, offset: 0.5, easing: 'ease-out' },
        { transform: place(behind * 0.6 - 4, -12, -1, -5), opacity: 1, offset: 0.57, easing: 'cubic-bezier(0.45, 0, 0.75, 0.55)' },
        { transform: place(wide + behind * 0.5, -high * 0.2, -1, -15), opacity: 0.5 },
      ], { duration: 1260, delay: t * 170, fill: 'backwards' })
    }
  })

  // ---- files held over an empty page: the bubble leans towards them. ocean.css does the rest.
  $effect(() => {
    if (!app.dragging) return
    const { x, y } = app.pointer
    untrack(() => {
      if (still()) return
      const drop = [...document.querySelectorAll<HTMLElement>('main .drop')].find((d) => d.offsetParent), r = drop?.getBoundingClientRect()
      if (!drop || !r) return
      // Longer towards the files and narrower across. Said as a matrix, it can't spin round when they pass through the middle.
      const dx = x - r.x - r.width / 2, dy = y - r.y - r.height / 2, far = Math.hypot(dx, dy) || 1, reach = Math.min(1, far / 420), ux = dx / far, uy = dy / far, along = 1.04 + reach * 0.09, across = 1.04 - reach * 0.07
      const put = { '--sa': across + (along - across) * ux * ux, '--sb': (along - across) * ux * uy, '--sd': across + (along - across) * uy * uy }, move = { '--to-x': ux * reach * 30, '--to-y': uy * reach * 30 }
      for (const [k, v] of Object.entries(put)) drop.style.setProperty(k, v.toFixed(4))
      for (const [k, v] of Object.entries(move)) drop.style.setProperty(k, `${v.toFixed(1)}px`)
    })
  })
  $effect(() => () => clearTimeout(calm))
</script>

{#if now === 'light' || now === 'dark'}
  <div class="sun">{#each [0, 1, 2, 3, 4] as i}<i style="--i:{i}"></i>{/each}</div>
  <div class="floor"><i></i><i></i></div>
{:else if now === 'slate'}<div class="rain">{#each RAIN as [x, y, s, t, at]}<i style="left:{x}%;top:{y}%;--s:{s}px;--t:{t}s;--at:{-at * t}s"></i>{/each}</div>
{:else}<div class="glow"><i></i><i></i></div>{/if}
{#if now === 'dark'}<svg class="whale" viewBox="0 0 406 165"><path class="far" d={art.whale.fin} /><path d={art.whale.body} /><path class="throat" d={art.whale.lines} /></svg>{/if}
{#if now === 'oled'}
  <div class="angler"><svg viewBox="-34 -56 200 142"><path class="body" d={art.angler.body} /><path class="lit" d={art.angler.fin + art.angler.rod} /><path class="tooth" d={art.angler.teeth} /><circle class="tooth" cx={art.angler.eye[0]} cy={art.angler.eye[1]} r="3.2" /><circle class="lamp" cx={art.angler.lamp[0]} cy={art.angler.lamp[1]} r="3.6" /></svg></div>
{/if}
{#if now === 'dark' || now === 'oled'}
  <svg class="deep one" viewBox="-60 -50 120 190">{@render jelly(art.jelly[0])}</svg>
  <svg class="deep two" viewBox="-60 -50 120 190">{@render jelly(art.jelly[1])}</svg>
{:else}
  <svg class="school" viewBox="-10 -70 320 140">{#each art.school as [x, y, k]}<g transform="translate({x} {y}) scale({k})"><path class="fish" d={art.fish} /><path class="fin" d={art.fins} /><path class="gill" d={art.gill} /><circle class="eye" cx="8.500" cy="-2.200" r="1.700" /></g>{/each}</svg>
{/if}
<svg class="weed left" viewBox="0 -350 200 350">{#each art.left as d, i}<path class="k{i}" {d} />{/each}</svg>
<svg class="weed right" viewBox="0 -290 160 290">{#each art.right as d, i}<path class="k{i}" {d} />{/each}</svg>
<svg class="reef" viewBox="0 -210 290 210">{#each art.coral as d, i}<path class="c{i}" {d} />{/each}</svg>
<div class="air" bind:this={air}>{#each AIR as [x, y, s, t, at]}<i style="left:{x}%;--y:{y};--s:{s}px;--t:{t}s;--at:{-at * t}s"><b></b></i>{/each}</div>
<div class="dip" bind:this={dip}></div>
<div class="burst" bind:this={burst}>{#each { length: 16 }}<b></b>{/each}</div>
<div class="shoal" bind:this={shoal}>{#each SHOAL as _}<i></i>{/each}</div>

{#snippet jelly(j: { bell: string; arms: string; ribs: string })}<path class="arms" d={j.arms} /><path class="bell" d={j.bell} /><path class="ribs" d={j.ribs} />{/snippet}

<style>
  .sun, .floor, .rain, .glow, .air { position: absolute; inset: 0; }
  .sun i { position: absolute; top: -12%; left: calc(4% + var(--i) * 19%); width: calc(9% + var(--i) * 1.5%); height: 96%; transform-origin: 50% 0; background: linear-gradient(var(--s-ray), #0000 88%); transform: skewX(-20deg); opacity: 0.75; animation: shaft calc(9s + var(--i) * 2.3s) calc(var(--i) * -4s) ease-in-out infinite alternate; }
  @keyframes shaft { from { transform: translateX(-3vw) skewX(-24deg); opacity: 0.35; } to { transform: translateX(3vw) skewX(-16deg); opacity: 0.9; } }
  .floor { mask: linear-gradient(#000, #0005 42%, #0000 78%); } .floor i { position: absolute; inset: -310px -430px; background: var(--s-light); mask: var(--light) 0 0 / 420px 300px; opacity: 0.55; animation: drift 34s linear infinite; }
  .floor i + i { mask-size: 630px 450px; inset: -460px -640px; opacity: 0.4; animation: drift-2 47s linear infinite; }
  @keyframes drift { to { transform: translate(420px, 300px); } } @keyframes drift-2 { to { transform: translate(-630px, 450px); } }

  /* Rings on the underside of the surface, where each drop has landed. */
  .rain i { position: absolute; width: var(--s); height: calc(var(--s) * 0.24); margin-left: calc(var(--s) / -2); border: 1.5px solid var(--s-gleam); border-radius: 50%; box-shadow: inset 0 0 0 5px color-mix(in oklch, var(--s-gleam) 16%, transparent); opacity: 0; animation: ring var(--t) var(--at) cubic-bezier(0.15, 0.6, 0.4, 1) infinite; }
  @keyframes ring { from { transform: scale(0.06); opacity: 0.6; } 78%, to { transform: none; opacity: 0; } }
  /* Specks of light that come and go. The two layers never brighten together. */
  .glow { mask: linear-gradient(#0000 6%, #000 34%); } .glow i { position: absolute; inset: -310px -430px; background: var(--s-gleam); mask: var(--plankton) 0 0 / 420px 300px; animation: sink 70s linear infinite, twinkle 7s ease-in-out infinite alternate; }
  .glow i + i { mask-size: 630px 450px; inset: -460px -640px; animation: sink-2 96s linear infinite, twinkle 7s -7s ease-in-out infinite alternate; }
  @keyframes sink { to { transform: translate(-420px, 300px); } } @keyframes sink-2 { to { transform: translate(630px, 450px); } } @keyframes twinkle { from { opacity: 0.16; } to { opacity: 0.6; } }

  /* Whatever swims keeps to the sides, so that the middle of a page stays calm. The school comes in from the right, and is lost from sight in the distance. */
  .school { position: absolute; top: 24%; left: 58%; width: clamp(150px, 18vw, 320px); transform: translateX(19vw); animation: pass 58s -22s linear infinite; }
  @keyframes pass { from { transform: translateX(44vw); opacity: 1; } 72% { opacity: 1; } to { transform: translate(14vw, -5vh) scale(0.6); opacity: 0; } }
  .fish { fill: var(--s-fish); } .fin { fill: var(--s-fish-2); } .gill { fill: none; stroke: var(--s-fish-2); stroke-width: 1.3; } .eye { fill: var(--s-eye); }
  /* Far off, above everything on the page, and hardly darker than the water. It takes its time to go by, and then it's minutes before it's back. */
  .whale { position: absolute; top: 1.5%; left: 0; width: clamp(140px, 15vw, 300px); fill: var(--s-whale); opacity: 0.75; filter: blur(1.5px); transform: translateX(34vw); animation: cross 260s linear infinite; } .whale .far { fill: var(--s-whale-2); } .throat { fill: none; stroke: var(--s-whale-2); stroke-width: 1.6; }
  @keyframes cross { from, 12% { transform: translateX(104vw) rotate(1.5deg); } 50%, to { transform: translate(-24vw, 2vh) rotate(-2deg); } }
  .angler { position: absolute; top: 56%; left: 0; width: clamp(120px, 12vw, 200px); background: radial-gradient(circle closest-side at 17% 24.6%, color-mix(in oklch, var(--s-gleam) 48%, transparent), color-mix(in oklch, var(--s-gleam) 14%, transparent) 46%, transparent); transform: translateX(79vw); animation: lurk 74s -24s ease-in-out infinite; } .angler svg { display: block; animation: nod 5s ease-in-out infinite alternate; transform-origin: 70% 60%; }
  @keyframes lurk { from { transform: translateX(103vw); opacity: 1; } 34%, 62% { transform: translate(79vw, -2vh); opacity: 1; } 88%, to { transform: translate(77vw, 4vh) scale(0.72); opacity: 0; } } @keyframes nod { from { transform: rotate(-2.5deg) translateY(4px); } to { transform: rotate(2deg) translateY(-4px); } }
  .angler .body { fill: #020a0e; stroke: var(--s-rim); stroke-width: 1; } .lit { fill: var(--s-rim); } .tooth { fill: var(--s-eye); } .lamp { fill: #dcfbff; }

  .deep { position: absolute; width: clamp(110px, 13vw, 210px); overflow: visible; background: radial-gradient(ellipse 50% 26% at 50% 26%, var(--s-halo), #0000); } .one { right: 11%; top: 17%; animation: rise 15s ease-in-out infinite alternate; } .two { left: 11%; top: 44%; width: clamp(70px, 8vw, 130px); animation: rise 19s -8s ease-in-out infinite alternate-reverse; }
  @keyframes rise { from { transform: translate(-12px, 34px) rotate(-5deg); } to { transform: translate(18px, -38px) rotate(6deg); } }
  .bell { fill: var(--s-jelly); stroke: var(--s-jelly-2); stroke-width: 1.4; transform-origin: 0 0; animation: pulse 3.8s ease-in-out infinite; } @keyframes pulse { 50% { transform: scale(0.93, 1.06); } } .arms { fill: var(--s-jelly-2); opacity: 0.55; } .ribs { fill: none; stroke: var(--s-jelly-2); stroke-width: 1.2; }

  .weed, .reef { position: absolute; bottom: 74px; overflow: visible; } .left { left: -14px; height: min(46vh, 430px); } .right { right: 128px; height: min(34vh, 320px); scale: -1 1; } .reef { right: -34px; height: min(25vh, 240px); }
  .weed path { fill: var(--s-weed); transform-box: fill-box; transform-origin: 50% 100%; animation: give 8s ease-in-out infinite alternate; } .weed .k1 { fill: var(--s-weed-2); animation-duration: 6.6s; animation-delay: -3s; } .weed .k2 { fill: var(--s-weed-3); animation-duration: 5.4s; animation-delay: -1.5s; }
  @keyframes give { from { transform: skewX(-3.5deg) rotate(-1deg); } to { transform: skewX(4.5deg) rotate(1.2deg); } }
  .c0 { fill: var(--s-coral); } .c1 { fill: var(--s-coral-2); }

  /* Each goes up at its own pace, and is gone before it gets to the page's name. */
  .air i, .air b { display: block; width: var(--s); height: var(--s); } .air i { position: absolute; top: 0; transform: translateY(calc(var(--y) * 1vh)); animation: up var(--t) var(--at) linear infinite; }
  @keyframes up { from { transform: translateY(102vh); } 93% { opacity: 1; } to { transform: translateY(64px); opacity: 0; } }
  .air b, .burst b { border-radius: 50%; background: radial-gradient(circle at 32% 28%, var(--s-gleam) 0 9%, #0000 24%), radial-gradient(circle, #0000 58%, var(--s-rim) 92%); box-shadow: inset 0 0 0 1px var(--s-rim); } .burst b { background: var(--gleam) 0 0 / 100% 100%, radial-gradient(circle, #0000 48%, var(--s-rim) 84%); box-shadow: inset 0 0 0 1.5px var(--s-rim); }
  .air b { animation: wobble calc(var(--t) * 0.15) ease-in-out infinite alternate; }
  @keyframes wobble { from { transform: translateX(-7px) scale(1, 0.94); } to { transform: translateX(7px) scale(0.95, 1); } }

  /* ---- what only shows while something happens */
  .dip { position: absolute; inset: 0 0 auto; height: 52vh; opacity: 0; background: linear-gradient(var(--s-dip), #0000); mask: var(--swell) 0 0 / 330px 24px repeat-x, linear-gradient(#000, #000) 0 23px / 100% 100% no-repeat; }
  .burst b { position: absolute; left: -15px; bottom: 84px; width: 30px; height: 30px; opacity: 0; }
  .shoal { position: absolute; left: 50%; top: 62%; } .shoal i { position: absolute; width: 54px; height: 19px; margin: -9px 0 0 -27px; opacity: 0; background: var(--s-silver); mask: var(--minnow) 0 0 / 100% 100%; }
  :global([data-lite]) :is(.sun i, .floor i, .glow i, .school, .whale, .angler, .angler svg, .deep, .bell, .weed path, .air i, .air b) { animation: none; } :global(:is([data-lite], [data-still])) .rain i:nth-child(odd) { transform: scale(0.7); opacity: 0.25; animation: none; }
</style>
