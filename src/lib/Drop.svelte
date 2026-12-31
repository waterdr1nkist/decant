<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog'
  import { app } from './app.svelte'
  import Jar from './Jar.svelte'
  let { title, hint, button = 'Choose files', extensions, multiple = true }:
    { title: string; hint: string; button?: string; extensions: string[]; multiple?: boolean } = $props()

  export async function browse() {
    const picked = await open({ multiple, filters: [{ name: 'Supported files', extensions }] })
    if (picked) app.incoming = [picked].flat()
  }
</script>

<div class={['drop', { over: app.dragging }]}>
  <div class="jars"><Jar size={92} level={app.dragging ? 0.8 : 0.32} state={app.dragging ? 'running' : 'ready'} /></div>
  <h2>{app.dragging ? 'Let go to add' : title}</h2>
  <p class="soft">{hint}</p>
  <button class="btn pour big" onclick={browse}>{button}</button>
</div>

<style>
  .drop {
    flex: 1; min-height: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center;
    border: 1.5px dashed color-mix(in oklch, var(--line), var(--soft) 35%); border-radius: calc(var(--round) * 1.6); padding: 2em;
    transition: background 0.2s, border-color 0.2s;
  }
  .over { background: color-mix(in oklch, var(--pour) 12%, transparent); border-color: var(--pour); border-style: solid; }
  h2 { font-size: 1.7em; margin-top: 0.8em; }
  p { max-width: 44ch; margin: 0.5em 0 1.5em; text-wrap: balance; }
</style>
