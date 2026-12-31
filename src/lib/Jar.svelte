<script lang="ts">
  // A file as a small glass jar. The liquid level is the job's real progress.
  // It's drawn in layers: glass, a far wave, the near wave with its shading, bubbles, then light on the glass.
  let { label = '', level = 0, state = 'ready', size = 46 }: { label?: string; level?: number; state?: string; size?: number } = $props()
  const uid = $props.id()
  const GLASS = 'M13 3h14a2 2 0 0 1 2 2v3.5c0 1-.6 1.6-1.2 2.2C30 13 34 15 34 21v20a5 5 0 0 1-5 5H11a5 5 0 0 1-5-5V21c0-6 4-8 6.2-10.3C11.6 10.100 11 9.500 11 8.500V5a2 2 0 0 1 2-2z'
  const TOP = 'M-40 2q5-3 10 0t10 0 10 0 10 0 10 0 10 0 10 0 10 0 10 0 10 0'
  const WAVE = `${TOP}v60H-40z`
  /** Where each bubble rises, how big it is, and when it sets off. */
  const BUBBLES = [[13, 1.3, 0], [25, 0.9, 0.7], [19, 1.6, 1.3], [29, 1.1, 1.9]]
</script>

<svg class="jar {state}" width={(size * 40) / 48} height={size} viewBox="0 0 40 48" aria-hidden="true">
  <defs>
    <clipPath id="{uid}c"><path d={GLASS} /></clipPath><clipPath id="{uid}w"><path d={WAVE} /></clipPath>
    <linearGradient id="{uid}deep" x2="0" y1="0" y2={Math.max(13, level * 37)} gradientUnits="userSpaceOnUse"><stop class="top" /><stop class="mid" offset="0.38" /><stop class="mid" offset="0.6" /><stop class="low" offset="0.96" /></linearGradient>
    <linearGradient id="{uid}round" x1="6" x2="34" gradientUnits="userSpaceOnUse"><stop class="dim" /><stop class="lit" offset="0.24" /><stop class="none" offset="0.52" /><stop class="none" offset="0.76" /><stop class="dim" offset="1" /></linearGradient>
    <radialGradient id="{uid}glow" cx="25" cy={level * 36 - 2} r="11" gradientUnits="userSpaceOnUse"><stop class="glow" /><stop class="none" offset="1" /></radialGradient>
    <linearGradient id="{uid}shine" x2="0" y1="13" y2="38" gradientUnits="userSpaceOnUse"><stop stop-color="#fff" stop-opacity="0.75" /><stop offset="1" stop-color="#fff" stop-opacity="0.08" /></linearGradient>
  </defs>
  <path class="glass" d={GLASS} />
  <g clip-path="url(#{uid}c)">
    <g class="liquid" style="transform: translateY({47 - level * 36}px)">
      <path class="far" d={WAVE} />
      <!-- The wave cuts out what's inside it. .still moves the other way, so the shading stays with the jar while the surface moves. -->
      <g class="near">
        <g clip-path="url(#{uid}w)"><g class="still" stroke="none">{#each ['deep', 'round', 'glow'] as light}<rect y="-4" width="40" height="64" fill="url(#{uid}{light})" />{/each}</g></g>
        <path class="skin" d={TOP} />
      </g>
      {#if state === 'running'}{#each BUBBLES as [x, r, wait]}<circle class="bubble" cx={x} cy="0" {r} style="animation-delay:{wait}s" />{/each}{/if}
    </g>
  </g>
  <path class="edge" d={GLASS} />
  <path class="shine" d="M9.8 36V22c0-3.2 1.5-4.9 3.4-6.4" stroke="url(#{uid}shine)" />
  <path class="shine thin" d="M14.5 5.800h7" />
  {#if label}<text x="20" y="34" text-anchor="middle" style="font-size:{label.length > 4 ? 6.5 : label.length > 3 ? 8 : 9.5}px">{label.toUpperCase()}</text>{/if}
</svg>

<style>
  .jar {
    flex: none; display: block; overflow: visible;
    /* The pour where it's deepest: darker, and turned a little in hue, the way real liquids are. Set here because the Settings swatches each have their own pour. */
    --deep: oklch(from var(--pour) calc(l * 0.74) calc(c * 1.05) calc(h - 20));
  }
  .glass { fill: var(--sunk); }
  .edge { fill: none; stroke: var(--soft); stroke-width: 1.5; opacity: 0.65; }
  /* Light comes from the top left. The label sits over .mid, which stays close to the plain pour so the text keeps its contrast. */
  .top { stop-color: color-mix(in oklch, var(--pour), white 32%); }
  .mid { stop-color: var(--pour); }
  .low { stop-color: var(--deep); }
  .dim { stop-color: var(--deep); stop-opacity: 0.55; }
  .lit { stop-color: #fff; stop-opacity: 0.2; }
  .none { stop-color: #fff; stop-opacity: 0; }
  .glow { stop-color: color-mix(in oklch, var(--pour), white 45%); stop-opacity: 0.38; }
  .far { fill: color-mix(in oklch, var(--pour), var(--deep) 65%); transform: translate(-7px, -1.600px); }
  .skin { fill: none; stroke: color-mix(in oklch, var(--pour), white 72%); stroke-width: 0.9; }
  .bubble { fill: #fff; opacity: 0; }
  .shine { fill: none; stroke-width: 1.9; stroke-linecap: round; opacity: 0.8; } .thin { stroke: #fff; stroke-width: 1.1; opacity: 0.4; }
  .liquid { transition: transform 0.7s var(--settle); }
  .running .near { animation: slosh 1.8s linear infinite; }
  .running .still { animation: slosh-back 1.8s linear infinite; }
  .running .far { animation: slosh-back 2.7s linear infinite; }
  .running .bubble { animation: rise 2.4s ease-in infinite; }
  .running .edge { opacity: 1; }
  .failed .edge { stroke: var(--bad); opacity: 1; }
  text { font-family: var(--display); font-weight: 700; fill: var(--ink); letter-spacing: 0; paint-order: stroke; }
  .done text, .running text { fill: var(--ink); stroke: color-mix(in oklch, var(--surface) 75%, transparent); stroke-width: 2.5px; stroke-linejoin: round; }
  .done text { fill: var(--on-pour); stroke: var(--pour); stroke-width: 2px; }
  @keyframes slosh { to { translate: 20px 0; } }
  @keyframes slosh-back { to { translate: -20px 0; } }
  @keyframes rise { from { translate: 0 34px; opacity: 0; } 25% { opacity: 0.6; } 85% { opacity: 0.5; } to { translate: 1.500px 3px; opacity: 0; } }
</style>
