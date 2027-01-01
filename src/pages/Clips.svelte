<script lang="ts" module>
  /** Saved clips already spoken of, so coming back to the page doesn't say so again. */
  const told = new Set<string>()
</script>

<script lang="ts">
  import { untrack } from 'svelte'
  import { t, lang } from '../lang/index.svelte'
  import { ArrowLeft, ArrowRight, Copy, FolderOpen, Star, Trash2, X } from '../look/icons'
  import Badge from '../clips/Badge.svelte'
  import Card from '../clips/Card.svelte'
  import Viewer from '../clips/Viewer.svelte'
  import { api, size } from '../lib/api'
  import { queue, say, show } from '../lib/app.svelte'
  import Ask from '../lib/Ask.svelte'
  import { library, type Clip } from '../lib/clips.svelte'
  import Page from '../lib/Page.svelte'
  import { clipsTab, rec } from '../lib/recorder.svelte'
  import Row from '../lib/Row.svelte'
  import Scene from '../lib/Scene.svelte'
  import { settings } from '../lib/settings.svelte'

  let find = $state('')
  /** A game's name, '' for clips without one, or null for all of them. */
  let game = $state<string | null>(null)
  let stars = $state(false)
  let picked = $state.raw<ReadonlySet<string>>(new Set())
  let ask = $state<Ask>()
  let going = $state.raw<Clip[]>([])

  const day = $derived(new Intl.DateTimeFormat(lang.region, { weekday: 'long', day: 'numeric', month: 'long' }))
  const old = $derived(new Intl.DateTimeFormat(lang.region, { day: 'numeric', month: 'long', year: 'numeric' }))
  const hour = $derived(new Intl.DateTimeFormat(lang.region, { hour: 'numeric', minute: '2-digit' }))
  const short = $derived(new Intl.DateTimeFormat(lang.region, { day: 'numeric', month: 'short', hour: 'numeric', minute: '2-digit' }))
  const midnight = (t: number) => new Date(t).setHours(0, 0, 0, 0)
  function when(at: number) {
    const ago = Math.round((midnight(Date.now()) - midnight(at)) / 864e5)
    return ago === 0 ? 'Today' : ago === 1 ? 'Yesterday' : ago < 300 ? day.format(at) : old.format(at)
  }
  const named = (g: string) => g || 'No game'

  const shown = $derived.by(() => {
    const words = find.trim().toLowerCase()
    const list = library.all.filter((c) => (game === null || c.game === game) && (!stars || library.starred(c)) && (!words || `${c.name} ${c.game} ${c.rest}`.toLowerCase().includes(words)))
    const fresh = (a: Clip, b: Clip) => b.at - a.at || b.changed - a.changed
    const rank = new Map(library.games.map(([g], i) => [g, i]))
    return list.sort({ new: fresh, old: (a: Clip, b: Clip) => fresh(b, a), game: (a: Clip, b: Clip) => rank.get(a.game)! - rank.get(b.game)! || fresh(a, b), big: (a: Clip, b: Clip) => b.size - a.size }[settings.clipSort])
  })
  const groups = $derived.by(() => {
    const by = new Map<string, Clip[]>()
    for (const c of shown) { const k = settings.clipSort === 'big' ? '' : settings.clipSort === 'game' ? named(c.game) : when(c.at); const g = by.get(k); if (g) g.push(c); else by.set(k, [c]) }
    return [...by]
  })
  const now = $derived(library.all.find((c) => c.path === library.open))
  const place = $derived(shown.findIndex((c) => c.path === library.open))
  const chosen = $derived(shown.filter((c) => picked.has(c.path)))
  const jobs = $derived(queue.of('clips').filter((j) => j.state !== 'done'))
  const fail = (e: unknown) => say(String(e), true)

  // Anything that finishes may have put a file in the folder, and so may coming back to Decant.
  const ended = $derived(queue.jobs.filter((j) => j.state === 'done').length)
  $effect(() => { void ended; void settings.recordDir; library.refresh().catch(fail) })
  $effect(() => { if (game !== null && !library.games.some(([g]) => g === game)) game = null })
  for (const j of untrack(() => queue.of('clips'))) if (j.state === 'done') told.add(j.id)
  $effect(() => {
    for (const j of queue.of('clips')) if (j.state === 'done' && !told.has(j.id)) {
      told.add(j.id)
      say(j.text ? `Clip saved. ${t(j.text)}.` : 'Clip saved.', false, { label: 'Show', go: () => library.view(j.outputs[0]) })
    }
  })

  const choose = (c: Clip) => { const next = new Set(picked); if (!next.delete(c.path)) next.add(c.path); picked = next }
  const copy = (list: Clip[]) => api.copyFiles(list.map((c) => c.path)).then(() => say(list.length === 1 ? 'Clip copied. Paste it in a chat or a folder.' : `${list.length} clips copied. Paste them in a chat or a folder.`), fail)
  async function remove(list: Clip[]) {
    if (!list.length) return
    going = list
    if ((await ask!.ask()) !== 'ok') return
    // On to the next one, as when sorting through a pile.
    if (library.open) library.open = (shown[place + 1] ?? shown[place - 1])?.path ?? null
    picked = new Set()
    try { await library.remove(list); say(list.length === 1 ? 'Clip moved to the Recycle Bin.' : `${list.length} clips moved to the Recycle Bin.`) } catch (e) { fail(e) }
  }
  const step = (by: number) => { const to = shown[place + by]; if (to) library.open = to.path }
  const folder = () => api.record.folder(settings.recordDir).then(api.openFolder).catch(fail)
  function keys(e: KeyboardEvent) {
    if (now || !picked.size || document.querySelector('dialog[open]') || (e.target as HTMLElement).closest('.input')) return
    if (e.key === 'Escape') picked = new Set()
    if (e.key === 'Delete') remove(chosen)
  }
</script>

<svelte:window onfocus={() => library.refresh().catch(fail)} onkeydown={keys} />

{#snippet foot()}
  <span class="grow num"><b>{chosen.length === 1 ? '1 clip selected' : `${chosen.length} clips selected`}</b> · {size(chosen.reduce((n, c) => n + c.size, 0))}</span>
  <button class="btn bare" onclick={() => (picked = new Set())}><X size={16} /><span>Cancel</span></button>
  <button class="btn" onclick={() => copy(chosen)}><Copy size={16} />Copy</button>
  <button class="btn" onclick={() => remove(chosen)}><Trash2 size={16} />Delete</button>
{/snippet}

<Page wide title="Clips" foot={!now && chosen.length ? foot : undefined}>
  {#snippet actions()}
    {#if now}
      <button class="btn" title="Back to all clips (Esc)" onclick={() => (library.open = null)}><ArrowLeft size={16} />All clips</button>
      <button class="btn icon" title="Previous clip (Page Up)" aria-label="Previous clip" disabled={place < 1} onclick={() => step(-1)}><ArrowLeft size={16} /></button>
      <button class="btn icon" title="Next clip (Page Down)" aria-label="Next clip" disabled={place < 0 || place >= shown.length - 1} onclick={() => step(1)}><ArrowRight size={16} /></button>
    {:else if library.all.length}
      <input class="input find" type="search" placeholder="Search clips" aria-label="Search clips" bind:value={find} />
      <select aria-label="Sort by" bind:value={settings.clipSort}><option value="new">Newest first</option><option value="old">Oldest first</option><option value="game">By game</option><option value="big">Largest first</option></select>
      <button class="btn icon" title="Open clips folder" aria-label="Open clips folder" onclick={folder}><FolderOpen size={17} /></button>
    {/if}
  {/snippet}

  {#if now}
    <!-- Its name can change while it's open, and what's been trimmed and muted stays. -->
    {#key `${now.taken} ${now.rest} ${now.changed} ${now.size}`}<Viewer clip={now} {step} remove={() => remove([now])} copy={() => copy([now])} />{/key}
  {:else}
    {#if library.all.length}
      <div class="sieve">
        {#if library.games.length > 8}
          <select aria-label="Game" value={game ?? '*'} onchange={(e) => { const v = e.currentTarget.value; game = v === '*' ? null : v }}><option value="*">All games</option>{#each library.games as [g, n] (g)}<option value={g}><Badge game={g} />{t(named(g))} ({n})</option>{/each}</select>
        {:else}
          <div class="games" role="group" aria-label="Game">
            <button class="btn" aria-pressed={game === null} onclick={() => (game = null)}>All games <span class="num">{library.all.length}</span></button>
            {#each library.games as [g, n] (g)}<button class="btn" aria-pressed={game === g} onclick={() => (game = game === g ? null : g)}><Badge game={g} /><span class="clip">{t(named(g))}</span> <span class="num">{n}</span></button>{/each}
          </div>
        {/if}
        <button class="btn" aria-pressed={stars} onclick={() => (stars = !stars)}><Star size={16} fill={stars ? 'currentColor' : 'none'} />Favourites</button>
      </div>
    {/if}
    {#each jobs as job (job.id)}<Row {job} label="MP4" />{/each}
    {#each groups as [title, list] (title)}
      <section>
        {#if title}<h2>{#if settings.clipSort === 'game'}<Badge game={list[0].game} />{/if}{t(title)}</h2>{/if}
        <ul>{#each list as c (c.path)}
          <Card clip={c} when={settings.clipSort === 'new' || settings.clipSort === 'old' ? hour.format(c.at) : short.format(c.at)} chosen={picked.has(c.path)} choosing={chosen.length > 0} choose={() => choose(c)} copy={() => copy([c])} />
        {/each}</ul>
      </section>
    {:else}
      {#if library.ready}<div class="none"><Scene set="video" />
        {#if library.all.length}<h2>No results</h2><p class="soft">Try another game, or part of a clip’s name.</p>
        {:else if rec.clips !== null}<h2>No clips yet</h2><p class="soft">Instant replay is on. Press {settings.keys.save} in any game, and the last {settings.clips.seconds} seconds appear here.</p>
        {:else}<h2>No clips yet</h2><p class="soft">Turn on instant replay, then press {settings.keys.save} when something good happens. The moments before are saved here, sorted by game.</p>
          <button class="btn pour big" onclick={() => { clipsTab(); show('record') }}>Set up instant replay</button>{/if}
      </div>{/if}
    {/each}
  {/if}
</Page>

<Ask bind:this={ask} title={going.length === 1 ? 'Delete this clip?' : `Delete ${going.length} clips?`} ok="Delete"><p>{going.length === 1 ? 'It goes to the Recycle Bin, so you can still get it back.' : 'They go to the Recycle Bin, so you can still get them back.'}</p></Ask>

<style>
  .find { width: 13em; }
  .sieve { display: flex; align-items: flex-start; gap: 0.5em; padding-bottom: 0.3em; } .games { flex: 1; display: flex; flex-wrap: wrap; gap: 0.55em 0.45em; min-width: 0; } .games .btn { max-width: 16em; padding: 0 0.85em; } .games .num { font-weight: 400; opacity: 0.8; }
  .sieve > select { margin-right: auto; }
  h2 { display: flex; align-items: center; gap: 0.5em; padding: 0.4em 0 0.65em; }
  ul { list-style: none; margin: 0 0 0.9em; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(min(17em, 100%), 1fr)); gap: calc(1em * var(--gap)); }
  .none { flex: 1; display: grid; place-content: center; justify-items: center; text-align: center; } .none h2 { font-size: 1.7em; padding-top: 0.8em; } .none p { max-width: 46ch; text-wrap: balance; } .none .btn { margin-top: 1.2em; }
  .grow { flex: 1; }
  @container page (width < 46em) { .find { width: 9em; } }
  @container page (width < 34em) { .btn.bare > span { display: none; } }
</style>
