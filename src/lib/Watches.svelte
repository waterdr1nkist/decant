<script lang="ts">
  // The watched folders: what each one does with a new file, and how that's going.
  import { open } from '@tauri-apps/plugin-dialog'
  import { lang, t } from '../lang/index.svelte'
  import { Check, FolderPlus, Trash2, X } from '../look/icons'
  import { folderName } from './api'
  import { say } from './app.svelte'
  import { settings, type WatchRule } from './settings.svelte'
  import { fresh } from './steps'
  import { how, type Badge } from './watching.svelte'
  const THEN = [['jpg', 'Convert to JPG'], ['png', 'Convert to PNG'], ['webp', 'Convert to WebP'], ['pdf', 'Convert to PDF'], ['docx', 'Convert to Word (DOCX)'], ['mp4', 'Convert to MP4'], ['mp3', 'Convert to MP3'], ['srt', 'Create subtitles (SRT)']]
  const hour = $derived(new Intl.DateTimeFormat(lang.region, { hour: 'numeric', minute: '2-digit' }))
  const pick = (from?: string) => open({ directory: true, title: t('Choose a folder to watch'), defaultPath: from })
  const same = (a: string, b: string) => a.replace(/[\\/]+$/, '').toLowerCase() === b.replace(/[\\/]+$/, '').toLowerCase()
  const taken = (dir: string, but?: WatchRule) => { const yes = settings.watches.some((w) => w !== but && same(w.dir, dir)); if (yes) say('This folder is already being watched.'); return yes }
  async function add() { const dir = await pick(); if (dir && !taken(dir)) settings.watches.push({ id: fresh(settings.watches), on: true, dir, then: 'jpg' }) }
  async function change(w: WatchRule) { const dir = await pick(w.dir); if (dir && !taken(dir, w)) w.dir = dir }
  function remove(w: WatchRule) {
    const was = $state.snapshot(settings.watches)
    settings.watches = settings.watches.filter((x) => x.id !== w.id)
    say('Folder is no longer watched.', false, { label: 'Undo', go: () => (settings.watches = was) }, 6000)
  }
  function told(b: Badge) {
    if (b.state === 'gone') return 'Folder not found'
    if (!b.name) return 'Waiting for files'
    return b.state === 'done' ? `${b.name} · ${hour.format(b.at)}` : b.state === 'failed' ? `Couldn’t process ${b.name}` : b.state === 'skipped' ? `Skipped ${b.name}` : b.state === 'cancelled' ? `Cancelled ${b.name}` : `Working on ${b.name}`
  }
</script>

{#if settings.watches.length}<ul>
  {#each settings.watches as w (w.id)}
    {const b = $derived(how(w))}
    <li>
      <div><input class="switch" type="checkbox" role="switch" aria-label="Watch {folderName(w.dir)}" bind:checked={w.on} /><button class="link clip" title={w.dir} onclick={() => change(w)}>{folderName(w.dir)}</button>
        {#if b}<span class={['badge clip num', { warn: b.state === 'gone' || b.state === 'failed' }]} role="status" title={t(told(b))}>{#if b.state === 'done'}<Check size={13} strokeWidth={3} />{:else if b.state === 'gone' || b.state === 'failed'}<X size={13} strokeWidth={3} />{/if}<span class="clip">{t(told(b))}</span></span>{/if}</div>
      <div><select aria-label="What to do with new files" bind:value={w.then}>
          {#each THEN as [v, name]}<option value={v}>{t(name)}</option>{/each}
          <option value="clean">Remove metadata</option>
          {#each settings.presets as p}<option value="preset:{p.name}">Compress: {t(p.name)}</option>{/each}
          {#each settings.recipes as r (r.id)}<option value="recipe:{r.id}">Recipe: {r.name}</option>{/each}
          {#if w.then.startsWith('recipe:') && !settings.recipes.some((r) => `recipe:${r.id}` === w.then) || w.then.startsWith('preset:') && !settings.presets.some((p) => `preset:${p.name}` === w.then)}<option value={w.then}>Deleted</option>{/if}
        </select>
        <button class="btn bare icon" title="Stop watching this folder" aria-label="Stop watching {folderName(w.dir)}" onclick={() => remove(w)}><Trash2 size={16} /></button></div>
    </li>
  {/each}
</ul>{/if}
<button class="btn add" onclick={add}><FolderPlus size={16} />Add a folder</button>

<style>
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.6em; }
  li { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5em 1em; padding-block: 0.6em 0.7em; padding-inline: 0.8em 0.5em; border-radius: var(--round); background: var(--sunk); }
  div { display: flex; align-items: center; gap: 0.7em; min-width: 0; } div:first-child { flex: 1 1 14em; } div:last-child { gap: 0.3em; } .link { font-weight: 600; max-width: 15em; }
  .badge { display: inline-flex; align-items: center; gap: 0.35em; min-width: 0; max-width: 22em; padding: 0.1em 0.7em; border-radius: 99px; background: color-mix(in oklch, var(--ink) 9%, transparent); font-size: 0.9em; } .badge > :global(svg) { color: var(--good); }
  .warn { background: var(--bad-bg); color: var(--bad); } .badge.warn > :global(svg) { color: inherit; }
  select { max-width: 17em; } .add { align-self: start; }
</style>
