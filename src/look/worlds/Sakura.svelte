<script lang="ts">
  // Behind Sakura: a mountain in the mist, a branch in blossom, and petals on the wind. Drawn by scripts/worlds/sakura.mjs. The colours are in sakura.css.
  import { untrack } from 'svelte'
  import { app } from '../../lib/app.svelte'
  import { lite, still } from '../../lib/feel'
  import art from './sakura.json'

  /** Where each petal is when nothing moves, how large it is, and how it falls: [across %, down %, px, seconds, how far along it starts]. */
  const FALL = [[8, 62, 13, 21, 0.1], [17, 28, 10, 27, 0.55], [26, 81, 16, 18, 0.33], [33, 47, 9, 30, 0.8], [41, 70, 12, 23, 0.02], [49, 22, 11, 26, 0.64], [55, 88, 17, 17, 0.45], [62, 55, 10, 28, 0.21], [69, 38, 14, 20, 0.9], [76, 76, 12, 24, 0.5], [83, 60, 18, 16, 0.72], [90, 84, 11, 26, 0.28], [96, 48, 15, 19, 0.6], [72, 94, 9, 31, 0.13]]
  let wind = $state<HTMLElement>()
  // Another page is a gust of wind: everything in the air hurries along, and settles again.
  let calm: ReturnType<typeof setTimeout>
  function gust() {
    if (!wind || still() || lite()) return
    const all = wind.getAnimations({ subtree: true })
    clearTimeout(calm)
    const blow = (rates: number[]) => { const [now, ...rest] = rates; for (const a of all) a.updatePlaybackRate(now); if (rest.length) calm = setTimeout(blow, 110, rest) }
    blow([9, 11, 9, 6.5, 4.5, 3, 2, 1.4, 1])
  }
  $effect(() => { void app.view; untrack(gust); return () => clearTimeout(calm) })
</script>

<svg class="land" viewBox="0 0 1600 420" preserveAspectRatio="xMinYMax slice">
  <defs><linearGradient id="haze" x2="0" y2="1"><stop stop-color="#fff" /><stop offset=".5" stop-color="#fff" stop-opacity=".82" /><stop offset="1" stop-color="#fff" stop-opacity="0" /></linearGradient><mask id="misty"><rect x="-20" width="1640" height="420" fill="url(#haze)" /></mask></defs>
  <circle class="disc" cx="672" cy="128" r="118" />
  <g mask="url(#misty)"><path class="mountain" d={art.mountain} /><path class="snow" d={art.snow} /></g>
  <path class="far" d={art.hills[0]} /><path class="close" d={art.hills[1]} />
</svg>
<svg class="branch" viewBox="0 0 {art.box.join(' ')}">
  <defs>
    <radialGradient id="petal" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1"><stop offset=".06" class="heart" /><stop offset=".34" class="middle" /><stop offset=".85" class="tip" /></radialGradient>
    <g id="blossom">{#each [0, 72, 144, 216, 288] as a}<path transform="rotate({a})" d={art.petal} fill="url(#petal)" class="vein" />{/each}{#each [14, 54, 99, 144, 184, 229, 274, 324] as a, i}<path class="thread" transform="rotate({a})" d="M0 0V-{i % 2 ? 0.36 : 0.46}" /><circle class="pollen" transform="rotate({a})" cy={i % 2 ? -0.39 : -0.49} r=".045" />{/each}</g>
  </defs>
  <g class="wood">{#each art.wood as d}<path {d} />{/each}</g>
  <g class="leaf">{#each art.leaves as l}<path transform="translate({l.x} {l.y}) rotate({l.a}) scale({l.r})" d="M0 0C-.3-.3-.3-.75 0-1.150.3-.75.3-.3 0 0z" />{/each}</g>
  {#each art.buds as b}<g transform="translate({b.x} {b.y}) rotate({b.a}) scale({b.r})"><path class="bud" d="M0-1.700C-.8-1.200-.75-.2 0 0 .75-.2.8-1.200 0-1.700z" /><path class="leaf" d="M-.5-.3Q0 .4.5-.3L.15.5H-.15z" /></g>{/each}
  {#each art.flowers as f}<use href="#blossom" class={{ back: f.back }} transform="translate({f.x} {f.y}) rotate({f.t}) scale(1 {f.s}) rotate({f.a - f.t}) scale({f.r})" />{/each}
</svg>
<div class="wind" bind:this={wind}>{#each FALL as [x, y, s, t, at], i}<i style="left:{x}%;top:{y}%;--y:{y};--s:{s}px;--t:{t}s;--at:{-at * t}s"><b style="--turn:{i % 2 ? 1 : -1}"></b></i>{/each}</div>

<style>
  .land { position: absolute; inset: auto 0 0; width: 100%; height: max(54%, 300px); }
  .disc { fill: var(--s-disc); stroke: var(--s-halo); stroke-width: 1.5; } .mountain { fill: var(--s-mountain); } .snow { fill: var(--s-snow); } .far { fill: var(--s-far); opacity: 0.8; } .close { fill: var(--s-close); opacity: 0.9; }
  .branch { position: absolute; top: 4.2em; right: 0; width: clamp(360px, 56vw, 900px); overflow: visible; transform-origin: 100% 12%; animation: breathe 11s ease-in-out infinite alternate; }
  @keyframes breathe { from { transform: rotate(-0.45deg); } to { transform: rotate(0.55deg); } }
  .wood { fill: var(--s-bark); } .leaf { fill: var(--s-leaf); } .bud { fill: var(--s-petal-2); } .back { opacity: 0.7; }
  .tip { stop-color: var(--s-petal); } .middle { stop-color: var(--s-petal-2); } .heart { stop-color: var(--s-petal-3); }
  .vein { stroke: var(--s-petal-2); stroke-width: 0.045; } .thread { stroke: var(--s-petal-3); stroke-width: 0.035; } .pollen { fill: var(--s-petal-3); }
  .wind { position: absolute; inset: 0; }
  i, b { display: block; width: var(--s); height: var(--s); } i { position: absolute; }
  /* From above the window to below it, and always some way to the left. Halfway, it's where it would rest. */
  i { animation: fall var(--t) var(--at) linear infinite; } @keyframes fall { from { transform: translate(19vw, calc(-1vh * var(--y) - 40px)); } to { transform: translate(-21vw, calc(104vh - 1vh * var(--y))); } }
  b { background: linear-gradient(var(--s-petal), var(--s-petal-2)); mask: var(--petal) center / contain no-repeat; transform: rotate(calc(var(--turn) * 40deg)); animation: flutter calc(var(--t) * 0.27) ease-in-out infinite alternate; }
  @keyframes flutter { from { transform: translateX(-16px) rotate3d(0.5, 1, 0.3, 0deg) rotate(calc(var(--turn) * 20deg)); } to { transform: translateX(16px) rotate3d(0.5, 1, 0.3, 200deg) rotate(calc(var(--turn) * 130deg)); } }
  :global([data-lite]) :is(.branch, i, b) { animation: none; }
</style>
