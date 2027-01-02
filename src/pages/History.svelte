<script lang="ts">
  import { untrack } from 'svelte'
  import { t, lang } from '../lang/index.svelte'
  import { ChevronDown, Copy, ExternalLink, FolderOpen, RotateCcw, Undo2, X } from '../look/icons'
  import { api, clock, fileName } from '../lib/api'
  import { app, Job, NAMES, queue, say } from '../lib/app.svelte'
  import Ask from '../lib/Ask.svelte'
  import { context, type Choice } from '../lib/ContextMenu.svelte'
  import { onward } from '../lib/tools'
  import { past, type Past } from '../lib/history.svelte'
  import { described } from '../lib/past'
  import Jar from '../lib/Jar.svelte'
  import Onward from '../lib/Onward.svelte'
  import Page from '../lib/Page.svelte'
  import Scene from '../lib/Scene.svelte'
  import { settings, type Tool } from '../lib/settings.svelte'
  import Thumb from '../lib/Thumb.svelte'

  let find = $state('')
  let only = $state<Tool | ''>('')
  let ask = $state<Ask>()
  /** Whether each file is still where it was put. Only new ones are looked for, so taking one off a long list costs nothing. */
  let there = $state.raw(new Map<string, boolean>())
  const here = (p: Past) => p.outputs.filter((o) => there.get(o) !== false)
  const gone = $derived(new Set(past.all.filter((p) => !here(p).length).map((p) => p.id)))
  /** The one whose files are all listed. */
  let open = $state<number | null>(null)
  const day = $derived(new Intl.DateTimeFormat(lang.region, { weekday: 'long', day: 'numeric', month: 'long' }))
  const hour = $derived(new Intl.DateTimeFormat(lang.region, { hour: 'numeric', minute: '2-digit' }))
  const midnight = (t: number) => new Date(t).setHours(0, 0, 0, 0)
  function when(t: number) {
    const ago = Math.round((midnight(Date.now()) - t) / 864e5)
    return ago === 0 ? 'Today' : ago === 1 ? 'Yesterday' : day.format(t)
  }
  const tools = $derived((Object.keys(NAMES) as Tool[]).filter((x) => past.all.some((p) => p.tool === x)))
  // The last of its kind may have been removed since.
  const filter = $derived(only && tools.includes(only) ? only : '')
  const shown = $derived.by(() => {
    const words = find.trim().toLowerCase()
    return past.all.filter((p) => (!filter || p.tool === filter) && (!words || `${p.name} ${t(NAMES[p.tool])} ${p.outputs.join(' ')}`.toLowerCase().includes(words)))
  })
  const days = $derived.by(() => {
    const by = new Map<number, Past[]>()
    for (const p of shown) { const d = midnight(p.at); const l = by.get(d); if (l) l.push(p); else by.set(d, [p]) }
    return [...by]
  })
  // Files that were moved or deleted since are marked, not hidden.
  $effect(() => {
    const known = untrack(() => there), ask = past.all.flatMap((p) => p.outputs).filter((o) => !known.has(o))
    if (ask.length) api.stillThere(ask).then((yes) => { const now = new Map(there); ask.forEach((o, i) => now.set(o, yes[i])); there = now })
  })
  const fail = (e: unknown) => say(String(e), true)
  const ending = (p: Past) => (p.outputs[0] ?? p.name).split('.').pop() ?? ''
  const pictured = (p: Past) => /\.(jpe?g|png|webp|gif|bmp|heic|avif|tiff?|mp4|mkv|mov|webm|avi|wmv|pdf)$/i.test(p.outputs[0] ?? '')
  async function again(p: Past) {
    const src = p.work && 'src' in p.work ? p.work.src : undefined
    const [file] = src ? await api.inspect([src]) : []
    const { detail, target, part } = described(p.work, file)
    const job = new Job(p.tool, p.name, detail)
    job.target = target
    if (part) job.part = { from: clock(part[0]) || '0:00', to: clock(part[1]) }
    queue.add(job)
    queue.start(job, p.work!, p.dir ?? null)
    app.view = settings.last = p.tool
  }
  /** Files can be dragged from here straight into a chat, an email or a folder. */
  function carry(e: DragEvent, p: Past) {
    e.preventDefault()
    app.carrying = true
    api.dragOut(here(p)).catch(fail).finally(() => (app.carrying = false))
  }
  function tidy() {
    const lost = past.all.filter((p) => gone.has(p.id))
    past.remove(...lost)
    say(lost.length === 1 ? 'Removed from the list.' : `${lost.length} files removed from the list.`, false, { label: 'Undo', go: () => past.restore(lost) }, 6000)
  }
  const openFile = (path: string) => api.openFile(path)
  const reveal = (path: string) => api.reveal(path)
  const copy = (files: string[]) => api.copyFiles(files).then(() => say('Copied. Paste it anywhere with Ctrl+V.'))
  const choices = (p: Past) => (): Choice[] => {
    const files = here(p), renamed = p.tool === 'rename'
    return [
      ...(files.length && !renamed ? [{ label: 'Open', icon: ExternalLink, go: () => openFile(files[0]) }, { label: 'Copy', icon: Copy, go: () => copy(files) }] : []),
      ...(files.length ? [{ label: 'Show in folder', icon: FolderOpen, go: () => reveal(files[0]) }] : []),
      null, ...(files.length && !renamed ? onward(files, p.tool) : []), null,
      ...(p.back ? [{ label: 'Undo', icon: Undo2, go: () => undo(p) }] : p.work ? [{ label: 'Repeat', icon: RotateCcw, go: () => again(p) }] : []),
      { label: 'Remove from history', icon: X, go: () => past.remove(p) },
    ]
  }
  async function undo(p: Past) {
    try { await api.renameFiles(p.back!); past.remove(p); say('Original names restored.') } catch (e) { fail(e) }
  }
</script>

<Page title="History">
  {#snippet actions()}
    {#if past.all.length}
      <input class="input" type="search" placeholder="Search history" aria-label="Search history" bind:value={find} />
      {#if !settings.remember}<button class="btn" onclick={() => (settings.remember = true)}>Turn on history</button>{/if}
      <button class="btn bare" onclick={async () => { if ((await ask!.ask()) === 'ok') past.clear() }}>Clear history</button>
    {/if}
  {/snippet}
  {#if tools.length > 1 || gone.size}<div class="bar">
    {#if tools.length > 1}<select aria-label="Show" value={filter} onchange={(e) => (only = e.currentTarget.value as Tool | '')}><option value="">{t('All tools')}</option>{#each tools as x}<option value={x}>{t(NAMES[x])}</option>{/each}</select>{/if}
    {#if gone.size}<button class="btn bare" title="Takes files that were moved or deleted off the list" onclick={tidy}>{t('Clear missing')} ({gone.size})</button>{/if}
  </div>{/if}
  {#each days as [d, items] (d)}
    <section>
      <h2>{t(when(d))}</h2>
      <ul>
        {#each items as p (p.id)}
          {const files = $derived(here(p))}
          <li class={['card', { gone: gone.has(p.id), wide: open === p.id }]} draggable={!gone.has(p.id) && p.outputs.length > 0} ondragstart={(e) => carry(e, p)} {@attach context(choices(p))}>
            <Jar size={36} level={gone.has(p.id) ? 0 : 0.85} state={gone.has(p.id) ? 'ready' : 'done'} label={ending(p)} />
            {#if settings.previews && pictured(p) && !gone.has(p.id)}{#key files[0]}<Thumb path={files[0]} />{/key}{/if}
            <div class="what">
              <div class="name clip" title={p.outputs[0]}>{p.name}</div>
              <div class="soft num clip">{[t(NAMES[p.tool]), hour.format(p.at), t(gone.has(p.id) ? 'Moved or deleted' : p.note ? p.note : p.outputs.length > 1 ? `${p.outputs.length} files` : '')].filter(Boolean).join(' · ')}</div>
            </div>
            {#if p.outputs.length > 1}<button class="btn bare" aria-expanded={open === p.id} onclick={() => (open = open === p.id ? null : p.id)}>See all {p.outputs.length}<ChevronDown size={15} style="rotate:{open === p.id ? 180 : 0}deg" /></button>{/if}
            {#if p.back}<button class="btn" onclick={() => undo(p)}><Undo2 size={15} />Undo</button>
            {:else if p.work}<button class="btn" title="Repeat with the same settings" onclick={() => again(p)}><RotateCcw size={15} /><span>Repeat</span></button>{/if}
            {#if !gone.has(p.id)}
              {#if p.tool !== 'rename'}<Onward paths={files} from={p.tool} name={p.name} />
              <button class="btn" title="Open" aria-label="Open {p.name}" onclick={() => openFile(files[0]).catch(fail)}><ExternalLink size={15} /><span>Open</span></button>
              <button class="btn bare icon" title="Copy" aria-label="Copy {p.name}" onclick={() => copy(files).catch(fail)}><Copy size={16} /></button>{/if}
              <button class="btn" title="Show in folder" aria-label="Show {p.name} in folder" onclick={() => reveal(files[0]).catch(fail)}><FolderOpen size={16} /><span>Show</span></button>
            {/if}
            <button class="btn bare icon" aria-label="Remove {p.name} from history" title="Remove from history. The file isn’t deleted." onclick={() => past.remove(p)}><X size={16} /></button>
            {#if open === p.id}<ul class="files">
              {#each p.outputs as o}
                {const lost = $derived(there.get(o) === false)}
                <li class={{ gone: lost }}><span class="name clip" title={o}>{fileName(o)}</span>
                  {#if lost}<span class="soft">Moved or deleted</span>{:else}
                    {#if p.tool !== 'rename'}<button class="btn bare icon" title="Open" aria-label="Open {fileName(o)}" onclick={() => openFile(o).catch(fail)}><ExternalLink size={15} /></button>{/if}
                    <button class="btn bare icon" title="Show in folder" aria-label="Show {fileName(o)} in folder" onclick={() => reveal(o).catch(fail)}><FolderOpen size={16} /></button>
                  {/if}</li>
              {/each}
            </ul>{/if}
          </li>
        {/each}
      </ul>
    </section>
  {:else}
    <div class="none"><Scene set="history" /><h2>{find || filter ? 'No results' : settings.remember ? 'No history yet' : 'History is off'}</h2>
      <p class="soft">{find ? 'Try part of the name, or the name of a tool.' : settings.remember ? 'Finished files appear here, so you can find and open them, or repeat what you did. The list never leaves this PC.' : 'Turn it on to list the files Decant makes, so you can find and open them again. The list never leaves this PC.'}</p>
      {#if !settings.remember && !find && !filter}<button class="btn pour big" onclick={() => (settings.remember = true)}>Turn on history</button>{/if}</div>
  {/each}
</Page>

<Ask bind:this={ask} title="Clear history?" ok="Clear history" danger><p>This empties the list. Your files aren’t deleted.</p></Ask>

<style>
  section { container: past / inline-size; } h2 { padding: 0.5em 0 0.6em; }
  ul { list-style: none; margin: 0 0 0.6em; padding: 0; display: flex; flex-direction: column; gap: calc(0.5em * var(--gap)); }
  li { display: flex; align-items: center; gap: 0.8em; padding-block: calc(0.6em * var(--gap)); padding-inline: 1em 0.6em; border-radius: var(--round); background: var(--surface); border: 1px solid var(--line); content-visibility: auto; contain-intrinsic-height: auto 4em; }
  .bar { display: flex; align-items: center; gap: 0.6em; flex-wrap: wrap; } .bar .btn { margin-inline-start: auto; }
  li.wide { flex-wrap: wrap; content-visibility: visible; }
  .files { flex: 1 0 100%; gap: 0; margin: 0; max-height: 18em; overflow: auto; animation: down 0.16s var(--settle); }
  .files li { padding-block: 0; padding-inline: 0.9em 0.3em; min-height: 2.5em; border: 0; border-top: 1px solid var(--line); border-radius: 0; background: none; } .files .name { flex: 1; font-weight: 500; }
  @keyframes down { from { opacity: 0; translate: 0 -6px; } }
  .what { flex: 1; min-width: 6em; } .name { font-weight: 600; } .gone .name { color: var(--soft); text-decoration: line-through; } .what .soft { font-size: 0.93em; }
  .input { width: 14em; }
  .none { flex: 1; display: grid; place-content: center; justify-items: center; text-align: center; } .none h2 { font-size: 1.7em; padding-top: 0.8em; } .none p { max-width: 44ch; text-wrap: balance; }
  li[draggable='true'] { cursor: grab; } li :global(.btn) { cursor: default; }
  @container past (max-width: 62em) { li :global(.onward > span) { display: none; } }
  @container past (max-width: 46em) { li :global(.btn > span) { display: none; } li { flex-wrap: wrap; justify-content: flex-end; } }
</style>
