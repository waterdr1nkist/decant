<script lang="ts" module>
  export type Set = 'convert' | 'download' | 'compress' | 'video' | 'pdf' | 'sound' | 'photo' | 'clean' | 'rename' | 'history'
</script>

<script lang="ts">
  // The picture on an empty page: what this tool does, told with jars. `live` is while files are held over it.
  import { knock } from './feel'
  import Jar from './Jar.svelte'
  let { set, live = false }: { set: Set; live?: boolean } = $props()
  const mood = $derived(live ? 'running' : 'ready')
  let was = 0
  const stir = (e: PointerEvent) => { knock(Math.max(-9, Math.min(9, (e.clientX - was) * 0.5))); was = e.clientX }
</script>

<div class={['scene', set, { live }]} role="presentation" onpointerenter={(e) => (was = e.clientX)} onpointermove={stir}>
  {#if set === 'convert'}
    <div class="shelf"><Jar size={74} level={live ? 0.75 : 0.3} state={mood} label="HEIC" /><Jar size={104} level={live ? 0.9 : 0.62} state={mood} label="MP4" /><Jar size={82} level={live ? 0.8 : 0.45} state={mood} label="PDF" /></div>
    <svg class="plank" viewBox="0 0 260 14" width="260" height="14" aria-hidden="true"><rect width="260" height="8" rx="3" /><path d="M36 8v6M224 8v6" /></svg>
  {:else if set === 'download'}
    <svg class="tap" viewBox="0 0 90 58" width="90" height="58" aria-hidden="true">
      <path class="metal" d="M0 20h40c16 0 25 9 25 24v5H49v-4c0-6-3-9-10-9H0z" /><path class="metal" d="M25 8h14v13H25z" /><rect class="metal" x="15" y="2" width="34" height="8" rx="4" /><path class="gleam" d="M4 24h36c9 0 15 3 18 9" />
    </svg>
    <i class="fall"></i><i class="fall two"></i>
    <Jar size={100} level={live ? 0.8 : 0.42} state={mood} />
  {:else if set === 'compress'}
    <Jar size={112} level={live ? 0.4 : 0.86} state={mood} label="80 MB" />
    <svg class="funnel" viewBox="0 0 64 60" width="70" height="66" aria-hidden="true"><path class="cup" d="M4 8h56L38 34v20l-12 4V34z" /><path class="fill" d="M12.500 17h39L37 34v19l-9 3V34z" /><path class="gleam" d="M12 12l13 16" /></svg>
    <Jar size={62} level={live ? 0.95 : 0.7} state={mood} label="20" />
  {:else if set === 'video'}
    <svg class="film" viewBox="0 0 250 84" width="250" height="84" aria-hidden="true">
      <rect class="strip" y="8" width="250" height="68" rx="7" />
      {#each [0, 1, 2, 3, 4] as n}<rect class={['cell', { kept: n > 0 && n < 4 }]} x={6 + n * 48.500} y="21" width="44" height="42" rx="3" />{/each}
      {#each Array(16) as _, n}<rect class="hole" x={7 + n * 15.200} y="12" width="8" height="5" rx="1.500" /><rect class="hole" x={7 + n * 15.200} y="67" width="8" height="5" rx="1.500" />{/each}
      <g class="cut a"><rect x="49" width="6" height="84" rx="3" /></g><g class="cut b"><rect x="196" width="6" height="84" rx="3" /></g>
    </svg>
    <div class="over"><Jar size={76} level={live ? 0.85 : 0.5} state={mood} label="MP4" /></div>
  {:else if set === 'sound'}
    <svg class="wavy" viewBox="0 0 250 92" width="250" height="92" aria-hidden="true">
      {#each [18, 34, 26, 52, 70, 44, 62, 88, 74, 50, 80, 58, 36, 64, 42, 24, 38, 20] as h, n}<rect class={{ kept: n > 2 && n < 15 }} x={4 + n * 13.700} y={46 - h / 2} width="8" height={h} rx="4" style="animation-delay:{n * 14}ms" />{/each}
    </svg>
    <div class="over"><Jar size={76} level={live ? 0.85 : 0.5} state={mood} label="MP3" /></div>
  {:else if set === 'photo'}
    <svg class="snap" viewBox="0 0 150 122" width="150" height="122" aria-hidden="true">
      <rect class="paper" x="2" y="2" width="146" height="118" rx="7" /><rect class="sky" x="12" y="12" width="126" height="84" rx="3" /><circle class="sun" cx="104" cy="36" r="11" />
      <path class="hill" d="M12 96V74l30-26 26 24 18-14 52 34v4z" /><path class="corners" d="M34 40V26h16M116 26h0M34 70v14h16" />
    </svg>
    <Jar size={78} level={live ? 0.85 : 0.55} state={mood} label="JPG" />
  {:else if set === 'clean'}
    <Jar size={84} level={live ? 0.5 : 0.75} state={mood} label="GPS" />
    <svg class="sieve" viewBox="0 0 74 66" width="74" height="66" aria-hidden="true"><path class="cup" d="M5 12h52a26 26 0 0 1-52 0z" /><path class="cup" d="M57 14l14-7" />{#each [[18, 21], [28, 19], [38, 21], [23, 29], [33, 30], [43, 27]] as [x, y]}<circle cx={x} cy={y} r="1.900" />{/each}<path class="drops" d="M25 48v6M37 46v9M31 56v6" /></svg>
    <Jar size={100} level={live ? 0.9 : 0.6} state={mood} label="JPG" />
  {:else if set === 'rename'}
    {#each ['001', '002', '003'] as n, i}<Jar size={[78, 94, 78][i]} level={live ? 0.85 : [0.4, 0.55, 0.7][i]} state={mood} label={n} />{/each}
  {:else if set === 'history'}
    {#each [0.9, 0.62, 0.34, 0.12] as l}<Jar size={58} level={l} />{/each}
  {:else}
    <svg class="page" viewBox="0 0 96 122" width="96" height="122" aria-hidden="true">
      <path class="paper" d="M6 2h60l24 24v92a3 3 0 0 1-3 3H6a3 3 0 0 1-3-3V5a3 3 0 0 1 3-3z" /><path class="fold" d="M66 2v21a3 3 0 0 0 3 3h21" />
      <path class="line" d="M16 40h50M16 52h62M16 88h62M16 100h40" /><path class="mark" d="M16 70h58" />
    </svg>
    <Jar size={78} level={live ? 0.85 : 0.55} state={mood} label="INK" />
  {/if}
</div>

<style>
  /* A picture, so it's the same whichever way people read. */
  .scene { direction: ltr; position: relative; display: flex; align-items: flex-end; justify-content: center; gap: 18px; min-height: 124px; }
  .scene > :global(*) { animation: set 0.32s var(--spring) backwards; } .scene > :global(:nth-child(2)) { animation-delay: 0.04s; } .scene > :global(:nth-child(3)) { animation-delay: 0.08s; }
  @keyframes set { from { opacity: 0; translate: 0 12px; } }
  .convert { flex-direction: column; align-items: center; gap: 0; } .shelf { display: flex; align-items: flex-end; gap: 14px; }
  .plank rect { fill: color-mix(in oklch, var(--line), var(--ink) 14%); } .plank path { stroke: color-mix(in oklch, var(--line), var(--ink) 14%); stroke-width: 7; }
  .download { flex-direction: column; align-items: center; gap: 0; min-height: 176px; justify-content: flex-end; }
  .tap { margin: 0 24px 14px 0; } .metal { fill: color-mix(in oklch, var(--soft), var(--surface) 25%); }
  .gleam { fill: none; stroke: #fff; stroke-width: 2.5; stroke-linecap: round; opacity: 0.4; }
  /* Two drips as the page opens, then it's quiet until there's something to pour. */
  .fall { position: absolute; top: 54px; left: calc(50% - 4px); width: 8px; height: 11px; border-radius: 50% 50% 50% 50% / 65% 65% 35% 35%; background: var(--pour); opacity: 0; }
  .download .fall { animation: drip 0.75s 0.25s cubic-bezier(0.6, 0, 0.9, 0.6); } .download .two { animation-delay: 0.85s; }
  .live .fall { animation-iteration-count: infinite; }
  @keyframes drip { from { opacity: 1; scale: 0.3; translate: 0 -4px; } 35% { opacity: 1; scale: 1; translate: 0; } to { opacity: 1; translate: 0 52px; } }
  .funnel { margin-bottom: 38px; rotate: -8deg; } .cup { fill: var(--sunk); stroke: var(--soft); stroke-width: 1.8; stroke-linejoin: round; } .fill { fill: var(--pour); }
  .video, .sound { align-items: center; }
  .wavy rect { fill: color-mix(in oklch, var(--soft) 45%, transparent); transform-box: fill-box; transform-origin: center; animation: swell 0.36s var(--spring) backwards; } .wavy .kept { fill: color-mix(in srgb, var(--pour), var(--surface) 12%); } @keyframes swell { from { transform: scaleY(0.1); } }
  .sky { fill: color-mix(in oklch, var(--glass), var(--surface) 62%); } .hill { fill: color-mix(in oklch, var(--glass), var(--surface) 22%); } .sun { fill: var(--pour); } .corners { fill: none; stroke: var(--pour); stroke-width: 4; stroke-linecap: round; stroke-linejoin: round; }
  .sieve { margin-bottom: 26px; } .sieve circle { fill: var(--soft); } .drops { fill: none; stroke: var(--pour); stroke-width: 4; stroke-linecap: round; } .strip { fill: color-mix(in oklch, var(--ink), var(--glass) 40%); } :global([data-mode='dark']) .strip { fill: color-mix(in oklch, var(--line), var(--surface) 20%); }
  .cell { fill: color-mix(in oklch, var(--soft) 45%, transparent); } .kept { fill: color-mix(in srgb, var(--pour), var(--surface) 22%); } .hole { fill: var(--bg); opacity: 0.8; }
  .cut rect { fill: var(--pour); stroke: var(--surface); stroke-width: 2; } .cut { animation: trim 0.5s 0.15s var(--settle) backwards; } .a { --go: -47px; } .b { --go: 47px; }
  @keyframes trim { from { translate: var(--go) 0; } }
  .over { position: absolute; bottom: -6px; right: calc(50% - 168px); }
  .paper { fill: var(--surface); stroke: var(--soft); stroke-width: 1.6; } .fold { fill: var(--sunk); stroke: var(--soft); stroke-width: 1.6; stroke-linejoin: round; }
  .line { fill: none; stroke: var(--line); stroke-width: 4; stroke-linecap: round; } .mark { fill: none; stroke: var(--pour); stroke-width: 11; stroke-dasharray: 58; animation: write 0.45s 0.2s var(--settle) backwards; }
  @keyframes write { from { stroke-dashoffset: 58; } }
</style>
