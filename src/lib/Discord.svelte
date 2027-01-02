<script lang="ts">
  // Makes what's exported small enough for Discord. In its own colour, so it's recognised before it's read.
  // Switched on, it's squeezed to fit: liquid in that colour pours across from the switch, and the mark jumps as it gets there. Then it's calm again.
  import { onDestroy } from 'svelte'
  import Brand from './Brand.svelte'
  import { discord, settings } from './settings.svelte'
  let go = $state(false)
  let end: ReturnType<typeof setTimeout>
  function turned(e: Event & { currentTarget: HTMLInputElement }) {
    clearTimeout(end)
    go = e.currentTarget.checked
    if (go) end = setTimeout(() => (go = false), 800)
  }
  onDestroy(() => clearTimeout(end))
  /** Where each drop flies to from the mark, and how large it is. */
  const DROPS = [[-17, -17, 5], [1, -24, 4], [18, -18, 6], [25, 1, 4], [16, 18, 5], [-3, 24, 4], [-20, 13, 6]]
</script>

<label class={['discord', { on: settings.fitDiscord, go }]} title="Exports one video that’s small enough for Discord’s free upload limit.">
  <i class="flood" aria-hidden="true"><svg viewBox="0 0 120 40" preserveAspectRatio="none"><path d="M15 0C3 6 25 13 13 20S3 33 15 40H120V0z" /></svg><svg viewBox="0 0 120 40" preserveAspectRatio="none"><path d="M12 0c12 7-10 13 1 20s11 13-1 20h108V0z" /></svg></i>
  <i class="logo"><Brand of="discord" size={21} />{#each DROPS as [x, y, r]}<i class="drop" style="--x:{x}px;--y:{y}px;--r:{r}px"></i>{/each}</i>
  <span><b>Fit for Discord</b><small class="num">Under {discord().mb} MB</small></span><input class="switch" type="checkbox" role="switch" bind:checked={settings.fitDiscord} onchange={turned} />
</label>

<style>
  /* Its mark, its edge and its switch are in Discord's colour. The rest is the page's own, so Export stays the one button that stands out. */
  .discord { --blurple: #4752c4; position: relative; display: flex; align-items: center; gap: 0.65em; flex: none; padding-block: 0.3em; padding-inline: 0.75em 0.7em; border: 1px solid color-mix(in oklch, var(--blurple) 45%, transparent); border-radius: calc(var(--round) * 0.8); transition: background 0.15s, border-color 0.15s; }
  :global([data-mode='dark']) .discord { --blurple: #98a1ff; }
  .logo { position: relative; display: grid; color: var(--blurple); } .discord span { position: relative; display: grid; line-height: 1.2; } .discord b { font-weight: 600; } .discord small { --own: var(--soft); color: var(--own); }
  .discord:hover { background: color-mix(in oklch, var(--blurple) 9%, transparent); } .discord.on { border-color: var(--blurple); background: color-mix(in oklch, var(--blurple) 13%, transparent); }
  .discord .switch:checked { background: #5865f2; box-shadow: none; } .discord .switch:checked::after { background: #fff; }
  .discord:active { scale: 0.975; transition: scale 0.05s; }

  /* Out of sight unless it's moving, so nothing is left over when nothing may move. */
  .flood { position: absolute; inset: -1px; overflow: clip; border-radius: inherit; opacity: 0; scale: var(--way, 1) 1; pointer-events: none; }
  .flood svg { position: absolute; inset: 0; width: 122%; height: 100%; fill: #5865f2; } .flood svg:first-child { fill: #98a1ff; }
  .drop { position: absolute; inset: 0; margin: auto; width: var(--r); height: var(--r); border-radius: 50%; background: #a9b0ff; opacity: 0; pointer-events: none; }
  :global([data-look='pixel']) :is(.drop, .flood) { border-radius: 0; }

  .go { animation: squeeze 0.56s ease-out; }
  .go .flood { animation: settle 0.72s linear; } .go .flood svg { animation: pour 0.36s cubic-bezier(0.3, 0.1, 0.25, 1) 0.05s both; } .go .flood svg:first-child { animation-delay: 0s; }
  .go .logo > :global(svg) { animation: jump 0.52s ease-out 0.17s backwards, white 0.72s linear; } .go b, .go small { animation: white 0.72s linear; }
  .go .drop { animation: fly 0.44s cubic-bezier(0.15, 0.7, 0.3, 1) 0.27s backwards; }
  :global([data-look='pixel']) .go .flood svg { animation-timing-function: steps(7, end); }
  :global([data-lite]) .go .drop { animation: none; }
  /* In from the sides first, as if it had to fit through something, then a little too far back. */
  @keyframes squeeze { 24% { scale: 0.93 1.05; } 52% { scale: 1.028 0.975; } 74% { scale: 0.994 1.006; } }
  @keyframes pour { from { translate: 84% 0; } to { translate: -18% 0; } }
  @keyframes settle { 0%, 56% { opacity: 1; } }
  /* Dark words only turn white once the liquid is behind them, and back again as it goes. */
  @keyframes white { 15%, 82% { color: var(--own, inherit); } 24%, 68% { color: #fff; } }
  @keyframes jump { 26% { scale: 0.72; rotate: 9deg; } 56% { scale: 1.34; rotate: -13deg; } 78% { scale: 0.95; rotate: 4deg; } }
  @keyframes fly { from { translate: 0 0; opacity: 0; scale: 0.5; } 4% { opacity: 1; } 55% { opacity: 1; scale: 1; } to { translate: var(--x) var(--y); opacity: 0; scale: 0.25; } }

  @container page (width < 40em) { .discord span { display: none; } }
  @container page (width < 58em) { .discord small { display: none; } }
</style>
