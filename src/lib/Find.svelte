<script lang="ts">
  // One box that finds everything: tools, settings, themes, clips and finished files. With files in hand, it lists what can be done with them instead.
  import type { Component } from 'svelte'
  import { tick, untrack } from 'svelte'
  import { open as choose } from '@tauri-apps/plugin-dialog'
  import { drafts } from '../edit/drafts.svelte'
  import { lang, t } from '../lang/index.svelte'
  import { Circle, Clapperboard, ClipboardPaste, Download, FilePlus2, FolderOpen, History, Minimize2, Monitor, Plus, Repeat, RotateCcw, Save, Scissors, Search, Settings2, Square } from '../look/icons'
  import { LOOKS, type OwnLook } from '../look/looks'
  import { addons } from './addons.svelte'
  import { mb } from './addon'
  import { ADDON, ALSO, SETTINGS } from './also'
  import { api, fileName, type FileInfo } from './api'
  import { app, loaded, NAMES, say, show } from './app.svelte'
  import { library } from './clips.svelte'
  import { spread } from './feel'
  import { find, go as spot } from './seek.svelte'
  import { fullscreen } from './frame.svelte'
  import { guide } from './guide.svelte'
  import { past } from './history.svelte'
  import { score } from './match'
  import { packs } from './packs.svelte'
  import { inShort, run, suits } from './recipes.svelte'
  import { clipsTab, rec, start, stop } from './recorder.svelte'
  import { autoTone, CAPTURE, GLASSES, look, modeColours, MODES, OLEDS, settings, type Recipe } from './settings.svelte'
  import { fits, shrink, sizes, TOOL } from './tools'
  let { browse, paste }: { browse: () => void; paste: () => void } = $props()

  type Hit = { name: string; /** What sort of thing it is. */ kind: string; /** Other words it's found by. */ also?: string; icon?: Component<{ size?: number }>; /** A little of each colour, in place of an icon. */ dots?: string[]; hint?: string; /** Put before others that fit as well. */ lead?: number; go: () => unknown }
  let box = $state<HTMLDialogElement>()
  let list = $state<HTMLElement>()
  let typed = $state('')
  let at = $state(0)
  const id = $props.id()
  const both = (...words: string[]) => words.join(' ')

  const day = $derived(new Intl.DateTimeFormat(lang.region, { day: 'numeric', month: 'short', hour: 'numeric', minute: '2-digit' }))

  const everything = $derived.by((): Hit[] => {
    if (!find.open || find.files.length) return []
    const on = rec.clips !== null
    return [
      // Hidden tools too: this is how somebody finds one again.
      ...[...CAPTURE, ...settings.order.filter((x) => !CAPTURE.includes(x))].map((x): Hit => ({ name: t(NAMES[x]), also: NAMES[x], kind: 'Tool', icon: TOOL[x], lead: 22, go: () => show(x) })),
      ...drafts.all.map((d): Hit => ({ name: d.name, also: ALSO.draft, kind: 'Unfinished edit', icon: Scissors, lead: 8, hint: day.format(d.at), go: () => drafts.resume(d) })),
      rec.on ? { name: t('Stop recording'), also: ALSO.record, kind: 'Action', icon: Square, lead: 14, hint: settings.keys.record, go: stop } : { name: t('Start recording'), also: ALSO.record, kind: 'Action', icon: Circle, lead: 14, hint: settings.keys.record, go: start },
      on ? { name: t('Save clip'), also: ALSO.clip, kind: 'Action', icon: Save, lead: 14, hint: settings.keys.save, go: () => api.record.saveClip() } : { name: t('Turn on instant replay'), also: ALSO.clip, kind: 'Action', icon: Save, lead: 14, go: () => { settings.clips.on = true; clipsTab(); show('record') } },
      ...(on ? [{ name: t('Turn off instant replay'), also: ALSO.clip, kind: 'Action', icon: Save, lead: 6, go: () => { settings.clips.on = false } } satisfies Hit] : []),
      ...(on || rec.on ? [{ name: t('Mark moment'), also: ALSO.mark, kind: 'Action', icon: Plus, lead: 12, hint: settings.keys.mark || undefined, go: () => api.record.mark() } satisfies Hit] : []),
      { name: t('Choose files'), also: ALSO.choose, kind: 'Action', icon: FilePlus2, lead: 10, hint: 'Ctrl+O', go: browse },
      { name: t('Paste files or a link'), also: ALSO.paste, kind: 'Action', icon: ClipboardPaste, lead: 10, hint: 'Ctrl+V', go: paste },
      { name: t('Open recordings folder'), also: ALSO.folder, kind: 'Action', icon: FolderOpen, lead: 6, go: async () => api.openFolder(await api.record.folder(settings.recordDir)) },
      { name: t('Full screen'), also: ALSO.full, kind: 'Action', icon: Monitor, lead: 6, hint: 'F11', go: fullscreen },
      { name: t('Setup and tour'), also: ALSO.tour, kind: 'Action', icon: RotateCcw, lead: 6, go: () => (guide.now = 'setup') },
      ...settings.presets.map((p): Hit => ({ name: t(p.name), also: both(p.name, ALSO.preset), kind: 'Preset', icon: Minimize2, lead: 9, hint: p.mode === 'size' ? `${p.mb} MB` : undefined, go: () => { const { mode, mb, quality, maxHeight, hevc } = p; Object.assign(settings.compress, { mode, mb, quality, maxHeight, hevc }); show('compress') } })),
      ...settings.recipes.map((r): Hit => ({ name: r.name, also: both(ALSO.recipe, inShort(r)), kind: 'Recipe', icon: Repeat, lead: 12, go: () => pickFor(r) })),
      ...MODES.map(([m, name]): Hit => ({ name: t(name), also: both(name, ALSO.mode), kind: 'Mode', dots: modeColours(m === 'system' ? autoTone() : m).slice(0, 2), lead: 8, go: () => spread(() => (settings.mode = m)) })),
      ...Object.entries(LOOKS).map(([l, x]): Hit => ({ name: t(x.name), also: both(x.name, ALSO.look), kind: 'Style', icon: Square, lead: 7, go: () => packs.look(l as OwnLook) })),
      ...packs.here.map((p): Hit => ({ name: t(p.name), also: both(p.name, ALSO.look), kind: 'Style', icon: Square, lead: 7, go: () => packs.wear(p) })),
      ...GLASSES.map((g): Hit => { const x = look(g); return { name: x.name, also: ALSO.theme, kind: 'Theme', dots: [`oklch(0.42 ${0.085 * x.c} ${x.h})`, x.pour], lead: 5, go: () => spread(() => { settings.glass = g; settings.oled = null; settings.pour = null }) } }),
      ...OLEDS.map((g): Hit => { const x = look(g); return { name: x.name, also: ALSO.black, kind: 'Theme', dots: ['#000', x.pour], lead: 5, go: () => spread(() => { settings.mode = 'oled'; settings.oled = g; settings.pour = null }) } }),
      { name: t('Settings'), also: ALSO.settings, kind: 'Tool', icon: Settings2, lead: 20, hint: 'Ctrl+,', go: () => spot('') },
      ...SETTINGS.map(([name, , also]): Hit => ({ name: t(name), also: both(name, also, ALSO.setting), kind: 'Setting', icon: Settings2, lead: 4, go: () => spot(name) })),
      ...addons.all.map((a): Hit => ({ name: t(a.name), also: both(a.name, ADDON[a.id] ?? '', ALSO.addon), kind: 'Add-on', icon: Download, lead: 10, hint: a.installed ? t('Installed') : mb(a.size), go: () => { addons.filter = 'all'; return spot(a.name, 'addons') } })),
      ...library.all.map((c): Hit => ({ name: c.name, also: both(c.game, ALSO.file), kind: 'Clip', icon: Clapperboard, hint: day.format(c.at), go: () => library.view(c.path) })),
      // Recordings are in the list above already.
      ...past.all.filter((p) => p.outputs.length && p.tool !== 'record' && p.tool !== 'rename').map((p): Hit => ({ name: p.name, also: both(fileName(p.outputs[0]), t(NAMES[p.tool])!), kind: 'History', icon: History, hint: day.format(p.at), go: () => api.openFile(p.outputs[0]) })),
    ]
  })

  /** A recipe chosen before its files. */
  async function pickFor(r: Recipe) {
    const files = await choose({ multiple: true, title: r.name, filters: [{ name: t('Supported files'), extensions: app.about?.inputs ?? ['*'] }] })
    if (files?.length) await run(r, files)
  }

  // --- with files in hand
  let recipes = $state.raw<Recipe[]>([])
  let held = $state.raw<FileInfo[] | null>(null)
  $effect(() => {
    const paths = find.files
    if (!paths.length) { held = null; recipes = []; return }
    let gone = false
    // Folders are opened up, and files no tool knows are left out.
    Promise.all([api.inspect($state.snapshot(paths)), loaded]).then(async ([f]) => {
      if (gone) return
      held = f
      const can = f.length ? await suits(f.map((x) => x.path)).catch(() => []) : []
      if (!gone) recipes = can
    })
    return () => (gone = true)
  })
  const choices = $derived.by((): Hit[] => {
    if (!held) return []
    const paths = held.map((f) => f.path), can = fits(paths)
    return [
      ...can.map((x): Hit => ({ name: t(NAMES[x]), also: NAMES[x], kind: '', icon: TOOL[x], go: () => show(x, $state.snapshot(find.files)) })),
      ...(can.includes('compress') ? sizes() : []).map((p): Hit => ({ name: t(p.name), also: both(p.name, ALSO.preset), kind: 'Compress now', icon: Minimize2, hint: `${p.mb} MB`, go: () => shrink(paths, p) })),
      ...recipes.map((r): Hit => ({ name: r.name, also: both(ALSO.recipe, inShort(r)), kind: 'Recipe', icon: Repeat, go: () => run(r, paths) })),
    ]
  })

  const link = $derived(/^https?:\/\/\S+\.\S+$/.test(typed.trim()) ? typed.trim() : '')
  const MOST = 60
  const hits = $derived.by((): Hit[] => {
    const all = find.files.length ? choices : everything
    if (link && !find.files.length) return [{ name: t('Download this video'), kind: 'Download', icon: Download, go: () => { show('download'); app.link = link } }]
    if (!typed.trim()) return find.files.length ? all : all.filter((h) => h.kind === 'Tool' || h.kind === 'Action' || h.kind === 'Unfinished edit')
    return all.map((h) => ({ h, s: score(typed, h.name, h.also) })).filter((x): x is { h: Hit; s: number } => x.s !== null)
      .sort((a, b) => b.s + (b.h.lead ?? 0) - a.s - (a.h.lead ?? 0)).slice(0, MOST).map((x) => x.h)
  })
  $effect(() => { void typed; void find.files; at = 0 })
  const on = $derived(Math.min(at, hits.length - 1))
  async function to(i: number) {
    if (!hits.length) return
    at = (i + hits.length) % hits.length
    await tick()
    list?.querySelector('.here')?.scrollIntoView({ block: 'nearest' })
  }

  $effect(() => {
    if (find.open && !box!.open) untrack(() => {
      typed = ''
      at = 0
      box!.showModal()
      library.refresh().catch(() => {}) // the folder may not be there yet
      void packs.refresh()
    })
    else if (!find.open && box!.open) box!.close()
  })
  function pick(h: Hit | undefined) {
    if (!h) return
    box!.close()
    // Closed first: changing tools closes whatever box is open.
    Promise.resolve().then(h.go).catch((e) => say(String(e), true))
  }
  function keys(e: KeyboardEvent) {
    // Enter also ends a word typed in Japanese, Chinese or Korean.
    if (e.isComposing) return
    const step = { ArrowDown: on + 1, ArrowUp: on - 1, PageDown: Math.min(hits.length - 1, on + 7), PageUp: Math.max(0, on - 7) }[e.key]
    if (step !== undefined) { e.preventDefault(); to(step) }
    if (e.key === 'Enter') { e.preventDefault(); pick(hits[on]) }
  }
  const title = $derived(find.files.length === 1 ? fileName(find.files[0]) : t(`${find.files.length} files`))
</script>

<dialog class="lg-thick" closedby="any" aria-label={find.files.length ? 'Choose what to do' : 'Search'} bind:this={box} onclose={() => { find.open = false; find.files = [] }}>
  {#if find.open}
    <div class="ask">
      <Search size={19} />
      <!-- svelte-ignore a11y_autofocus -->
      <input type="text" autofocus spellcheck="false" autocomplete="off" role="combobox" aria-expanded="true" aria-controls="{id}-list" aria-activedescendant={hits.length ? `${id}-${on}` : undefined} aria-autocomplete="list"
        aria-label={find.files.length ? 'Choose what to do' : 'Search'} placeholder={find.files.length ? 'What do you want to do?' : 'Search tools, settings, clips and files'} bind:value={typed} onkeydown={keys} />
      {#if find.files.length}<span class="held clip" title={title}>{title}</span>{/if}
    </div>
    <div class="scroll" bind:this={list}>
      <ul class="glide" id="{id}-list" role="listbox" aria-label={find.files.length ? 'Choose what to do' : 'Results'}>
        {#each hits as h, i}
          {const Icon = $derived(h.icon)}
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <li id="{id}-{i}" role="option" aria-selected={i === on} class={{ here: i === on }} onpointermove={() => { if (at !== i) at = i }} onclick={() => pick(h)}>
            {#if h.dots}<i class="dots" style="--a:{h.dots[0]};--b:{h.dots[1]}"></i>{:else if Icon}<Icon size={18} />{/if}
            <span class="name clip">{h.name}</span>
            {#if h.hint}<small class="num">{h.hint}</small>{/if}
            {#if h.kind}<small class="kind">{t(h.kind)}</small>{/if}
          </li>
        {/each}
      </ul>
      {#if !hits.length && (!find.files.length || held)}<p class="none">{find.files.length && !typed ? 'Decant can’t open this file type.' : 'No results'}</p>{/if}
    </div>
  {/if}
</dialog>

<style>
  dialog { margin: min(14vh, 8em) auto auto; width: min(40em, 92vw); padding: 0; overflow: clip; border-radius: calc(var(--round) * 0.8 + 0.9em); outline: none; }
  dialog[open] { display: flex; flex-direction: column; animation: open 0.17s var(--spring); }
  @keyframes open { from { opacity: 0; scale: 0.97; translate: 0 -8px; } }
  dialog::backdrop { background: oklch(0.2 0.02 var(--h) / 0.3); }
  .ask { display: flex; align-items: center; gap: 0.8em; padding: 0 1.1em; border-bottom: 1px solid var(--line); }
  .ask input { flex: 1; min-width: 0; height: 3.3em; border: 0; background: none; outline: 0; font-size: 1.1em; user-select: text; cursor: text; } .ask input::placeholder { color: var(--soft); opacity: 1; }
  .held { max-width: 45%; padding: 0.3em 0.7em; border-radius: calc(var(--round) * 0.6); background: color-mix(in oklch, var(--ink) 9%, transparent); font-weight: 600; }
  .scroll { overflow: hidden auto; max-height: min(27em, 60vh); padding: 6px; }
  .scroll::-webkit-scrollbar-thumb { background-color: color-mix(in oklch, var(--ink) 30%, transparent); }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: flex; align-items: center; gap: 0.8em; min-height: 2.6em; padding: 0 0.8em; border-radius: calc(var(--round) * 0.7); }
  li.here { color: var(--on-pour); } li.here small { color: inherit; }
  ul::before { background: var(--pour); border-radius: calc(var(--round) * 0.7); transition-duration: 0.11s; }
  li:active { scale: 0.995; }
  .name { flex: 1; font-weight: 500; } small { flex: none; color: var(--soft); font-size: 0.9em; } .kind { min-width: 5em; text-align: end; }
  .dots { flex: none; width: 18px; height: 18px; border-radius: 50%; background: linear-gradient(115deg, var(--a) 50%, var(--b) 50%); box-shadow: 0 0 0 1px color-mix(in oklch, var(--ink) 35%, transparent); }
  .none { padding: 1.6em; text-align: center; color: var(--soft); }
  @media (max-width: 560px) { .kind { display: none; } }
</style>
