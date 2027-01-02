<script lang="ts">
  // Decant's name, or just its mark when there's no room, as the look you're in draws it. The liquid in the D rises with the work in progress.
  import { CLASSIC, wave, waveBox } from '../look/logo'
  import { LOGOS } from '../look/logos'
  import type { LookId, OwnLook } from '../look/looks'
  import { kit } from '../look/worlds/kit.svelte'
  import { isWorld } from '../look/worlds/worlds'
  import { settings } from './settings.svelte'
  let { level = 0.5, working = false, slim = false, height = '1.95em', look }: { level?: number; working?: boolean; slim?: boolean; height?: string; /** Only for previews. */ look?: LookId } = $props()
  const uid = $props.id()
  const now = $derived(look ?? settings.look)
  const art = $derived((isWorld(now) ? kit.logos[now] : LOGOS[now as OwnLook]) ?? CLASSIC)
  const w = $derived(art.box[0]), h = $derived(art.box[1]), all = $derived(slim ? art.box[0] : art.wide)
  const wb = $derived(waveBox(art))
  const layers = $derived(art.flat ? ([['near', 0.5, 0.1]] as const) : ([['far', 0.436, 0.5], ['near', 0.5, 0.1]] as const))
  const own = (svg?: string) => (svg ?? '').replaceAll('{id}', uid)
</script>

<span class={['logo', `as-${now}`, { working }]} role="img" aria-label={now === 'decord' ? 'Decord' : 'Decant'} style="--u:calc({height} / {h});--one:{wb.shift}%;width:calc({height} * {all / h});height:{height}">
  <svg viewBox="0 0 {all} {h}">
    <defs>
      <clipPath id="{uid}v" clipPathUnits="objectBoundingBox"><path transform="scale({1 / w} {1 / h})" d={art.inside} /></clipPath>
      <linearGradient id="{uid}l" x1="0" y1={h * 0.4} x2="0" y2={h * 1.05} gradientUnits="userSpaceOnUse"><stop class="pale" /><stop class="mid" offset=".42" /><stop class="deep" offset="1" /></linearGradient>
    </defs>
    {@html own(art.back)}
  </svg>
  <span class="tank" style="width:calc(var(--u) * {w});clip-path:url(#{uid}v)">
    <!-- Half full is how the mark is drawn, so that's where nothing moves. -->
    <span class="liquid" style="transform:translateY(calc(var(--u) * {(0.5 - level) * h * 0.96}))">
      {#each layers as [c, y, from]}<svg class={c} style="left:calc(var(--u) * {-wb.pad});width:calc(var(--u) * {wb.span});height:calc(var(--u) * {h * 2.2})" viewBox="{-wb.pad} 0 {wb.span} {h * 2.2}"><path d={wave(art, h * y, from)} fill={c === 'near' ? (art.flat ? 'var(--pour)' : `url(#${uid}l)`) : undefined} /></svg>{/each}
    </span>
  </span>
  <svg class="name" viewBox="0 0 {all} {h}"><g class="vessel">{@html own(art.front)}</g>{#if !slim}<g class="letters">{@html own(art.letters)}</g>{/if}</svg>
</span>

<style>
  /* E-Ink's is black on paper as an app icon. On somebody else's page it's in the page's ink. */
  :global(:root:not([data-look='eink'])) .as-eink { --eink-mark: currentColor; }
  .logo { direction: ltr; flex: none; display: block; position: relative; color: var(--on-glass); --pour-pale: color-mix(in oklch, var(--pour), white 30%); --pour-deep: oklch(from var(--pour) calc(l * 0.78) calc(c * 1.05) calc(h - 16)); }
  .logo > svg { position: absolute; inset: 0; display: block; width: 100%; height: 100%; overflow: visible; }
  .tank { position: absolute; left: 0; top: 0; height: 100%; }
  .liquid { position: absolute; inset: 0; transform-origin: 50% 60%; transition: transform 0.7s var(--settle); }
  .near, .far { position: absolute; top: 0; }
  .far path { fill: var(--pour-deep); opacity: 0.78; }
  .pale { stop-color: var(--pour-pale); } .mid { stop-color: var(--pour); } .deep { stop-color: var(--pour-deep); }
  .working .near { animation: drift 2.6s linear infinite; } .working .far { animation: drift 3.8s linear infinite reverse; }
  /* Exactly one wave, so the join never shows. */
  @keyframes drift { to { translate: var(--one) 0; } }
  :global([data-lite]) .working :is(.near, .far) { animation: none; }
  .as-pixel :global(svg) { shape-rendering: crispEdges; }
</style>
