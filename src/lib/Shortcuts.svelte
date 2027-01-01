<script lang="ts">
  // What the "?" beside Settings opens: the shortcuts of the tool that's open, then the ones that work in all of them.
  import { t } from '../lang/index.svelte'
  import { app } from './app.svelte'
  import Caps from './Caps.svelte'
  import { go } from './seek.svelte'
  import { settings } from './settings.svelte'
  import { ANYWHERE, BY_TOOL } from './shortcuts'
  let { id }: { id: string } = $props()
  let box = $state<HTMLElement>()
  let open = $state(false)
  const groups = $derived([
    ...BY_TOOL.filter((g) => g.tools.some((x) => x === app.view)),
    { name: 'In any tool', keys: ANYWHERE },
    { name: 'In any app', keys: [[settings.keys.record, 'Start or stop recording'], [settings.keys.save, 'Save clip']] },
  ])
</script>

<div {id} class="sheet lg-thick" popover role="dialog" aria-label="Keyboard shortcuts" bind:this={box} ontoggle={(e) => (open = e.newState === 'open')}>
  {#if open}
    {#each groups as g (g.name)}
      <h2>{t(g.name)}</h2>
      <dl>{#each g.keys as [keys, what]}<div><dt>{t(what)}</dt><dd><Caps {keys} /></dd></div>{/each}</dl>
    {/each}
    <button class="link" onclick={() => { box!.hidePopover(); go('Keyboard shortcuts') }}>Change shortcuts</button>
  {/if}
</div>

<style>
  .sheet { margin-block: 0; margin-inline: 14px 0; inset: auto; position-area: inline-end span-block-start; position-try-fallbacks: flip-block; width: 25em; max-width: calc(100vw - 7em); max-height: calc(100vh - 24px); overflow: auto; padding: 1.1em 1.3em 1.2em; border-radius: calc(var(--round) * 0.8 + 0.7em); }
  .sheet:popover-open { animation: in 0.15s var(--settle); } @keyframes in { from { opacity: 0; translate: calc(var(--way) * -8px) 0; } }
  h2 { font-size: 1.08em; margin: 1.1em 0 0.35em; } h2:first-child { margin-top: 0; }
  dl, dd { margin: 0; } dl div { display: flex; align-items: center; justify-content: space-between; gap: 1em; min-height: 1.95em; }
  .link { margin-top: 1em; }
</style>
