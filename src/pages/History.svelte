<script lang="ts">
  import { ExternalLink, FolderOpen, RotateCcw, Undo2, X } from '@lucide/svelte'
  import { api } from '../lib/api'
  import { app, Job, NAMES, queue, say } from '../lib/app.svelte'
  import Ask from '../lib/Ask.svelte'
  import { past, type Past } from '../lib/history.svelte'
  import Jar from '../lib/Jar.svelte'
  import Page from '../lib/Page.svelte'
  import Scene from '../lib/Scene.svelte'
  import { settings } from '../lib/settings.svelte'
  import Thumb from '../lib/Thumb.svelte'

  let find = $state('')
  let ask = $state<Ask>()
  let gone = $state.raw(new Set<number>())
  const day = new Intl.DateTimeFormat(undefined, { weekday: 'long', day: 'numeric', month: 'long' })
  const hour = new Intl.DateTimeFormat(undefined, { hour: 'numeric', minute: '2-digit' })
  const midnight = (t: number) => new Date(t).setHours(0, 0, 0, 0)
  function when(t: number) {
    const ago = Math.round((midnight(Date.now()) - t) / 864e5)
    return ago === 0 ? 'Today' : ago === 1 ? 'Yesterday' : day.format(t)
  }
  const shown = $derived.by(() => {
    const words = find.trim().toLowerCase()
    return past.all.filter((p) => !words || `${p.name} ${NAMES[p.tool]} ${p.outputs[0] ?? ''}`.toLowerCase().includes(words))
  })
  const days = $derived.by(() => {
    const by = new Map<number, Past[]>()
    for (const p of shown) { const d = midnight(p.at); by.set(d, [...(by.get(d) ?? []), p]) }
    return [...by]
  })
  // Files that were moved or deleted since are marked, not hidden.
  $effect(() => {
    const all = past.all
    api.stillThere(all.map((p) => p.outputs[0] ?? '')).then((there) => (gone = new Set(all.filter((_, i) => !there[i]).map((p) => p.id))))
  })
  const fail = (e: unknown) => say(String(e), true)
  const ending = (p: Past) => (p.outputs[0] ?? p.name).split('.').pop() ?? ''
  const pictured = (p: Past) => /\.(jpe?g|png|webp|gif|bmp|heic|avif|tiff?|mp4|mkv|mov|webm|avi|wmv|pdf)$/i.test(p.outputs[0] ?? '')
  function again(p: Past) {
    const src = p.work && 'src' in p.work ? p.work.src : undefined
    const job = new Job(p.tool, p.name, { path: src })
    queue.add(job)
    queue.start(job, p.work!, p.dir ?? null)
    app.view = settings.last = p.tool
  }
  async function undo(p: Past) {
    try { await api.renameFiles(p.back!); past.remove(p); say('The old names are back.') } catch (e) { fail(e) }
  }
</script>

<Page title="History">
  {#snippet actions()}
    {#if past.all.length}
      <input class="input" type="search" placeholder="Find a file" aria-label="Find a file" bind:value={find} />
      <button class="btn bare" onclick={async () => { if ((await ask!.ask()) === 'ok') past.clear() }}>Clear history</button>
    {/if}
  {/snippet}
  {#each days as [d, items] (d)}
    <section>
      <h2>{when(d)}</h2>
      <ul>
        {#each items as p (p.id)}
          <li class={{ gone: gone.has(p.id) }}>
            <Jar size={36} level={gone.has(p.id) ? 0 : 0.85} state={gone.has(p.id) ? 'ready' : 'done'} label={ending(p)} />
            {#if settings.previews && pictured(p) && !gone.has(p.id)}<Thumb path={p.outputs[0]} />{/if}
            <div class="what">
              <div class="name clip" title={p.outputs[0]}>{p.name}</div>
              <div class="soft num clip">{NAMES[p.tool]} · {hour.format(p.at)}{gone.has(p.id) ? ' · Moved or deleted' : p.note ? ` · ${p.note}` : p.outputs.length > 1 ? ` · ${p.outputs.length} files` : ''}</div>
            </div>
            {#if p.back}<button class="btn" onclick={() => undo(p)}><Undo2 size={15} />Undo</button>
            {:else if p.work}<button class="btn" title="Do the same thing again" onclick={() => again(p)}><RotateCcw size={15} /><span>Do again</span></button>{/if}
            {#if !gone.has(p.id)}
              {#if p.tool !== 'rename'}<button class="btn" title="Open it" aria-label="Open {p.name}" onclick={() => api.openFile(p.outputs[0]).catch(fail)}><ExternalLink size={15} /><span>Open</span></button>{/if}
              <button class="btn" title="Show it in its folder" aria-label="Show {p.name} in its folder" onclick={() => api.reveal(p.outputs[0]).catch(fail)}><FolderOpen size={16} /><span>Show</span></button>
            {/if}
            <button class="btn bare icon" aria-label="Forget {p.name}" title="Forget this. The file stays." onclick={() => past.remove(p)}><X size={16} /></button>
          </li>
        {/each}
      </ul>
    </section>
  {:else}
    <div class="none"><Scene set="history" /><h2>{find ? 'Nothing by that name' : settings.remember ? 'Nothing here yet' : 'History is off'}</h2>
      <p class="soft">{find ? 'Try part of the name, or the name of a tool.' : settings.remember ? 'Everything Decant makes is listed here, so you can open it, find it or do it again. The list never leaves this PC.' : 'Switch it on in Settings to keep a list of what Decant makes.'}</p></div>
  {/each}
</Page>

<Ask bind:this={ask} title="Clear the history?" ok="Clear history"><p>The list is emptied. Your files stay where they are.</p></Ask>

<style>
  section { container: past / inline-size; } h2 { padding: 0.5em 0 0.6em; }
  ul { list-style: none; margin: 0 0 0.6em; padding: 0; display: flex; flex-direction: column; gap: calc(0.5em * var(--gap)); }
  li { display: flex; align-items: center; gap: 0.8em; padding: calc(0.6em * var(--gap)) 0.6em calc(0.6em * var(--gap)) 1em; border-radius: var(--round); background: var(--surface); border: 1px solid var(--line); content-visibility: auto; contain-intrinsic-height: auto 4em; }
  .what { flex: 1; min-width: 6em; } .name { font-weight: 600; } .gone .name { color: var(--soft); text-decoration: line-through; } .what .soft { font-size: 0.93em; }
  .input { width: 14em; }
  .none { flex: 1; display: grid; place-content: center; justify-items: center; text-align: center; } .none h2 { font-size: 1.7em; padding-top: 0.8em; } .none p { max-width: 44ch; text-wrap: balance; }
  @container past (max-width: 40em) { .btn > span { display: none; } }
</style>
