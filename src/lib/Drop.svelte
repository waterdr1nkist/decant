<script lang="ts">
  import { t } from '../lang/index.svelte'
  import { open } from '@tauri-apps/plugin-dialog'
  import type { Snippet } from 'svelte'
  import { app } from './app.svelte'
  import Scene, { type Set } from './Scene.svelte'
  let { set, title, hint, button = 'Choose files', extensions, multiple = true, children }:
    { set: Set; title: string; hint: string; button?: string; extensions: string[]; multiple?: boolean; children?: Snippet } = $props()

  export async function browse() {
    const picked = await open({ multiple, filters: [{ name: t('Supported files'), extensions }] })
    if (picked) app.incoming = [picked].flat()
  }
</script>

<div class={['drop', { over: app.dragging }]}>
  <Scene {set} live={app.dragging} />
  <h2>{title}</h2>
  <p class="soft">{hint}</p>
  <div class="go"><button class="btn pour big" onclick={browse}>{t(button)}</button>{@render children?.()}</div>
</div>

<style>
  .drop {
    flex: 1; min-height: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center;
    border: 1.5px dashed color-mix(in oklch, var(--line), var(--soft) 35%); border-radius: calc(var(--round) * 1.6); padding: 2em;
    transition: background 0.2s, border-color 0.2s;
  }
  .over { background: color-mix(in oklch, var(--pour) 12%, transparent); border-color: var(--pour); border-style: solid; }
  .go { display: flex; flex-wrap: wrap; justify-content: center; gap: 0.7em; }
  h2 { font-size: 1.7em; margin-top: 0.8em; }
  p { max-width: 44ch; margin: 0.5em 0 1.5em; text-wrap: balance; }
</style>
