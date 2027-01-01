<script lang="ts">
  // A list of programs by file name. One is added from what's running, and taken out again with a click.
  import { X } from '../look/icons'
  let { label, list = $bindable(), apps, added }: { label: string; list: string[]; apps: [string, string][]; /** Called with each new one, as it can't be on two lists. */ added?: (id: string) => void } = $props()
  const left = $derived(apps.filter(([id]) => !list.includes(id)))
  const called = (id: string) => apps.find(([a]) => a === id)?.[1] ?? id
  function add(el: HTMLSelectElement) { if (el.value) { list = [...list, el.value]; added?.(el.value) } el.value = '' }
</script>

<div class="programs">
  <label><span>{label}</span><select onchange={(e) => add(e.currentTarget)}><option value="">Add an app</option>{#each left as [id, name] (id)}<option value={id}>{name}</option>{/each}</select></label>
  {#if list.length}<ul>{#each list as id (id)}<li><span class="clip" title="{id}.exe">{called(id)}</span><button aria-label="Remove {called(id)}" title="Remove" onclick={() => (list = list.filter((x) => x !== id))}><X size={13} /></button></li>{/each}</ul>{/if}
</div>

<style>
  .programs { display: grid; gap: 0.5em; } label { display: grid; gap: 0.35em; font-weight: 500; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-wrap: wrap; gap: 0.35em; } li { display: flex; align-items: center; max-width: 100%; padding-inline-start: 0.8em; border-radius: 99px; background: var(--sunk); }
  button { display: grid; place-items: center; width: 2em; height: 2em; border: 0; border-radius: 50%; background: none; color: var(--soft); } button:hover { color: var(--ink); background: color-mix(in oklch, var(--ink) 9%, transparent); }
</style>
