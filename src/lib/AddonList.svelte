<script lang="ts">
  // Everything that can be added to Decant: what it's good for, what it takes up, and one button that does the next thing.
  import { open } from '@tauri-apps/plugin-dialog'
  import { t } from '../lang/index.svelte'
  import { Download, FolderOpen, RefreshCw, ShieldCheck, Trash2 } from '../look/icons'
  import { among, FILTERS, mb, toGet, total } from './addon'
  import { addons } from './addons.svelte'
  import { ADDON, ALSO } from './also'
  import { api, type Addon } from './api'
  import { say } from './app.svelte'
  import Ask from './Ask.svelte'
  import Jar from './Jar.svelte'
  import { fits, sift } from './sift.svelte'

  import { packs } from './packs.svelte'
  import { pack, settings, tone } from './settings.svelte'
  import { spread } from './feel'
  import { LETTERS } from '../look/pack'
  import { Check, Plus } from '../look/icons'

  /** What each style looks like by day and by night. They're photographs of Decant. */
  const PICTURES = import.meta.glob<string>('../look/worlds/pictures/*.webp', { eager: true, query: '?url', import: 'default' })
  const picture = (id: string) => PICTURES[`../look/worlds/pictures/${id}-${tone() === 'light' ? 'light' : 'dark'}.webp`]

  void addons.refresh()
  void packs.refresh()
  const typed = $derived(!!sift.typed.trim())
  /** Styles are among the looks. */
  const styles = $derived(typed ? packs.all.filter((p) => fits(t(p.name), `${p.name} ${ALSO.look} ${t('Style')} ${t('Add-ons')}`)) : addons.filter === 'all' || addons.filter === 'styles' ? packs.all : addons.filter === 'installed' ? packs.here : [])
  const shown = $derived(typed ? addons.all.filter((a) => fits(t(a.name), `${a.name} ${ADDON[a.id] ?? ''} ${t('Add-ons')}`)) : among(addons.all, addons.filter))
  const sum = $derived(total(addons.all)), place = $derived(addons.place)
  const busy = $derived(Object.keys(addons.going).length > 0)
  const names = (ids: string[]) => ids.map((id) => t(addons.of(id)?.name ?? id)).join(', ')

  let asks = $state<Ask>()
  let asked = $state.raw<Addon | null>(null)
  async function remove(a: Addon) {
    if (!a.dependents.length) return addons.remove(a)
    asked = a
    if (await asks!.ask()) await addons.remove(a, true)
  }
  async function pick() {
    const dir = await open({ directory: true, title: t('Choose folder'), defaultPath: place && !place.missing ? place.dir : undefined })
    if (dir) await addons.move(dir)
  }
  const level = (a: Addon) => { const g = addons.going[a.id]; return g ? (g.progress ?? 0) : a.installed ? 1 : a.partial / a.size }
  const mood = (a: Addon) => (addons.going[a.id] ? 'running' : addons.damaged(a) ? 'failed' : a.installed ? 'done' : 'ready')
</script>

{#if !typed}
  <div class="pills glide fill" role="group" aria-label="Show">
    {#each FILTERS as [id, name] (id)}<button class={{ here: addons.filter === id }} aria-pressed={addons.filter === id} onclick={() => (addons.filter = id)}>{t(name)}</button>{/each}
  </div>
{/if}
<!-- What the models take up says nothing about styles: those come with Decant. -->
{#if typed ? fits(t('Add-ons')) : addons.filter !== 'styles'}
  <div class="sum" data-find={t('Add-ons')}>
    <b class="num">{sum.count > 1 ? `${mb(sum.bytes)} used across ${sum.count} add-ons` : sum.count ? `${mb(sum.bytes)} used by 1 add-on` : 'No add-ons installed yet'}</b>
    {#if place?.free != null}<span class="soft num">{mb(place.free)} free</span>{/if}
    <div class="bar" aria-hidden="true"><i style:width="{place?.free != null && sum.bytes ? Math.max(1, (100 * sum.bytes) / (sum.bytes + place.free)) : 0}%"></i></div>
    <p class="soft">Extra models that run on this PC, for the tools that offer them. Each is downloaded once, checked, and works offline after that.</p>
  </div>
{/if}
{#if place && (typed ? fits(t('Add-ons folder'), t('Add-ons')) : addons.filter !== 'styles')}
  <div class="where" data-find={t('Add-ons folder')}>
    <div class="at"><b>Add-ons folder</b><small class="path soft">{place.dir}</small>{#if place.missing}<small class="bad">This folder isn’t there. Connect its drive, or choose another one.</small>{/if}</div>
    {#if addons.moving}<span class="soft num">{t(addons.moving.text)}{addons.moving.progress != null ? ` · ${Math.round(addons.moving.progress * 100)}%` : ''}</span><button class="btn" onclick={() => addons.stopMoving()}>Cancel</button>
    {:else}
      {#if place.own}<button class="link soft" disabled={busy} onclick={() => addons.move(null)}>Reset</button>{/if}
      <button class="btn" disabled={place.missing} onclick={() => api.openFolder(place.dir).catch((e) => say(String(e), true))}><FolderOpen size={16} />Open folder</button>
      <button class="btn" disabled={busy} onclick={pick}>Change folder…</button>
    {/if}
  </div>
{/if}

<div class="cards">
  {#each shown as a (a.id)}
    {const going = $derived(addons.going[a.id])}
    {const bad = $derived(addons.damaged(a))}
    {const need = $derived(toGet(a, addons.all))}
    <article class="card" data-find={t(a.name)} aria-label={t(a.name)}>
      <Jar level={level(a)} state={mood(a)} size={44} />
      <div class="what">
        <h3>{t(a.name)}</h3>
        <p>{t(a.summary)}</p>
        {#if a.used_by.length}<small class="soft">Used in: {a.used_by.map((x) => t(x)).join(', ')}</small>{/if}
        {#if a.dependents.length}<small class="soft">Needed by: {names(a.dependents)}</small>{/if}
        {#if !a.installed && need.also.length}<small class="soft">Also downloads: {names(need.also.map((d) => d.id))}</small>{/if}
        <ul><li class="num">{a.installed ? mb(a.bytes) : mb(need.size)}</li><li title={a.license_url}>{a.license}</li><li>100% offline</li></ul>
      </div>
      <div class="do">
        {#if going}
          <small class="soft num">{t(going.text)}</small><button class="btn" onclick={() => addons.cancel(a)}>Cancel</button>
        {:else if a.installed}
          <small class={['num', bad ? 'bad' : 'soft']}>{addons.checking[a.id] ? 'Checking' : bad ? 'Damaged. Repair downloads it again.' : 'Installed'}</small>
          {#if bad}<button class="btn pour" disabled={!!addons.moving} onclick={() => addons.install(a)}><RefreshCw size={16} />Repair</button>
          {:else}<button class="btn" disabled={addons.checking[a.id]} title="Checks every byte against the original" onclick={() => addons.verify(a)}><ShieldCheck size={16} />Verify</button>{/if}
          <button class="btn" disabled={!!addons.moving} onclick={() => remove(a)}><Trash2 size={16} />Remove</button>
        {:else}
          {#if a.partial}<small class="soft num">{mb(a.partial)} of {mb(a.size)} downloaded</small><button class="btn" onclick={() => addons.remove(a)}>Discard</button>{/if}
          <button class="btn pour" disabled={!!addons.moving || place?.missing} onclick={() => addons.install(a)}><Download size={16} />{a.partial ? 'Resume' : 'Install'}</button>
        {/if}
      </div>
    </article>
  {/each}
</div>
{#if styles.length || (!typed && addons.filter === 'styles')}
  <div class="styles"><h3>Styles</h3><button class="btn" onclick={() => packs.take()}><Plus size={16} />Import .decant-look file…</button></div>
  <div class="looks">
    {#each styles as p (p.id)}
      {const on = $derived(pack()?.id === p.id)}
      {const [page, ink] = $derived([p.colours[tone()]?.bg, p.colours[tone()]?.ink])}
      <article class={['card', 'look', { on }]} data-find={t(p.name)} aria-label={t(p.name)}>
        <button class="picture" disabled={on || packs.busy[p.id]} aria-label={t(`Use ${p.name}`)} onclick={() => packs.use(p)} style:background={page} style:color={ink}>
          {#if picture(p.id)}<img src={picture(p.id)} alt="" draggable="false" loading="lazy" />{:else}<Jar level={0.6} state="ready" size={72} look={p.base} vessel={p.vessel} />{/if}
          {#if on}<span class="badge"><Check size={14} strokeWidth={3.5} /></span>{/if}
        </button>
        <div class="what"><h3 style:font-family={p.letters && LETTERS[p.letters]}>{t(p.name)}</h3><p>{t(p.about)}</p>{#if !p.own && p.author}<small class="soft">By {p.author}</small>{/if}</div>
        <div class="do">
          {#if on}<small class="soft">In use</small>{/if}
          {#if p.installed}<button class="btn icon" title="Remove" aria-label={t(`Remove ${p.name}`)} onclick={() => packs.remove(p)}><Trash2 size={16} /></button>{/if}
          {#if on}<button class="btn" onclick={() => spread(() => packs.off())}>Turn off</button>{:else}<button class="btn pour" disabled={packs.busy[p.id]} onclick={() => packs.use(p)}>Use</button>{/if}
        </div>
      </article>
    {/each}
  </div>
{/if}
{#if !typed && addons.known && !shown.length && !styles.length}<p class="soft empty">{addons.filter === 'installed' ? 'No add-ons installed yet' : 'Nothing here yet.'}</p>{/if}

<Ask bind:this={asks} title={asked ? `Remove ${asked.name}?` : ''} ok="Remove" danger>
  {#if asked}<p>These add-ons need it, and won’t work without it: {names(asked.dependents)}</p>{/if}
</Ask>

<style>
  .sum { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 0.5em 1em; align-items: baseline; } .sum b { font-weight: 600; font-size: 1.08em; }
  .bar, .sum p { grid-column: 1 / -1; } .sum p { max-width: 48em; text-wrap: pretty; }
  .bar { height: 8px; border-radius: 8px; background: var(--sunk); overflow: clip; } .bar i { display: block; height: 100%; border-radius: inherit; background: var(--pour); transition: width 0.3s var(--settle); }
  .where { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5em; }
  .at { flex: 1 1 18em; min-width: 0; } .at b { font-weight: 500; } .at small { display: block; } .path { overflow-wrap: anywhere; user-select: text; }
  .pills { display: flex; flex-wrap: wrap; gap: 4px; }
  .pills button { min-height: 2.15em; padding: 0 0.9em; border: 0; border-radius: calc(var(--round) * 0.8); background: none; color: var(--soft); font-weight: 500; transition: background-color 0.12s, color 0.1s, scale 0.2s var(--spring); }
  .pills button:hover { background: color-mix(in oklch, var(--ink) 7%, transparent); color: var(--ink); } .pills button:active { scale: 0.96; transition-duration: 0.04s; }
  .pills .here, .pills .here:hover { background: none; color: var(--on-pour); font-weight: 600; }
  .cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 24em), 1fr)); gap: 0.9em; } .cards:empty { display: none; }
  article { display: grid; grid-template-columns: auto minmax(0, 1fr); grid-template-rows: 1fr auto; gap: 0.9em 1em; padding: 1.1em; border: 1px solid var(--line); border-radius: var(--round); }
  .what { display: grid; gap: 0.35em; align-content: start; } h3 { font: 600 1.05em/1.3 var(--ui); } .what p { text-wrap: pretty; }
  ul { display: flex; flex-wrap: wrap; gap: 0.4em; list-style: none; margin: 0.3em 0 0; padding: 0; } li { padding: 0.1em 0.6em; border-radius: calc(var(--round) * 0.5); background: var(--sunk); font-size: 0.88em; font-weight: 500; }
  .do { grid-column: 1 / -1; display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 0.5em; } .do small { flex: 1 1 9em; } .bad { color: var(--bad); }
  /* A gallery: the picture is what somebody chooses by, and a click on it puts the style on. */
  .looks { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 17em), 1fr)); gap: 1em; }
  .look { grid-template: auto 1fr auto / minmax(0, 1fr); gap: 0.75em; padding: 0.7em; } .look .what { padding: 0 0.3em; } .look .do { padding: 0 0.3em 0.2em; flex-wrap: nowrap; } .look.on { border-color: var(--focus); }
  .picture { position: relative; display: grid; place-items: center; aspect-ratio: 1180 / 780; padding: 0; border: 0; border-radius: calc(var(--round) * 0.6); overflow: clip; box-shadow: inset 0 0 0 1px color-mix(in oklch, var(--ink) 18%, transparent); transition: scale 0.25s var(--spring); }
  .picture img { display: block; width: 100%; height: 100%; object-fit: cover; transition: scale 0.5s var(--settle); } .picture::after { content: ''; position: absolute; inset: 0; border-radius: inherit; box-shadow: inset 0 0 0 1px color-mix(in oklch, var(--ink) 18%, transparent); }
  .picture:enabled:hover img { scale: 1.035; } .picture:enabled:active { scale: 0.98; transition-duration: 0.04s; } .picture:disabled { opacity: 1; cursor: default; }
  .badge { position: absolute; z-index: 1; top: 0.6em; inset-inline-end: 0.6em; display: grid; place-items: center; width: 26px; height: 26px; border-radius: 50%; background: var(--focus); color: var(--surface); box-shadow: 0 0 0 2px var(--surface); }
  .styles { display: flex; align-items: center; justify-content: space-between; gap: 0.6em; flex-wrap: wrap; margin-top: 0.4em; }
  .empty { padding: 1.4em 0; text-align: center; }
</style>
