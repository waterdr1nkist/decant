<script lang="ts">
  // Makes what's exported small enough for Discord. In its own colour, so it's recognised before it's read.
  import Brand from './Brand.svelte'
  import { discord, settings } from './settings.svelte'
</script>

<label class={['discord', { on: settings.fitDiscord }]} title="Exports one video that’s small enough for Discord’s free upload limit.">
  <Brand of="discord" size={21} /><span><b>Fit for Discord</b><small class="num">Under {discord().mb} MB</small></span><input class="switch" type="checkbox" role="switch" bind:checked={settings.fitDiscord} />
</label>

<style>
  /* Its mark, its edge and its switch are in Discord's colour. The rest is the page's own, so Export stays the one button that stands out. */
  .discord { --blurple: #4752c4; display: flex; align-items: center; gap: 0.65em; flex: none; padding-block: 0.3em; padding-inline: 0.75em 0.7em; border: 1px solid color-mix(in oklch, var(--blurple) 45%, transparent); border-radius: calc(var(--round) * 0.8); transition: background 0.15s, border-color 0.15s; }
  :global([data-mode='dark']) .discord { --blurple: #98a1ff; }
  .discord > :global(svg) { color: var(--blurple); } .discord span { display: grid; line-height: 1.2; } .discord b { font-weight: 600; } .discord small { color: var(--soft); }
  .discord:hover { background: color-mix(in oklch, var(--blurple) 9%, transparent); } .discord.on { border-color: var(--blurple); background: color-mix(in oklch, var(--blurple) 13%, transparent); }
  .discord .switch:checked { background: #5865f2; box-shadow: none; } .discord .switch:checked::after { background: #fff; }
  @container page (width < 40em) { .discord span { display: none; } }
  @container page (width < 58em) { .discord small { display: none; } }
</style>
