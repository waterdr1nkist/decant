<script lang="ts">
  // The shortcuts people reach for, always in sight. The first two work in any app, and can be clicked too. The rest belong to the tool that's open.
  import { t } from '../lang/index.svelte'
  import { Circle, Save, Square } from '../look/icons'
  import { api } from './api'
  import { app, show } from './app.svelte'
  import { sign } from './keynames'
  import { rec, start, stop } from './recorder.svelte'
  import { settings } from './settings.svelte'
  import { clipsTab } from './recorder.svelte'
  let { slim, part }: { slim: boolean; /** The two that work in any app, or the open tool's own. */ part: 'anywhere' | 'here' } = $props()

  const EDIT = [['Space', 'Play'], ['S', 'Split'], ['C', 'Cut tool']]
  const FILES = [['Ctrl+V', 'Paste files'], ['Ctrl+O', 'Choose files'], ['Ctrl+K', 'Search']]
  const HERE: Record<string, string[][]> = { clips: [['Space', 'Play'], ['I', 'Set start'], ['O', 'Set end']], video: EDIT, sound: EDIT, download: [['Ctrl+V', 'Paste link'], ['Ctrl+K', 'Search']], pdf: [['Ctrl+S', 'Save'], ['Ctrl+F', 'Find'], ['Ctrl+Z', 'Undo']] }
  const here = $derived(HERE[app.view] ?? FILES)
  const ready = $derived(rec.clips !== null)
  function clip() { if (ready) api.record.saveClip(); else { clipsTab(); show('record') } }
  /** Only while there's something to mark a moment in. */
  const marks = $derived(!!settings.keys.mark && (ready || rec.on))
  function tape() { if (rec.on) stop(); else start() }
</script>

{#snippet caps(keys: string)}<span class="caps num">{#each keys.split('+') as k}<kbd class={{ sign: sign(k) }}>{k}</kbd>{/each}</span>{/snippet}

{#if part === 'here'}
  {#if !slim}<div class="handy own" role="group" aria-label="Keyboard shortcuts">{#each here as [keys, what] (what)}<p><span class="clip">{t(what)}</span>{@render caps(keys)}</p>{/each}</div>{/if}
{:else}
<div class={['handy', { slim }]} role="group" aria-label="Keyboard shortcuts">
  <button class={{ off: !ready }} title={ready ? `Save clip (${settings.keys.save})` : 'Turn on instant replay to save clips'} onclick={clip}>
    {#if slim}<Save size={15} />{@render caps(settings.keys.save)}{:else}<span class="clip">Save clip</span>{@render caps(settings.keys.save)}{/if}
  </button>
  <button class={{ live: rec.on }} title={rec.on ? `Stop recording (${settings.keys.record})` : `Record (${settings.keys.record})`} disabled={rec.starting || rec.stopping} onclick={tape}>
    {#if slim}{#if rec.on}<Square size={13} fill="currentColor" />{:else}<Circle size={15} />{/if}{@render caps(settings.keys.record)}{:else}<span class="clip">{rec.on ? 'Stop recording' : 'Record'}</span>{@render caps(settings.keys.record)}{/if}
  </button>
  {#if marks && !slim}<button title={`Mark moment (${settings.keys.mark})`} onclick={() => api.record.mark()}><span class="clip">Mark moment</span>{@render caps(settings.keys.mark)}</button>{/if}
</div>
{/if}

<style>
  .handy { flex: none; display: grid; padding: 0.4em 0.1em 0.4em; font-size: 0.9em; color: color-mix(in oklch, var(--on-glass-soft), var(--on-glass) 60%); } .own { margin-top: auto; padding-inline: 0.15em; }
  button, p { display: flex; align-items: center; justify-content: space-between; gap: 0.6em; min-width: 0; min-height: 1.95em; margin: 0; padding: 0 0.45em; border: 0; border-radius: calc(var(--round) * 0.7); background: none; color: inherit; text-align: start; }
  button { transition: background-color 0.14s, color 0.1s; }
  button:hover { background: oklch(0.08 0.03 var(--h) / 0.28); color: var(--on-glass); } button:active { background: oklch(0.08 0.03 var(--h) / 0.45); } button:active kbd { translate: 0 1px; box-shadow: none; }
  button:focus-visible { outline-color: var(--on-glass); }
  .live { color: var(--on-glass); }
  .caps { direction: ltr; flex: none; display: flex; gap: 3px; }
  kbd { min-width: 1.75em; padding: 0 0.42em; border-radius: calc(var(--round) * 0.4 + 1px); background: var(--cap); box-shadow: inset 0 1px 0 oklch(0.95 0.04 var(--h) / 0.2), 0 1.5px 0 oklch(0.08 0.03 var(--h) / 0.6); color: var(--on-glass); font: 500 0.88em/1.62 'Segoe UI Variable Text', 'Segoe UI', sans-serif; text-align: center; }
  .sign { font-size: 1.2em; font-weight: 800; line-height: 1.188; min-width: 1.28em; padding: 0 0.28em; }
  .off kbd { background: none; box-shadow: inset 0 0 0 1px currentColor; }
  :global([data-tone='oled']) kbd { background: #17181b; }
  .slim { justify-items: center; gap: 2px; padding-inline: 0; } .slim button { flex-direction: column; justify-content: center; gap: 3px; width: 3.4em; padding: 4px 0; } .slim .caps { flex-direction: column; gap: 2.5px; } .slim kbd { font-size: 0.8em; } .slim .sign { font-size: 1.1em; line-height: 1.178; min-width: 1.27em; }
  @media (height < 700px) { .slim .caps { gap: 1px; } .slim kbd { font-size: 0.72em; } }
  /* When it's short of height, the two that work everywhere stay. */
  @media (height < 900px) { .own { padding: 0; } p { display: none; } }
  /* In the smallest window the tools need the room more. */
  @media (height < 600px) { .slim { display: none; } }
</style>
