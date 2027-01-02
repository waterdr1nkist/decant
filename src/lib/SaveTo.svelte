<script lang="ts">
  import { t } from '../lang/index.svelte'
  import { open } from '@tauri-apps/plugin-dialog'
  import { folderName } from './api'
  import { app } from './app.svelte'
  /** `beside` tools save next to the original by default; downloads go to the Downloads folder. */
  let { dir = $bindable(), beside = true, fallback = 'Downloads' }: { dir: string | null; beside?: boolean; fallback?: string } = $props()
  const shown = $derived(dir ? folderName(dir) : beside && fallback === 'Downloads' ? 'Same folder as the original' : fallback)
  async function pick() {
    const picked = await open({ directory: true, defaultPath: dir ?? app.about?.downloads ?? undefined })
    if (picked) dir = picked
  }
</script>

<div class="to">
  <span class="soft">Save to</span>
  <button class="link clip" title={dir ?? t(shown)} onclick={pick}>{t(shown)}</button>
  {#if dir}<button class="link soft reset" onclick={() => (dir = null)}>Reset</button>{/if}
</div>

<style>
  /* The folder's name gives way down to 7em. Only then does Reset go under it, rather than under the next button. */
  .to { display: flex; flex-wrap: wrap; column-gap: 0.5em; align-items: baseline; min-width: 0; flex: 1; }
  .to > .soft { flex: none; }
  .link { flex: 1 1 7em; max-width: 26em; max-width: calc-size(max-content, min(size, 26em)); font-weight: 600; }
  .reset { flex: none; font-weight: 400; }
</style>
