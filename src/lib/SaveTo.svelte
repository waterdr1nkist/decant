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
  .to { display: flex; gap: 0.5em; align-items: baseline; min-width: 0; flex: 1; }
  .to > .soft { flex: none; }
  .link { font-weight: 600; max-width: 26em; }
  .reset { font-weight: 400; }
  /* In a tiny window with large letters, Reset goes under the folder's name instead of under the next button. */
  @container page (width < 30em) { .to { flex-wrap: wrap; row-gap: 0; } }
</style>
