<script lang="ts">
  // Decant's name, or just its mark when there's no room. The liquid in the D rises with the work in progress.
  import { LETTERS, RIM, INSIDE, FILLED, NEAR, FAR, WIDE } from '../look/logo'
  let { level = 0.5, working = false, slim = false, height = '1.95em' }: { level?: number; working?: boolean; slim?: boolean; height?: string } = $props()
  const uid = $props.id()
</script>

<span class={['logo', { working }]} role="img" aria-label="Decant" style="--u:calc({height} / 344);width:calc({height} * {(slim ? 308 : WIDE) / 344});height:{height}">
  <svg class="name" viewBox="0 0 {slim ? 308 : WIDE} 344">
    <defs>
      <clipPath id="{uid}v" clipPathUnits="objectBoundingBox"><path transform="scale({1 / 308} {1 / 344})" d={FILLED} /></clipPath>
      <linearGradient id="{uid}l" x1="0" y1="140" x2="0" y2="360" gradientUnits="userSpaceOnUse"><stop class="pale" /><stop class="mid" offset=".42" /><stop class="deep" offset="1" /></linearGradient>
    </defs>
    <path class="hollow" d={INSIDE} />
    <path class="rim" fill-rule="evenodd" d={RIM} />
    {#if !slim}<g class="letters">{#each LETTERS as l}<path stroke-width={l.w} d={l.d} />{/each}</g>{/if}
  </svg>
  <span class="tank" style="clip-path:url(#{uid}v)">
    <!-- Half full is how the mark is drawn, so that's where nothing moves. -->
    <span class="liquid" style="transform:translateY(calc(var(--u) * {(0.5 - level) * 330}))">
      <svg class="far" viewBox="-430 0 1200 760"><path d={FAR} /></svg>
      <svg class="near" viewBox="-430 0 1200 760"><path d={NEAR} fill="url(#{uid}l)" /></svg>
    </span>
  </span>
</span>

<style>
  .logo { flex: none; display: block; position: relative; --low: oklch(from var(--pour) calc(l * 0.78) calc(c * 1.05) calc(h - 16)); }
  .name { display: block; width: 100%; height: 100%; overflow: visible; }
  .rim, .hollow { fill: var(--on-glass); transition: fill 0.3s; } .hollow { opacity: 0.16; }
  .letters { fill: none; stroke: var(--on-glass); stroke-linejoin: round; transition: stroke 0.3s; }
  .tank { position: absolute; left: 0; top: 0; width: calc(var(--u) * 308); height: calc(var(--u) * 344); }
  .liquid { position: absolute; inset: 0; transform-origin: 50% 60%; transition: transform 0.7s var(--settle); }
  .near, .far { position: absolute; left: calc(var(--u) * -430); top: 0; width: calc(var(--u) * 1200); height: calc(var(--u) * 760); }
  .far path { fill: var(--low); opacity: 0.78; }
  .pale { stop-color: color-mix(in oklch, var(--pour), white 30%); } .mid { stop-color: var(--pour); } .deep { stop-color: var(--low); }
  .working .near { animation: drift 2.6s linear infinite; } .working .far { animation: drift 3.8s linear infinite reverse; }
  /* One wave is 400 of the 1200. */
  @keyframes drift { to { translate: 33.3333% 0; } }
  :global([data-lite]) .working :is(.near, .far) { animation: none; }
  :global([data-look='pixel']) .logo svg { shape-rendering: crispEdges; }
</style>
