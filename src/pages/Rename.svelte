<script lang="ts" module>
  import { t } from '../lang/index.svelte'
  /** Kept while other tools are used. */
  const bench = $state({ files: [] as string[], /** What they were last put in order by. */ by: '' as '' | 'name' | 'date' | 'size' })
</script>

<script lang="ts">
  import { ArrowRight, FolderPlus, Plus, X } from '../look/icons'
  import { open } from '@tauri-apps/plugin-dialog'
  import { api, fileName, folderName, folderOf, type NewName } from '../lib/api'
  import { app, say } from '../lib/app.svelte'
  import Drop from '../lib/Drop.svelte'
  import { past } from '../lib/history.svelte'
  import Page from '../lib/Page.svelte'
  import { settings } from '../lib/settings.svelte'

  const TOKENS = [['{name}', 'Original name'], ['{number}', 'Number'], ['{date}', 'Date'], ['{time}', 'Time'], ['{folder}', 'Folder']]
  const r = $derived(settings.rename)
  let plan = $state.raw<NewName[]>([])
  let drop = $state<Drop>()
  let busy = $state(false)
  let box = $state<HTMLInputElement>()
  const changed = $derived(plan.filter((n) => n.to !== fileName(n.from)))
  const wrong = $derived(plan.filter((n) => n.problem).length)

  $effect(() => {
    if (!app.incoming.length) return
    const paths = app.incoming
    app.incoming = []
    api.filesIn(paths).then((files) => {
      const fresh = files.filter((f) => !bench.files.includes(f))
      if (!files.length) return say('There are no files in that folder.', true)
      bench.files.push(...fresh)
      if (fresh.length) bench.by = ''
    })
  })
  // Every keystroke shows what the names would become. Answers that arrive late are ignored.
  let turn = 0
  $effect(() => {
    const files = $state.snapshot(bench.files), rule = $state.snapshot(r), mine = ++turn
    if (!files.length) { plan = []; return }
    const wait = setTimeout(() => api.planNames(files, rule).then((p) => { if (mine === turn) plan = p }, (e) => say(String(e), true)), 40)
    return () => clearTimeout(wait)
  })
  function put(token: string) {
    const at = box?.selectionStart ?? r.pattern.length, to = box?.selectionEnd ?? at
    r.pattern = r.pattern.slice(0, at) + token + r.pattern.slice(to)
    setTimeout(() => { box?.focus(); box?.setSelectionRange(at + token.length, at + token.length) })
  }
  /** Numbers follow the order of the list. */
  async function sort(by: typeof bench.by) {
    bench.by = by
    if (by) try { const files = await api.sortFiles($state.snapshot(bench.files), by); if (bench.by === by && files.length === bench.files.length) bench.files = files } catch (e) { say(String(e), true) }
  }
  async function folder() { const d = await open({ directory: true, title: t('Choose folder') }); if (d) app.incoming = [d] }
  async function go() {
    if (!changed.length) return say('No names would change. Edit the pattern first.')
    if (wrong) return say(wrong === 1 ? '1 name has a problem, marked in the list. Nothing is renamed until it’s fixed.' : `${wrong} names have a problem, marked in the list. Nothing is renamed until it's fixed.`, true)
    const pairs = changed.map((n): [string, string] => [n.from, `${folderOf(n.from)}\\${n.to}`])
    busy = true
    try {
      await api.renameFiles(pairs)
      const back = pairs.map(([a, b]): [string, string] => [b, a])
      const item = past.add({ tool: 'rename', name: pairs.length === 1 ? fileName(pairs[0][1]) : t(`${pairs.length} files in ${folderName(folderOf(pairs[0][0]))}`), outputs: pairs.map((p) => p[1]), back })
      const was = [...bench.files]
      bench.files = []
      say(pairs.length === 1 ? 'Renamed.' : `${pairs.length} files renamed.`, false, { label: 'Undo', go: async () => {
        try { await api.renameFiles(back); bench.files = was; if (item) past.remove(item); say('Original names restored.') } catch (e) { say(String(e), true) }
      } }, 20000)
    } catch (e) { say(String(e), true) } finally { busy = false }
  }
</script>

<Page title="Rename files">
  {#snippet actions()}
    {#if bench.files.length}
      <button class="btn bare" onclick={() => (bench.files = [])}>Clear list</button>
      <button class="btn" title="Add folder" aria-label="Add folder" onclick={folder}><FolderPlus size={17} /><span class="wide">Add folder</span></button>
      <button class="btn" onclick={() => drop?.browse()}><Plus size={17} />Add files</button>
    {/if}
  {/snippet}
  {#if bench.files.length}
    <div class="split">
      <ul>
        {#each plan as n, i (n.from)}
          <li class={{ bad: n.problem, same: n.to === fileName(n.from) }}>
            <span class="clip" title={n.from}>{fileName(n.from)}</span><ArrowRight class="onwards" size={15} />
            <span class="to"><b class="clip" title={n.to}>{n.to}</b>{#if n.problem}<small>{t(n.problem)}</small>{/if}</span>
            <button class="btn bare icon" aria-label="Remove {fileName(n.from)} from the list" title="Remove from list" onclick={() => bench.files.splice(i, 1)}><X size={15} /></button>
          </li>
        {/each}
      </ul>
      <aside class="card">
        <label><span>New name</span><input class="input" bind:this={box} bind:value={r.pattern} placeholder="Trip {'{number}'}" spellcheck="false" /></label>
        <div class="tokens">{#each TOKENS as [token, name]}<button class="btn" title="Insert {token}" onclick={() => put(token)}>{t(name)}</button>{/each}</div>
        {#if r.pattern.includes('{number}')}
          <div class="two">
            <label><span>Start at</span><input class="input num" type="number" min="0" max="999999" bind:value={() => r.start, (v) => (r.start = Math.max(0, Math.floor(Number(v) || 0)))} /></label>
            <label><span>Digits</span><select bind:value={r.digits}><option value={0}>Auto</option><option value={2}>01</option><option value={3}>001</option><option value={4}>0001</option></select></label>
          </div>
        {/if}
        {#if r.pattern.includes('{date}') || r.pattern.includes('{time}')}<p class="soft">Uses the date taken if a photo has one, otherwise the date modified.</p>{/if}
        <div class="two">
          <label><span>Sort by</span><select bind:value={() => bench.by, sort}><option value="">As added</option><option value="name">Name</option><option value="date">Date</option><option value="size">Size</option></select></label>
          <button class="btn" onclick={() => bench.files.reverse()}>Reverse</button>
        </div>
        <label><span>Find</span><input class="input" bind:value={r.find} placeholder="IMG_" spellcheck="false" /></label>
        <label><span>Replace with</span><input class="input" bind:value={r.replace} placeholder="Leave empty to delete" spellcheck="false" /></label>
        <label><span>Letter case</span><select bind:value={r.case}><option value="">Unchanged</option><option value="lower">lowercase</option><option value="upper">UPPERCASE</option><option value="title">Capitalise Each Word</option></select></label>
        <label class="line"><span>Lowercase extensions</span><input class="switch" type="checkbox" role="switch" bind:checked={r.lowerExt} /></label>
        <button class="link soft" onclick={() => Object.assign(r, { pattern: '{name}', find: '', replace: '', case: '', start: 1, digits: 0, lowerExt: false })}>Reset</button>
      </aside>
    </div>
  {/if}
  <div class={['empty', { hide: bench.files.length > 0 }]}>
    <Drop bind:this={drop} set="rename" title="Drop files or a folder to rename" hint="Add numbers or dates, or find and replace text. You see every new name first, and you can undo it." extensions={['*']}>
      <button class="btn big" onclick={folder}><FolderPlus size={17} />Choose folder</button>
    </Drop>
  </div>
  {#snippet foot()}
    <span class="soft what">{bench.files.length ? (wrong ? `${wrong} with a problem` : 'The files stay where they are. Only their names change.') : 'Works with any file type.'}</span>
    <button class="btn pour big" disabled={!plan.length || busy} onclick={go}>{changed.length > 1 ? `Rename ${changed.length} files` : 'Rename'}</button>
  {/snippet}
</Page>

<style>
  .split { flex: 1; margin-bottom: calc(-1 * var(--under)); min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr) 18.5em; gap: 1.2em; }
  ul { list-style: none; margin: 0; padding: 0 0 var(--under); min-height: 0; overflow: auto; }
  li { display: grid; grid-template-columns: minmax(0, 1fr) auto minmax(0, 1.2fr) auto; align-items: center; gap: 0.8em; min-height: calc(2.9em * var(--gap) + 0.4em); padding-block: 0; padding-inline: 0.9em 0.3em; border-bottom: 1px solid var(--line); content-visibility: auto; contain-intrinsic-height: auto 3.2em; }
  li > :global(svg), li > .clip { color: var(--soft); } b { display: block; font-weight: 600; } .same b { font-weight: 400; color: var(--soft); }
  .to { min-width: 0; } .bad b, small { color: var(--bad); } small { display: block; }
  aside { display: flex; flex-direction: column; gap: 1em; overflow: auto; padding: 1.1em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); align-self: start; max-height: calc(100% - var(--under)); }
  aside > * { flex: none; } aside > .link { align-self: start; }
  label { display: flex; flex-direction: column; gap: 0.35em; font-weight: 500; min-width: 0; } .two { display: grid; grid-template-columns: 1fr 1fr; gap: 0.7em; align-items: end; } label.line { flex-direction: row; align-items: center; justify-content: space-between; }
  .tokens { display: flex; flex-wrap: wrap; gap: 0.6em 0.4em; } .tokens .btn { min-height: 2em; padding: 0 0.7em; font-size: 0.93em; }
  @container page (width < 50em) { .wide { display: none; } }
  .what { flex: 1; }
  .empty { flex: 1; display: flex; min-height: 0; } .hide { display: none; }
</style>
