<script lang="ts">
  // Behind Campfire: a clearing in the forest with a fire going, right beside the signpost the tools are on. Every page looks a little further round, so the
  // forest pans as you go from one to the next, and what's near goes by faster than what's far. Drawn by scripts/worlds/campfire.mjs, in the colours of campfire.css.
  import { onMount } from 'svelte'
  import { app } from '../../lib/app.svelte'
  import { still } from '../../lib/feel'
  import { ink, type Art } from './ink'
  import { ondone } from './moves.svelte'
  import drawn from './campfire.json'
  const { W, H, woods, fire, stars } = drawn
  const NAMES = ['wood', 'wood2', 'wood3', 'grain', 'hi', 'low', 'raw', 'nail', 'shine', 'shade', 'painthi', 'paintlow', 'post', 'posthi', 'rope', 'ropelow', 'ropehi', 'face', 'faceline', 'faceside', 'facehi', 'facegrain', 'pop', 'popline', 'paper', 'paperlow', 'bark', 'barkhi', 'pale', 'palehi', 'year']
  const COLOURS: Record<string, string> = { ...Object.fromEntries(NAMES.map((n) => [n, `--${n}`])), pour: '--pour', on: '--on-pour', low: '--under', shine: '--glint' }
  /** How far each one's shade, side or chain stands out past its box. */
  const REACH: Record<string, string> = { sign: '17px 1.5px 7px', signon: '17px 1.5px 7px', plank: '3px 1.5px 8px', card: '3px 3px 7px', nailed: '3px 3px 7px', thin: '3px 3px 5.600px', pop: '3px 3px 8px', paper: '4px 3px 7px', park: '3px 15px 9px' }
  onMount(() => ink(drawn.art as Art, COLOURS, (name) => REACH[name] ?? '0px'))

  // Where you're looking, from -1 at the first tool to 1 at Settings.
  let look = $state(0)
  $effect(() => {
    void app.view
    const all = [...document.querySelectorAll('nav button[data-tool], nav .last button:first-child')], n = all.findIndex((b) => b.classList.contains('here'))
    if (n >= 0 && all.length > 1) look = +((n / (all.length - 1)) * 2 - 1).toFixed(3)
  })

  /** Where fireflies live, as parts of the page, and how each one goes about: how far, how fast, and when it lights up. */
  const FLIES = [[0.16, 0.66, 46, 19, 0], [0.3, 0.8, -60, 23, 2.1], [0.55, 0.72, 52, 27, 4.4], [0.72, 0.84, -44, 21, 1.2], [0.86, 0.6, -38, 25, 3.3], [0.94, 0.78, 34, 18, 5.6]]
  const SPARKS = [[38, 5.2, 0], [-22, 6.4, 1.7], [56, 7.1, 3.1], [14, 5.8, 4.3], [-46, 6.9, 5.2]]
  let pit: HTMLElement, flies: HTMLElement

  // A job is ready: a handful of sparks goes round and round up into the dark, and the fireflies come to see.
  ondone(() => {
    const box = pit.getBoundingClientRect(), way = document.documentElement.matches(':dir(rtl)') ? -1 : 1
    for (let i = 0; i < 16; i++) {
      const s = pit.appendChild(document.createElement('i')), turn = (i / 16) * 6.3, high = 150 + (i % 5) * 38, size = 3 + (i % 3)
      s.className = 'campfire-whirl'; s.style.cssText = `width:${size}px;height:${size}px`
      const at = Array.from({ length: 13 }, (_, k) => { const t = k / 12, r = (10 + 30 * Math.sin(Math.min(1, t * 1.25) * Math.PI * 0.8)) * (0.8 + (i % 4) * 0.14), a = turn + t * 8.5; return { transform: `translate(${(way * (Math.cos(a) * r + t * 26)).toFixed(1)}px, ${(-t * high + Math.sin(a) * r * 0.3).toFixed(1)}px) scale(${(1 - t * 0.55).toFixed(2)})`, opacity: t < 0.06 ? 0 : t > 0.72 ? (1 - t) / 0.28 : 1 } })
      s.animate(at, { duration: 980 + (i % 6) * 80, delay: i * 16, easing: 'cubic-bezier(0.25, 0.5, 0.4, 1)', fill: 'both' }).finished.then(() => s.remove(), () => s.remove())
    }
    for (const [i, f] of [...flies.children].entries()) {
      const b = f.getBoundingClientRect(), a = i * 1.05, x = box.left + box.width / 2 + Math.cos(a) * 74 - b.left, y = box.top - 24 + Math.sin(a) * 44 - b.top
      const near = Math.min(1, 340 / (Math.hypot(x, y) || 1))
      f.animate([{ transform: 'none' }, { transform: `translate(${x * near}px, ${y * near}px)`, offset: 0.42, easing: 'ease-in-out' }, { transform: `translate(${x * near * 0.94}px, ${y * near - 10}px)`, offset: 0.6, easing: 'ease-in-out' }, { transform: 'none' }], { duration: 1480, delay: i * 22, easing: 'cubic-bezier(0.3, 0.6, 0.3, 1)' })
    }
  })
  const calm = still
</script>

<div class="sky"></div>
<svg class="stars" viewBox="0 0 1600 420" preserveAspectRatio="xMidYMin slice">{#each stars as d, i}<path class="s{i}" {d} />{/each}</svg>
<i class="orb"></i>
<div class="rays"></div>

<div class={['woods', { calm: calm() }]} style:--look={look}>
  <div class="land hills"><svg viewBox="0 0 {W} {H}"><path class="h1" d={woods.hills[0]} /><path class="h2" d={woods.hills[1]} /></svg></div>
  <div class="land far"><svg viewBox="0 0 {W} {H}"><linearGradient id="campfire-far" x1="0" x2="0" y1="270" y2="410" gradientUnits="userSpaceOnUse"><stop class="a" /><stop class="b" offset="1" /></linearGradient><path fill="url(#campfire-far)" d={woods.far} /></svg></div>
  <i class="mist"></i>
  <div class="land mid"><svg viewBox="0 0 {W} {H}"><linearGradient id="campfire-mid" x1="0" x2="0" y1="270" y2="470" gradientUnits="userSpaceOnUse"><stop class="a" /><stop class="b" offset="1" /></linearGradient><path fill="url(#campfire-mid)" d={woods.mid.d} /><path class="lit" d={woods.mid.lights} /></svg></div>
  <i class="mist low"></i>
  <div class="land near"><svg viewBox="0 0 {W} {H}"><linearGradient id="campfire-near" x1="0" x2="0" y1="140" y2="520" gradientUnits="userSpaceOnUse"><stop class="a" /><stop class="b" offset="1" /></linearGradient><path fill="url(#campfire-near)" d={woods.near.d} /><path class="lit" d={woods.near.lights} /></svg></div>
  <div class="veil"></div>
  <div class="land lawn">
    <svg viewBox="0 0 {W} {H}">
      <linearGradient id="campfire-lawn" x1="0" x2="0" y1="450" y2="560" gradientUnits="userSpaceOnUse"><stop class="a" /><stop class="b" offset="1" /></linearGradient>
      <!-- A tent, pitched where the clearing ends. Somebody left a light on in it. -->
      <g class="tent" transform="translate(1262 384)">
        <path class="halo" d="M-26 100C-10 30 50-16 96 4c60 26 84 62 92 98z" />
        <path class="ropes" d="M62 10L-22 97M62 10L16 99M143 27l44 69" /><path class="back" d="M62 10l81 17 22 66-52 7z" /><path class="front" d="M62 10L12 97l101 3z" />
        <path class="in" d="M62 22L42 98.500l42 1.200z" /><path class="flap" d="M62 18L36 98.300l9 .3L62 40zM62 18l27 82-8-.3L62 40z" /><path class="pole" d="M62 6v34" /><path class="seam" d="M88 15.500l29 84M116 21.500l24 74" />
      </g>
      <path fill="url(#campfire-lawn)" d={woods.grass} />
    </svg>
  </div>
</div>

<i class="glow"></i>
<div class="camp" bind:this={pit}>
  <i class="pool"></i>
  <svg viewBox="0 0 160 176">
    {#each fire.back as s}<path class="stone" d={s.d} /><path class="top" d={s.top} />{/each}
    <ellipse class="ash" cx="80" cy="149" rx="42" ry="11" />
    <g class="logs"><path d="M29 143l6 11 78-19-5-11z" /><path class="up" d="M29 143l3 5 78-19-2-5z" /><path d="M132 142l-5 11-79-19 5-11z" /><path class="up" d="M132 142l-2 5-79-19 2-5z" /><ellipse cx="32" cy="148.500" rx="4.300" ry="6" transform="rotate(-16 32 148.500)" /><ellipse cx="129.500" cy="147.500" rx="4.300" ry="6" transform="rotate(16 129.500 147.500)" /></g>
  </svg>
  <div class="flames">
    <svg class="f1" viewBox="0 0 160 176"><path class="c1" d="M42 148C31 131 40 112 51 98c5-7 6-15 3-25 13 8 19 23 17 38-2 15-4 27 2 37z" /></svg>
    <svg class="f2" viewBox="0 0 160 176"><path class="c1" d="M91 148c5-15 1-27 7-41 4-10 14-15 16-27 11 14 14 32 9 47-4 12-9 18-15 21z" /></svg>
    <svg class="f3" viewBox="0 0 160 176"><path class="c1" d="M52 149C44 122 61 105 69 85c6-16 5-34-2-51 21 13 34 37 34 59 0 20 9 34 0 56z" /></svg>
    <svg class="f4" viewBox="0 0 160 176"><path class="c2" d="M55 149c-7-20 8-34 14-48 5-12 6-24 3-36 16 12 23 28 22 43-1 15 8 26 3 41zM50 149c-6-11 0-23 7-31 3 12 6 21 8 31zM93 149c0-13 6-21 10-32 8 11 11 21 4 32z" /></svg>
    <svg class="f5" viewBox="0 0 160 176"><path class="c3" d="M63 149c-6-16 6-26 12-38 4-7 5-14 4-21 10 10 14 22 12 33-1 10 5 16 0 26z" /><path class="c4" d="M70 149c-4-10 4-16 8-26 6 8 10 18 6 26z" /></svg>
    <i class="lick"></i><i class="lick two"></i>
  </div>
  <svg viewBox="0 0 160 176"><path class="ember" d="M60 139l14 4M88 142l13-4M70 146l20-1M54 145l8 2M98 145l9 1" />{#each fire.front as s}<path class="stone" d={s.d} /><path class="top" d={s.top} />{/each}</svg>
  <svg class="smoke" viewBox="0 0 90 340"><path d="M27 340C20 290 48 250 38 200S10 130 26 80 60 30 52 0H86C92 40 62 70 58 110S76 170 66 215 36 290 33 340Z" /></svg><svg class="smoke wisp" viewBox="0 0 90 340"><path d="M27 340C20 290 48 250 38 200S10 130 26 80 60 30 52 0H86C92 40 62 70 58 110S76 170 66 215 36 290 33 340Z" /></svg>
  {#each SPARKS as [x, s, wait]}<i class="spark" style="--x:{x}px;animation-duration:{s}s;animation-delay:-{wait}s"></i>{/each}
</div>
<div class="land front" style:--look={look}><svg viewBox="0 0 {W} {H}"><path d={woods.front} /></svg></div>
<div class="flies" bind:this={flies}>{#each FLIES as [x, y, far, s, wait]}<span style="inset-inline-start:calc(var(--nav-w) + (100% - var(--nav-w)) * {x});top:{y * 100}%"><i style="--far:{far}px;animation-duration:{s}s, {3.6 + (wait % 2)}s;animation-delay:-{wait * 3}s, -{wait}s"></i></span>{/each}</div>

<style>
  .sky { position: absolute; inset: 0; background: var(--sky); }
  .stars { position: absolute; inset: 0 0 auto; width: 100%; height: 62%; opacity: var(--starry); stroke: var(--star); stroke-width: 1.5; stroke-linecap: round; } .s1 { stroke-width: 2.1; } .s2 { stroke-width: 3; }
  .orb { position: absolute; inset-inline-end: var(--orb-x); top: var(--orb-y); width: var(--orb-d); aspect-ratio: 1; border-radius: 50%; background: var(--orb); box-shadow: var(--orb-light); opacity: var(--seen, 0.2); transition: opacity 0.4s; }
  .rays { position: absolute; inset: -10% -6% 12% 20%; opacity: var(--ray); transform-origin: 84% 30%; background: linear-gradient(101deg, #0000 8%, #fff8 13% 17%, #0000 24% 31%, #fff9 36% 45%, #0000 53% 60%, #fff7 64% 67%, #0000 74%); mask: linear-gradient(20deg, #0000 4%, #000 60%); rotate: 24deg; animation: campfire-rays 15s ease-in-out infinite alternate; }

  /* One unit of the drawing. It's as large as it has to be to reach both sides with room to look round, and to keep the trees at the same height in any window. */
  .woods, .front { --u: max((100vw + 480px) / 1900, 72vh / 560); }
  .land { position: absolute; bottom: 0; left: 50%; width: calc(var(--u) * 1900); height: calc(var(--u) * 560); margin-left: calc(var(--u) * -950); translate: calc(var(--look) * var(--far) * var(--way) * -1px) 0; transition: translate 0.62s var(--pan); will-change: translate; }
  .land svg { display: block; width: 100%; height: 100%; }
  .hills { --far: 16; } .far { --far: 44; } .mid { --far: 92; } .near { --far: 168; } .lawn { --far: 196; } .front { --far: 236; }
  .h1 { fill: var(--hill-1); } .h2 { fill: var(--hill-2); }
  .far .a { stop-color: var(--far-1); } .far .b { stop-color: var(--far-2); } .mid .a { stop-color: var(--mid-1); } .mid .b { stop-color: var(--mid-2); } .near .a { stop-color: var(--near-1); } .near .b { stop-color: var(--near-2); } .lawn .a { stop-color: var(--lawn-1); } .lawn .b { stop-color: var(--lawn-2); }
  .mid .lit { fill: var(--mid-lit); opacity: 0.55; } .near .lit { fill: var(--near-lit); opacity: 0.6; } .front path { fill: var(--front); }
  .mist { position: absolute; bottom: calc(var(--u) * 92); left: -30%; width: 160%; height: calc(var(--u) * 96); opacity: var(--misty); background: radial-gradient(28% 50% at 22% 60%, var(--mist), #0000), radial-gradient(34% 42% at 55% 46%, var(--mist), #0000), radial-gradient(26% 48% at 84% 62%, var(--mist), #0000); animation: campfire-drift 46s ease-in-out infinite alternate; }
  .low { bottom: calc(var(--u) * 48); height: calc(var(--u) * 70); animation-duration: 34s; animation-direction: alternate-reverse; }
  /* While there's work on the page, the forest steps back into the mist. */
  .veil { position: absolute; inset: 0; background: var(--bg); opacity: 0; transition: opacity 0.4s; }
  .halo { fill: var(--tent-glow); } .ropes { fill: none; stroke: var(--tent-rope); stroke-width: 0.9; } .back { fill: var(--tent-2); } .front { fill: var(--tent-1); } .in { fill: var(--tent-in); } .flap { fill: var(--tent-3); } .pole, .seam { fill: none; stroke: var(--tent-rope); stroke-width: 1.6; } .seam { stroke-width: 0.8; opacity: 0.5; }

  /* ---- the fire */
  .glow { position: absolute; bottom: calc(var(--camp-y) + 50px); inset-inline-start: calc(var(--camp-x) + 80px * var(--camp)); width: 0; height: 0; }
  .glow::before { content: ''; position: absolute; left: -620px; top: -470px; width: 1240px; height: 860px; background: radial-gradient(closest-side, var(--glow-1), var(--glow-2) 32%, var(--glow-3) 62%, #0000); opacity: 0.9; transform-origin: 50% 55%; will-change: opacity; animation: campfire-flicker 5.3s linear infinite; transition: scale 0.5s var(--settle); }
  .camp { opacity: var(--burning, 1); transition: opacity 0.4s; position: absolute; bottom: var(--camp-y); inset-inline-start: var(--camp-x); width: 160px; height: 176px; transform-origin: 0 100%; scale: var(--camp); }
  .camp:dir(rtl) { transform-origin: 100% 100%; }
  .camp > svg, .flames svg { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; }
  .pool { position: absolute; left: -150px; top: 104px; width: 460px; height: 96px; background: radial-gradient(closest-side, var(--pool), #0000); animation: campfire-flicker 5.3s linear infinite; }
  .stone { fill: var(--stone); } .top { fill: var(--stone-hi); } .ash { fill: var(--ash); } .logs path { fill: var(--log); } .logs .up { fill: var(--log-hi); } .logs ellipse { fill: var(--log-end); stroke: var(--log); stroke-width: 1.3; }
  .ember { fill: none; stroke: #ff9a45; stroke-width: 2.2; stroke-linecap: round; animation: campfire-ember 4.6s ease-in-out infinite alternate; }
  .flames { position: absolute; inset: 0; transform-origin: 80px 148px; scale: var(--flame); transition: scale 0.45s var(--spring); }
  .flames svg { transform-origin: 80px 148px; will-change: transform; animation: 2.3s ease-in-out infinite; }
  .c1 { fill: #e4572a; } .c2 { fill: #fb8a2e; } .c3 { fill: #ffc64f; } .c4 { fill: #fff0b8; }
  .flames .f1 { transform-origin: 56px 148px; animation-name: campfire-sway-a; animation-duration: 2.1s; } .flames .f2 { transform-origin: 106px 148px; animation-name: campfire-sway-b; animation-duration: 2.7s; } .flames .f3 { animation-name: campfire-sway-c; animation-duration: 3.1s; } .flames .f4 { animation-name: campfire-sway-b; animation-duration: 2.300s; animation-delay: -0.9s; } .flames .f5 { animation-name: campfire-sway-a; animation-duration: 1.700s; animation-delay: -0.4s; }
  .lick { position: absolute; left: 66px; top: 62px; width: 15px; height: 26px; background: #f26a2b; clip-path: path('M7 0c5 7 8 12 7 18-1 5-4 8-8 8-4-1-6-4-6-8 1-6 7-9 7-18z'); opacity: 0; animation: campfire-lick 2.9s ease-in infinite; } .lick.two { left: 92px; top: 82px; scale: 0.75; background: #fb8a2e; animation-duration: 3.700s; animation-delay: -1.600s; }
  /* Smoke is a ribbon that leans with the air, the way a poster draws it. Only the morning has it: after dark there's a flame. */
  .smoke { display: var(--smoking, none); position: absolute; left: 50px; top: -232px; width: 90px; height: 340px; overflow: visible; fill: var(--smoke); mask: linear-gradient(#0000, #0006 45%, #000d 86%, #0000); transform-origin: 30px 340px; animation: campfire-smoke 9s ease-in-out infinite alternate; } .smoke.wisp { opacity: 0.6; scale: -0.7 0.84; animation-duration: 13s; animation-delay: -5s; }
  .spark, :global(.campfire-whirl) { position: absolute; left: 78px; top: 96px; width: 3px; height: 3px; border-radius: 1px; background: #ffc873; box-shadow: 0 0 6px 1px #ff8a3a99; } .spark { display: var(--sparking, block); opacity: 0; animation: campfire-spark 6s linear infinite; } :global(.campfire-whirl) { background: #ffd58c; top: 110px; }

  .flies span { position: absolute; } .flies i { position: absolute; width: 5px; height: 5px; margin: -2.5px; border-radius: 50%; background: var(--fly); box-shadow: 0 0 9px 3px var(--fly-light); animation: campfire-fly 20s ease-in-out infinite, campfire-wink 4s ease-in-out infinite; }

  /* Without a graphics chip, or with movement off, it's a picture: nothing goes on by itself, and nothing wide is laid over it twice. */
  :global([data-lite]) :is(.rays, .mist, .glow::before, .pool, .ember, .flames svg, .lick, .smoke, .spark, .flies i) { animation: none; will-change: auto; } :global([data-lite]) .land { transition: none; will-change: auto; }

  @keyframes campfire-rays { from { opacity: calc(var(--ray) * 0.55); } }
  @keyframes campfire-drift { from { transform: translateX(-6%); } to { transform: translateX(6%); } }
  @keyframes campfire-ember { 0% { opacity: 0.45; } 40% { opacity: 0.9; } 70% { opacity: 0.6; } 100% { opacity: 1; } }
  @keyframes campfire-sway-a { 0%, 100% { transform: scale(1, 0.96) skewX(0deg); } 18% { transform: scale(0.95, 1.07) skewX(3deg); } 37% { transform: scale(1.04, 0.9) skewX(-1.500deg); } 55% { transform: scale(0.97, 1.03) skewX(-4deg); } 76% { transform: scale(1.02, 0.94) skewX(2deg); } }
  @keyframes campfire-sway-b { 0%, 100% { transform: scale(1, 1) skewX(-1deg); } 21% { transform: scale(1.03, 0.91) skewX(2.500deg); } 44% { transform: scale(0.96, 1.08) skewX(4deg); } 63% { transform: scale(1, 0.97) skewX(-2deg); } 82% { transform: scale(0.98, 1.05) skewX(-3.500deg); } }
  @keyframes campfire-sway-c { 0%, 100% { transform: scale(1, 0.97) skewX(1deg); } 15% { transform: scale(0.97, 1.04) skewX(-2deg); } 33% { transform: scale(1.02, 0.93) skewX(-3deg); } 52% { transform: scale(0.98, 1.06) skewX(1deg); } 71% { transform: scale(1.01, 0.96) skewX(3deg); } 86% { transform: scale(0.99, 1.02) skewX(1.500deg); } }
  @keyframes campfire-lick { 0%, 22% { transform: translate(0, 14px) scale(0.5); opacity: 0; } 30% { opacity: 1; transform: translate(0, 0) scale(1); } 62% { transform: translate(5px, -34px) scale(0.62) rotate(9deg); opacity: 0.85; } 78%, 100% { transform: translate(1px, -56px) scale(0.1) rotate(-6deg); opacity: 0; } }
  @keyframes campfire-smoke { from { transform: skewX(-5deg) scaleY(0.97); } to { transform: skewX(6deg) scaleY(1.05); } }
  @keyframes campfire-spark { 0%, 4% { transform: translate(0, 20px); opacity: 0; } 9% { opacity: 1; } 26% { transform: translate(calc(var(--x) * 0.3 + 9px), -74px); } 48% { transform: translate(calc(var(--x) * 0.6 - 8px), -168px); opacity: 0.9; } 72% { transform: translate(calc(var(--x) * 0.9 + 6px), -262px) scale(0.8); opacity: 0.5; } 92%, 100% { transform: translate(var(--x), -340px) scale(0.5); opacity: 0; } }
  @keyframes campfire-fly { 0%, 100% { transform: translate(0, 0); } 16% { transform: translate(calc(var(--far) * 0.7), -26px); } 33% { transform: translate(var(--far), 8px); } 52% { transform: translate(calc(var(--far) * 0.35), 32px); } 70% { transform: translate(calc(var(--far) * -0.5), 12px); } 86% { transform: translate(calc(var(--far) * -0.3), -18px); } }
  @keyframes campfire-wink { 0%, 18%, 100% { opacity: 0.06; } 32%, 58% { opacity: 1; } 78% { opacity: 0.3; } }
</style>
