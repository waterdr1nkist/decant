<script lang="ts">
  // Behind Sakura: a mountain with mist round its feet, a shore with pines, a branch in blossom, and petals on the wind. The rest depends on the time of day:
  // the sun behind the mountain, geese going home, lanterns on the branch, or the moon. Drawn by scripts/worlds/sakura.mjs. The colours are in sakura.css.
  import { onMount } from 'svelte'
  import { ink, type Art } from './ink'
  import { ondone, onpage } from './moves.svelte'
  import art from './sakura.json'

  /** Where each petal is when nothing moves, how large it is, and how it falls: [across %, down %, px, seconds, how far along it starts]. */
  const FALL = [[8, 62, 13, 21, 0.1], [17, 28, 10, 27, 0.55], [26, 81, 16, 18, 0.33], [33, 47, 9, 30, 0.8], [41, 70, 12, 23, 0.02], [49, 22, 11, 26, 0.64], [55, 88, 17, 17, 0.45], [62, 55, 10, 28, 0.21], [69, 38, 14, 20, 0.9], [76, 76, 12, 24, 0.5], [83, 60, 18, 16, 0.72], [90, 84, 11, 26, 0.28], [96, 48, 15, 19, 0.6], [72, 94, 9, 31, 0.13]]
  /** Where each lantern hangs on the branch and how wide it is, in hundredths of it, and how many seconds it takes to swing. */
  const LAMPS = [[17.500, 49, 7.600, 5.200], [51, 27.500, 9, 6.400], [78.500, 16.500, 6.800, 4.600]]
  let wind = $state<HTMLElement>()
  /** How many of the buds have opened. Every job that's done opens a few more. */
  let open = $state(0)
  let calm: ReturnType<typeof setTimeout>
  // Another page is a gust of wind: everything in the air hurries along, and settles again.
  onpage(() => {
    if (!wind || document.documentElement.hasAttribute('data-idle')) return
    const all = wind.getAnimations({ subtree: true })
    clearTimeout(calm)
    const blow = (rates: number[]) => { const [now, ...rest] = rates; for (const a of all) a.updatePlaybackRate(now); if (rest.length) calm = setTimeout(blow, 110, rest) }
    blow([9, 11, 9, 6.5, 4.5, 3, 2, 1.4, 1])
  })
  ondone(() => (open = Math.min(art.buds.length, open + 3)))
  onMount(() => {
    const off = ink(art.frames as Art, { edge: '--edge', ink: '--ink', line: '--line', frame: '--w-frame', fibre: '--w-fibre', grain: '--w-grain' }, () => '4px')
    /** Ink soaks into a button from where it's pressed. */
    const wet = (e: PointerEvent) => {
      const b = (e.target as Element | null)?.closest?.<HTMLElement>('.btn'), r = b?.getBoundingClientRect()
      if (b && r) { b.style.setProperty('--wet-x', `${Math.round(e.clientX - r.x)}px`); b.style.setProperty('--wet-y', `${Math.round(e.clientY - r.y)}px`) }
    }
    addEventListener('pointerdown', wet, true)
    return () => { off(); removeEventListener('pointerdown', wet, true); clearTimeout(calm) }
  })
</script>

<svg class="stars" viewBox="0 0 1000 600" preserveAspectRatio="xMidYMin slice">{#each art.stars as [x, y, r]}<circle cx={x} cy={y} {r} />{/each}</svg>
<svg class="land" viewBox="0 0 1600 420" preserveAspectRatio="xMinYMax slice">
  <defs>
    <linearGradient id="sakura-haze" x2="0" y2="1"><stop stop-color="#fff" /><stop offset=".5" stop-color="#fff" stop-opacity=".82" /><stop offset="1" stop-color="#fff" stop-opacity="0" /></linearGradient>
    <mask id="sakura-misty"><rect x="-20" width="1640" height="420" fill="url(#sakura-haze)" /></mask>
    <mask id="sakura-beyond" maskUnits="userSpaceOnUse" x="-100" y="-100" width="700" height="600"><rect x="-100" y="-100" width="700" height="600" fill="#fff" /><path d={art.mountain} /></mask>
  </defs>
  <g mask="url(#sakura-beyond)"><circle class="halo" cx="112" cy="142" r="78" /><circle class="disc" cx="112" cy="142" r="62" /></g>
  <g mask="url(#sakura-misty)"><path class="mountain" d={art.mountain} /><path class="ridge faint" d={art.sides} /><path class="snow" d={art.snow} /><path class="ridge" d={art.ridge} /></g>
  <path class="far" d={art.hills[0]} /><path class="close" d={art.hills[1]} />
</svg>
<svg class="mist" viewBox="0 0 1600 420" preserveAspectRatio="xMinYMax slice">{#each [...art.mist.low, ...art.mist.foot, ...art.mist.high] as [x, y, w, h]}<rect {x} {y} width={w} height={h} rx={h / 2} />{/each}</svg>
<svg class="shore" viewBox="0 0 900 300" preserveAspectRatio="xMaxYMax meet">
  <path class="pine" d={art.pagoda.d} />{#each art.pagoda.lit as [x, y, w, h]}<rect class="lit" {x} {y} width={w} height={h} />{/each}
  {#each art.pines as d}<path class="pine" {d} />{/each}<path class="bank" d={art.shore} />
  {#each art.lights as [x, y, r]}<circle class="lit" cx={x} cy={y} {r} />{/each}
</svg>
<svg class="geese" viewBox="-12 -32 120 84"><path d={art.geese} /></svg>
<div class="bough">
  <svg class="branch" viewBox="0 0 {art.box.join(' ')}">
    <defs>
      <radialGradient id="sakura-petal" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1"><stop offset=".06" class="heart" /><stop offset=".34" class="middle" /><stop offset=".85" class="tip" /></radialGradient>
      <radialGradient id="sakura-moon"><stop offset=".45" class="shone" /><stop offset="1" class="shone" stop-opacity="0" /></radialGradient>
      <g id="sakura-blossom">{#each [0, 72, 144, 216, 288] as a}<path transform="rotate({a})" d={art.petal} fill="url(#sakura-petal)" class="vein" />{/each}{#each [14, 54, 99, 144, 184, 229, 274, 324] as a, i}<path class="thread" transform="rotate({a})" d="M0 0V-{i % 2 ? 0.36 : 0.46}" /><circle class="pollen" transform="rotate({a})" cy={i % 2 ? -0.39 : -0.49} r=".045" />{/each}</g>
    </defs>
    <circle class="moon glow" cx="398" cy="206" r="170" /><circle class="moon" cx="398" cy="206" r="90" />
    <g class="wood">{#each art.wood as d}<path {d} />{/each}</g>
    <g class="leaf">{#each art.leaves as l}<path transform="translate({l.x} {l.y}) rotate({l.a}) scale({l.r})" d="M0 0C-.3-.3-.3-.75 0-1.150.3-.75.3-.3 0 0z" />{/each}</g>
    {#each art.buds as b, i}{#if i < open}<g transform="translate({b.x} {b.y}) rotate({b.a}) scale({b.r * 2.6})"><use class="opened" href="#sakura-blossom" /></g>
      {:else}<g transform="translate({b.x} {b.y}) rotate({b.a}) scale({b.r})"><path class="bud" d="M0-1.700C-.8-1.200-.75-.2 0 0 .75-.2.8-1.200 0-1.700z" /><path class="leaf" d="M-.5-.3Q0 .4.5-.3L.15.5H-.15z" /></g>{/if}{/each}
    {#each art.flowers as f}<use href="#sakura-blossom" class={{ back: f.back }} transform="translate({f.x} {f.y}) rotate({f.t}) scale(1 {f.s}) rotate({f.a - f.t}) scale({f.r})" />{/each}
  </svg>
  {#each LAMPS as [x, y, w, t], i}
    <svg class="lantern" viewBox="0 0 60 100" style="left:{x}%;top:{y}%;width:{w}%;--t:{t}s;--first:{i % 2 ? 1 : -1}">
      {#if !i}<defs><radialGradient id="sakura-glow"><stop stop-color="#ffab5c" stop-opacity=".2" /><stop offset="1" stop-color="#ffab5c" stop-opacity="0" /></radialGradient><radialGradient id="sakura-lamp"><stop offset=".25" class="flame" /><stop offset="1" class="skin" /></radialGradient></defs>{/if}
      <circle cx="30" cy="48" r="72" fill="url(#sakura-glow)" /><path class="cord" d="M30 0V16M30 81v10" /><path d="M17 20C3 30 3 66 17 76H43C57 66 57 30 43 20z" fill="url(#sakura-lamp)" />
      <path class="rib" d="M11 27q19 3 38 0M7.500 35q22.500 4 45 0M6 43q24 4.500 48 0M6 51q24 4.500 48 0M7.500 59q22.500 4 45 0M11 67q19 3 38 0" /><path class="cap" d="M19 15h22v6H19zM19 75h22v6H19z" />
    </svg>
  {/each}
</div>
<div class="wind" bind:this={wind}>{#each FALL as [x, y, s, t, at], i}<i style="left:{x}%;top:{y}%;--y:{y};--s:{s}px;--t:{t}s;--at:{-at * t}s"><b style="--turn:{i % 2 ? 1 : -1}"></b></i>{/each}</div>

<style>
  svg, .bough, .wind { position: absolute; }
  .stars, .wind { inset: 0; width: 100%; height: 100%; } .stars { fill: var(--s-star, #0000); }
  .land, .mist { inset: auto 0 0; width: 100%; height: max(54%, 300px); }
  .disc { fill: var(--s-disc, #0000); } .halo { fill: var(--s-halo, #0000); opacity: 0.5; } .mountain { fill: var(--s-mountain); } .snow { fill: var(--s-snow); } .ridge { fill: var(--s-ridge); } .faint { opacity: 0.45; } .far { fill: var(--s-far); opacity: 0.8; } .close { fill: var(--s-close); opacity: 0.9; }
  .mist { fill: var(--s-mist); opacity: 0.72; animation: drift 46s ease-in-out infinite alternate; } @keyframes drift { from { transform: translateX(-22px); } to { transform: translateX(26px); } }
  .shore { right: 0; bottom: 0; width: clamp(420px, 60vw, 1180px); aspect-ratio: 3; } .bank, .pine { fill: var(--s-pine); } .lit { fill: var(--s-lamp, #0000); }
  .geese { display: none; left: 27%; top: 19%; width: 96px; fill: var(--s-goose, #0000); } :global([data-tone='slate']) .geese { display: block; animation: home 84s -26s linear infinite; } @keyframes home { from { transform: translate(40vw, 9vh); } to { transform: translate(-55vw, -7vh); } }
  .bough { top: 4.2em; right: 0; width: clamp(360px, 56vw, 900px); aspect-ratio: 680 / 400; transform-origin: 100% 12%; animation: breathe 11s ease-in-out infinite alternate; } .branch { inset: 0; width: 100%; height: 100%; overflow: visible; }
  @keyframes breathe { from { transform: rotate(-0.45deg); } to { transform: rotate(0.55deg); } }
  .wood { fill: var(--s-bark); } .leaf { fill: var(--s-leaf); } .bud { fill: var(--s-petal-2); } .back { opacity: 0.7; }
  .tip { stop-color: var(--s-petal); } .middle { stop-color: var(--s-petal-2); } .heart { stop-color: var(--s-petal-3); }
  .vein { stroke: var(--s-petal-2); stroke-width: 0.045; } .thread { stroke: var(--s-petal-3); stroke-width: 0.035; } .pollen { fill: var(--s-petal-3); }
  .opened { animation: unfold 0.7s var(--spring) backwards; } @keyframes unfold { from { transform: scale(0.2) rotate(-90deg); } }
  .moon { fill: var(--s-moon, #0000); } .moon.glow { fill: url(#sakura-moon); opacity: 0.5; display: none; } .shone { stop-color: var(--s-halo, #0000); } :global(:is([data-tone='dark'], [data-tone='oled'])) :is(.disc, .halo) { display: none; } :global([data-tone='oled']) .moon.glow { display: block; }
  .lantern { display: none; translate: -50% 0; overflow: visible; transform-origin: 50% 0; animation: swing var(--t) ease-in-out infinite alternate; } :global([data-tone='dark']) .lantern { display: block; } @keyframes swing { from { transform: rotate(calc(var(--first) * -2.2deg)); } to { transform: rotate(calc(var(--first) * 2.4deg)); } }
  .flame { stop-color: var(--s-lamp, #0000); } .skin { stop-color: var(--s-lamp-2, #0000); } .rib { fill: none; stroke: var(--s-lamp-2, #0000); stroke-width: 1.1; opacity: 0.8; } .cap { fill: var(--pole-2); } .cord { stroke: var(--s-bark); stroke-width: 1.4; }
  i, b { display: block; width: var(--s); height: var(--s); } i { position: absolute; }
  /* From above the window to below it, and always some way to the left. Halfway, it's where it would rest. */
  i { animation: fall var(--t) var(--at) linear infinite; } @keyframes fall { from { transform: translate(19vw, calc(-1vh * var(--y) - 40px)); } to { transform: translate(-21vw, calc(104vh - 1vh * var(--y))); } }
  b { background: linear-gradient(var(--s-petal), var(--s-petal-2)); mask: var(--petal) center / contain no-repeat; transform: rotate(calc(var(--turn) * 40deg)); animation: flutter calc(var(--t) * 0.27) ease-in-out infinite alternate; }
  @keyframes flutter { from { transform: translateX(-16px) rotate3d(0.5, 1, 0.3, 0deg) rotate(calc(var(--turn) * 20deg)); } to { transform: translateX(16px) rotate3d(0.5, 1, 0.3, 200deg) rotate(calc(var(--turn) * 130deg)); } }
  :global([data-lite]) :is(.mist, .geese, .bough, .lantern, i, b) { animation: none; }
</style>
