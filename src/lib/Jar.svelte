<script lang="ts">
  import { untrack } from 'svelte'
  import { ALL, type LookId } from '../look/looks'
  import type { Pack } from '../look/pack'
  import { pack, settings } from './settings.svelte'
  // A file as a small glass jar. The liquid level is the job's real progress.
  // It's drawn in layers: glass, a far wave, the near wave with its shading, bubbles, then light on the glass.
  // When the job finishes, the last of it pours in, splashes, and a lid drops on.
  let { label = '', level = 0, state: mood = 'ready', size = 46, look, vessel: own }: { label?: string; level?: number; state?: string; size?: number; /** Only for previews. */ look?: LookId; vessel?: Pack['vessel'] } = $props()
  const uid = $props.id()
  // Only a job that finishes while you're looking gets the pour. One that was already done just has its lid on.
  let before = untrack(() => mood)
  let act = $state('')
  $effect.pre(() => {
    if (mood === before) return
    act = before === 'running' && (mood === 'done' || mood === 'failed') ? mood : ''
    before = mood
  })
  /** Where each drop of the splash is thrown, and how high. */
  const DROPS = [[-9, -11], [-4, -17], [5, -15], [10, -9]]
  const vessel = $derived(own ?? (look ? null : pack()?.vessel) ?? ALL[look ?? settings.look].vessel)
  const GLASS = $derived(vessel.d)
  const TOP = $derived({ wave: 'M-40 2q5-3 10 0t10 0 10 0 10 0 10 0 10 0 10 0 10 0 10 0 10 0 10 0', flat: 'M-40 0h120', step: 'M-40 1h5v-2h10v2h10v-2h10v2h10v-2h10v2h10v-2h10v2h10v-2h10v2h5' }[vessel.surface])
  const WAVE = $derived(`${TOP}v60H-40z`)
  /** Where each bubble rises, how big it is, and when it sets off. */
  const BUBBLES = [[13, 1.3, 0], [25, 0.9, 0.7], [19, 1.6, 1.3], [29, 1.1, 1.9]]
</script>

<!-- What moves are boxes of their own, not parts of one drawing: then the graphics card slides them along and nothing is drawn again. -->
<span class={['jar', `in-${look ?? settings.look}`, mood, level > 0 && level < 1 && 'part', act && `now-${act}`]} style="--u:{size / 48}px" aria-hidden="true">
  <svg class="art" viewBox="0 0 40 48">
    <defs>
      <clipPath id="{uid}c" clipPathUnits="objectBoundingBox"><path transform="scale(0.025 0.0208333)" d={GLASS} /></clipPath>
      <clipPath id="{uid}b"><path d={GLASS} /></clipPath>
      <linearGradient id="{uid}deep" x2="0" y1="0" y2={Math.max(13, level * 37)} gradientUnits="userSpaceOnUse"><stop class="top" /><stop class="mid" offset="0.38" /><stop class="mid" offset="0.6" /><stop class="low" offset="0.96" /></linearGradient>
      <linearGradient id="{uid}shine" x2="0" y1="13" y2="38" gradientUnits="userSpaceOnUse"><stop stop-color="#fff" stop-opacity="0.75" /><stop offset="1" stop-color="#fff" stop-opacity="0.08" /></linearGradient>
    </defs>
    <path class="glass" d={GLASS} />
  </svg>
  <span class="tank" style="clip-path:url(#{uid}c)">
    <span class="liquid" style="transform:translateY(calc(var(--u) * {47 - level * 36}))">
      <svg class="wave far" viewBox="-40 -4 120 64"><path d={WAVE} /></svg>
      <svg class="wave near" viewBox="-40 -4 120 64"><path fill="url(#{uid}deep)" d={WAVE} /><path class="skin" d={TOP} /></svg>
      <!-- This doesn't move, so the shading stays with the jar while the surface goes by. -->
      <span class="light" style="--glow-at:{level * 36 - 2}"></span>
      {#if mood === 'running'}{#each BUBBLES as [x, r, wait]}<i class="bubble" style="--x:{x};--r:{r};animation-delay:{wait}s"></i>{/each}{/if}
    </span>
  </span>
  <svg class="art" viewBox="0 0 40 48">
    {#if act === 'done'}
      <rect class="stream" x="18.4" y="-16" width="3.2" height="30" rx="1.6" />
      {#each DROPS as [x, y]}<circle class="drop" cx="20" cy="4" r="1.5" style="--x:{x}px;--y:{y}px" />{/each}
    {/if}
    <path class="bars" clip-path="url(#{uid}b)" d="M4 11.500h32M4 16h32M4 20.500h32M4 25h32M4 29.500h32M4 34h32M4 38.500h32M4 43h32" />
    <path class="edge" d={GLASS} />
    <path class="shine" d="M9.8 36V22c0-3.2 1.5-4.9 3.4-6.4" stroke="url(#{uid}shine)" />
    <path class="shine thin" d="M14.5 5.800h7" />
    {#if mood === 'done'}<g class="lid"><rect x="10.2" y="-1.6" width="19.6" height="7" rx="2" /><path d="M13 0.200h14" /></g><g class="tick"><circle cx="33" cy="8" r="6.5" /><path d="M30 8.200l2.200 2.200 4-4.500" /></g>{/if}
    {#if label}<text x="20" y="34" text-anchor="middle" style="font-size:{label.length > 4 ? 6.5 : label.length > 3 ? 8 : 9.5}px">{label.toUpperCase()}</text>{/if}
  </svg>
</span>

<style>
  .jar {
    flex: none; display: block; position: relative; width: calc(var(--u) * 40); height: calc(var(--u) * 48);
    /* The pour where it's deepest: darker, and turned a little in hue, the way real liquids are. Set here because the Settings swatches each have their own pour. */
    --deep: oklch(from var(--pour) calc(l * 0.74) calc(c * 1.05) calc(h - 20));
  }
  .art { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; }
  /* The waves are three times as wide as the jar. The outline hides the rest, but only this keeps it from making the page wider. */
  .tank { position: absolute; inset: 0; overflow: clip; }
  .liquid, .light, .wave { position: absolute; left: 0; top: 0; }
  .wave { left: calc(var(--u) * -40); top: calc(var(--u) * -4); width: calc(var(--u) * 120); height: calc(var(--u) * 64); }
  .light { left: calc(var(--u) * -14); top: 0; width: calc(var(--u) * 68); height: calc(var(--u) * 60);
    background: linear-gradient(90deg, transparent calc(var(--u) * 20), color-mix(in oklch, var(--deep) 55%, transparent) 0, oklch(1 0 0 / 0.2) calc(var(--u) * 26.700), transparent calc(var(--u) * 34.500) calc(var(--u) * 41.300), color-mix(in oklch, var(--deep) 55%, transparent) calc(var(--u) * 48)),
      radial-gradient(circle calc(var(--u) * 11) at calc(var(--u) * 39) calc(var(--u) * var(--glow-at)), color-mix(in oklch, color-mix(in oklch, var(--pour), white 45%) 38%, transparent), transparent); }
  .glass { fill: var(--sunk); }
  .edge { fill: none; stroke: var(--soft); stroke-width: 1.5; opacity: 0.65; }
  /* Light comes from the top left. The label sits over .mid, which stays close to the plain pour so the text keeps its contrast. */
  .top { stop-color: color-mix(in oklch, var(--pour), white 32%); }
  .mid { stop-color: var(--pour); }
  .low { stop-color: var(--deep); }
  .far { fill: color-mix(in oklch, var(--pour), var(--deep) 65%); transform: translate(calc(var(--u) * -7), calc(var(--u) * -1.600)); }
  .skin { fill: none; stroke: color-mix(in oklch, var(--pour), white 72%); stroke-width: 0.9; }
  .bubble { position: absolute; left: calc(var(--u) * (var(--x) - var(--r))); top: 0; width: calc(var(--u) * 2 * var(--r)); aspect-ratio: 1; border-radius: 50%; background: #fff; opacity: 0; }
  .shine { fill: none; stroke-width: 1.9; stroke-linecap: round; opacity: 0.8; } .thin { stroke: #fff; stroke-width: 1.1; opacity: 0.4; }
  .liquid { width: 100%; height: 100%; transform-origin: calc(var(--u) * 20) calc(var(--u) * 28); transition: transform 0.7s var(--settle); }
  /* A wave is 20 wide, a sixth of its box. */
  .running :is(.near, .far, .bubble) { will-change: translate; }
  .running .near { animation: slosh 1.8s linear infinite; }
  .running .far { animation: slosh-back 2.7s linear infinite; }
  .running .bubble { animation: rise 2.4s linear infinite; }
  :global([data-lite]) .running :is(.near, .far, .bubble) { animation: none; will-change: auto; }
  .running .edge { opacity: 1; }
  .failed .edge { stroke: var(--bad); opacity: 1; }
  text { font-family: var(--display); font-weight: 700; fill: var(--ink); letter-spacing: 0; paint-order: stroke; }
  .part text { fill: var(--ink); stroke: color-mix(in oklch, var(--surface) 75%, transparent); stroke-width: 2.5px; stroke-linejoin: round; }
  .done text { fill: var(--on-pour); stroke: var(--pour); stroke-width: 2px; }
  .lid { transform-origin: 20px 4px; } .lid rect { fill: oklch(0.5 calc(0.075 * var(--c)) var(--h)); stroke: oklch(0.32 calc(0.05 * var(--c)) var(--h)); stroke-width: 0.8; }
  .lid path { stroke: #fff; stroke-width: 1; stroke-linecap: round; opacity: 0.45; }
  .bars, .tick { display: none; }
  /* ---- the other looks' vessels */
  :is(.in-plain, .in-paper, .in-pixel, .in-deck) :is(.shine, .far) { display: none; }
  :is(.in-plain, .in-paper, .in-pixel, .in-clay) :is(.top, .low) { stop-color: var(--pour); } :is(.in-plain, .in-paper, .in-pixel) .light { display: none; }
  :is(.in-plain, .in-deck) .tick { display: block; } :is(.in-plain, .in-deck) .lid { display: none; }
  .tick circle { fill: var(--ink); } .tick path { fill: none; stroke: var(--surface); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .in-plain .edge { stroke-width: 1.2; }
  .in-paper .edge { stroke: var(--ink); stroke-width: 1.3; opacity: 0.85; } .in-paper .glass { fill: none; } .in-paper .skin { stroke: color-mix(in oklch, var(--ink) 70%, transparent); } .in-paper .lid rect { fill: var(--surface); stroke: var(--ink); stroke-width: 1.2; }
  .in-deck .bars { display: block; fill: none; stroke: var(--sunk); stroke-width: 1.3; } .in-deck .edge { stroke: color-mix(in oklch, var(--line), var(--ink) 35%); stroke-width: 2; opacity: 1; }
  .in-clay .edge { stroke: none; } .in-clay .glass { fill: color-mix(in oklch, var(--sunk), var(--ink) 7%); } .in-clay .skin { stroke-width: 1.8; } .in-clay .lid rect { stroke: none; rx: 3.5px; }
  .in-pixel { shape-rendering: crispEdges; } .in-pixel .edge { stroke: color-mix(in oklch, var(--ink) 80%, var(--bg)); stroke-width: 2; opacity: 1; } .in-pixel .skin { stroke-width: 2; } .in-pixel .lid rect { rx: 0; stroke: color-mix(in oklch, var(--ink) 80%, var(--bg)); stroke-width: 2; } .in-pixel text { font-weight: 400; font-size-adjust: 0.62; }
  .in-pixel .near { animation-timing-function: steps(10) !important; }
  .in-glow .glass { fill: none; } .in-glow .edge { stroke: color-mix(in oklch, var(--focus) 75%, transparent); stroke-width: 1.3; opacity: 1; } .in-glow .shine { display: none; } .in-glow.running .liquid { filter: drop-shadow(0 0 3px var(--pour)); }
  .failed .edge.edge { stroke: var(--bad); }
  /* 0 to 0.2 s it pours, then it splashes, and by 0.55 s the lid is on. */
  .stream { fill: var(--pour); transform-origin: 20px -16px; animation: pour 0.26s ease-in both; }
  .drop { fill: var(--pour); animation: fling-x 0.42s 0.14s linear both, fling-y 0.42s 0.14s both; }
  .now-done .liquid { transition: transform 0.42s 0.06s var(--spring); }
  .now-done .lid { animation: cap 0.34s 0.3s var(--spring) both; }
  .now-failed { animation: shudder 0.28s ease-out; }
  @keyframes pour { from { scale: 1 0; } 55% { scale: 1 1; translate: 0; opacity: 1; } to { scale: 0.5 1; translate: 0 22px; opacity: 0; } }
  @keyframes fling-x { to { transform: translateX(var(--x)); } }
  @keyframes fling-y { from { translate: 0 0; opacity: 0; animation-timing-function: cubic-bezier(0.2, 0.8, 0.5, 1); } 45% { translate: 0 var(--y); opacity: 1; animation-timing-function: cubic-bezier(0.5, 0, 0.9, 0.5); } to { translate: 0 5px; opacity: 0; } }
  @keyframes cap { from { translate: 0 -15px; rotate: -14deg; opacity: 0; } 30% { opacity: 1; } }
  @keyframes shudder { 20% { translate: -2.500px 0; } 45% { translate: 2px 0; } 70% { translate: -1px 0; } }
  @keyframes slosh { to { translate: 16.6667% 0; } }
  @keyframes slosh-back { to { translate: -16.6667% 0; } }
  @keyframes rise { from { translate: 0 calc(var(--u) * 34); opacity: 0; } 25% { opacity: 0.6; } 85% { opacity: 0.5; } to { translate: calc(var(--u) * 1.500) calc(var(--u) * 3); opacity: 0; } }
  /* These two are only there for the animation. Without it, they'd stay on screen. */
  :global([data-still]) :is(.stream, .drop) { display: none; }
</style>
