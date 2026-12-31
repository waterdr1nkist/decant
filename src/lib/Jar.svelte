<script lang="ts">
  // A file as a small glass jar. The liquid level is the job's real progress.
  let { label = '', level = 0, state = 'ready', size = 46 }: { label?: string; level?: number; state?: string; size?: number } = $props()
  const uid = $props.id()
  const GLASS = 'M13 3h14a2 2 0 0 1 2 2v3.5c0 1-.6 1.6-1.2 2.2C30 13 34 15 34 21v20a5 5 0 0 1-5 5H11a5 5 0 0 1-5-5V21c0-6 4-8 6.2-10.3C11.6 10.100 11 9.500 11 8.500V5a2 2 0 0 1 2-2z'
</script>

<svg class="jar {state}" width={(size * 40) / 48} height={size} viewBox="0 0 40 48" aria-hidden="true">
  <clipPath id="{uid}c"><path d={GLASS} /></clipPath>
  <path class="glass" d={GLASS} />
  <g clip-path="url(#{uid}c)">
    <g class="liquid" style="transform: translateY({47 - level * 36}px)">
      <path class="wave" d="M-40 2q5-3 10 0t10 0 10 0 10 0 10 0 10 0 10 0 10 0 10 0 10 0v60H-40z" />
    </g>
  </g>
  <path class="edge" d={GLASS} />
  {#if label}<text x="20" y="34" text-anchor="middle" style="font-size:{label.length > 4 ? 6.5 : label.length > 3 ? 8 : 9.5}px">{label.toUpperCase()}</text>{/if}
</svg>

<style>
  .jar { flex: none; display: block; overflow: visible; }
  .glass { fill: var(--sunk); }
  .edge { fill: none; stroke: var(--soft); stroke-width: 1.5; opacity: 0.65; }
  .wave { fill: var(--pour); }
  .liquid { transition: transform 0.5s var(--ease); }
  .running .wave { animation: slosh 1.8s linear infinite; }
  .running .edge { opacity: 1; }
  .failed .edge { stroke: var(--bad); opacity: 1; }
  text { font-family: var(--display); font-weight: 700; fill: var(--ink); letter-spacing: 0; paint-order: stroke; }
  .done text, .running text { fill: var(--ink); stroke: color-mix(in oklch, var(--surface) 75%, transparent); stroke-width: 2.5px; stroke-linejoin: round; }
  .done text { fill: var(--on-pour); stroke: none; }
  @keyframes slosh { to { translate: 20px 0; } }
</style>
