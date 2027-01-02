<script lang="ts">
  // Play, where it is, how loud, and full screen: on the picture itself, as in any player.
  import { Maximize, Minimize, Pause, Play, Volume2, VolumeX } from '../look/icons'
  import { clock, precise, type Marker } from '../lib/api'
  import { frame } from '../lib/frame.svelte'
  import { lens } from '../lib/glass'
  import { settings } from '../lib/settings.svelte'
  let { playing, now, long, marks, toggle, seek, full }: { playing: boolean; now: number; long: number; marks: Marker[]; toggle: () => void; seek: (to: number) => void; full: () => void } = $props()
  let before = 1
  const silent = $derived(settings.clipVolume < 0.01)
  export function mute() { if (silent) settings.clipVolume = before; else { before = settings.clipVolume; settings.clipVolume = 0 } }
  const pct = (at: number) => (long ? Math.min(100, (at / long) * 100) : 0)
</script>

<!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
<div class="controls lg" {@attach lens} onclick={(e) => e.stopPropagation()} ondblclick={(e) => e.stopPropagation()}>
  <button class="btn bare icon" aria-label={playing ? 'Pause' : 'Play'} title="{playing ? 'Pause' : 'Play'} (Space)" onclick={toggle}>{#if playing}<Pause size={19} fill="currentColor" />{:else}<Play size={19} fill="currentColor" />{/if}</button>
  <span class="num">{clock(now) || '0:00'}</span>
  <div class="track" dir="ltr">
    <input class="scrub" type="range" min="0" max={long || 1} step="any" value={now} aria-label="Position" aria-valuetext={precise(now)} style:--at="{pct(now)}%" oninput={(e) => seek(+e.currentTarget.value)} />
    {#each marks as m (m.at)}<button class={['moment', { auto: m.auto }]} style:left="calc(9px + (100% - 18px) * {pct(m.at) / 100})" title={m.auto ? `Loud moment at ${precise(m.at)}` : `Marked at ${precise(m.at)}`} aria-label={m.auto ? `Loud moment at ${precise(m.at)}` : `Marked at ${precise(m.at)}`} onclick={() => seek(m.at)}></button>{/each}
  </div>
  <span class="num">{clock(long) || '0:00'}</span>
  <span class="loud"><button class="btn bare icon" aria-label={silent ? 'Unmute' : 'Mute'} title="{silent ? 'Unmute' : 'Mute'} (M)" onclick={mute}>{#if silent}<VolumeX size={19} />{:else}<Volume2 size={19} />{/if}</button>
    <input type="range" min="0" max="1" step="0.02" aria-label="Volume" bind:value={settings.clipVolume} style:--at="{settings.clipVolume * 100}%" /></span>
  <button class="btn bare icon" aria-label={frame.film ? 'Exit full screen' : 'Full screen'} title="{frame.film ? 'Exit full screen' : 'Full screen'} (F)" onclick={full}>{#if frame.film}<Minimize size={18} />{:else}<Maximize size={18} />{/if}</button>
</div>

<style>
  .controls { position: absolute; z-index: 3; inset-inline: 0.8em; bottom: 0.8em; display: flex; align-items: center; gap: 0.55em; padding: 0.35em 0.5em; border-radius: calc(var(--round) * 0.8 + 0.35em); color: var(--ink); cursor: default; text-align: start; max-width: 62em; margin-inline: auto; }
  .num { flex: none; min-width: 2.4em; text-align: center; font-weight: 600; }
  .track { position: relative; flex: 1; min-width: 3em; display: grid; } .track input { cursor: pointer; }
  .loud { display: flex; align-items: center; } .loud input { width: 5.5em; }
  /* Flags stand on the line they belong to. */
  .moment { position: absolute; bottom: calc(50% + 3px); width: 18px; height: 16px; padding: 0; translate: -50% 0; border: 0; background: none; } .moment::before { content: ''; position: absolute; inset: 2px 5px 1px; background: var(--ink); clip-path: polygon(0 0, 100% 0, 100% 60%, 50% 100%, 0 60%); transition: translate 0.2s var(--spring); } .moment:hover::before { translate: 0 -2px; }
  .moment.auto::before { inset: 7px 6px 1px; opacity: 0.6; }
  @container film (width < 34em) { .loud input { display: none; } }
  @container film (width < 24em) { .controls { inset-inline: 0.4em; bottom: 0.4em; } .num { display: none; } }
</style>
