<script lang="ts">
  // Makes what's exported small enough for Discord. In its own colour, so it's recognised before it's read.
  import Brand from './Brand.svelte'
  import { discord, settings } from './settings.svelte'
</script>

<label class={['discord', { on: settings.fitDiscord }]} title="Exports one video that’s small enough for Discord’s free upload limit.">
  <Brand of="discord" size={21} /><span><b>Fit for Discord</b><small class="num">Under {discord().mb} MB</small></span><input class="switch" type="checkbox" role="switch" bind:checked={settings.fitDiscord} />
</label>

<style>
  .discord { display: flex; align-items: center; gap: 0.65em; flex: none; padding: 0.3em 0.7em 0.3em 0.75em; border-radius: calc(var(--round) * 0.8); transition: background 0.15s, color 0.15s; }
  .discord span { display: grid; line-height: 1.2; } .discord b { font-weight: 600; } .discord small { opacity: 0.85; }
  .discord:hover { background: color-mix(in oklch, #5865f2 18%, transparent); } .discord.on { background: #4752c4; color: #fff; }
  .discord .switch:checked { background: #fff; box-shadow: none; } .discord .switch:checked::after { background: #4752c4; }
  @container page (width < 40em) { .discord span { display: none; } }
  @container page (width < 58em) { .discord small { display: none; } }
</style>
