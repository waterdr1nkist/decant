<script lang="ts">
  import { ArrowUpCircle, Search, Settings2, Smartphone } from './look/icons'
  import { listen } from '@tauri-apps/api/event'
  import { getCurrentWebview } from '@tauri-apps/api/webview'
  import { getCurrentWindow, UserAttentionType } from '@tauri-apps/api/window'
  import { onMount, tick, untrack } from 'svelte'
  import { api, type Face } from './lib/api'
  import { lang, t } from './lang/index.svelte'
  import { app, NAMES, queue, say } from './lib/app.svelte'
  import ContextMenu from './lib/ContextMenu.svelte'
  import { own } from './lib/menu'
  import { arrived, keepWatch, missing } from './lib/watching.svelte'
  import { drafts } from './edit/drafts.svelte'
  import { cut, mix } from './edit/edit.svelte'
  import { projects } from './edit/projects.svelte'
  import Ask from './lib/Ask.svelte'
  import { knock, lite, still } from './lib/feel'
  import Find from './lib/Find.svelte'
  import { fades } from './lib/fades'
  import { find, search } from './lib/seek.svelte'
  import Flood from './lib/Flood.svelte'
  import { beforeClosing, close, dress, frame, follow, fullscreen } from './lib/frame.svelte'
  import { guide } from './lib/guide.svelte'
  import Incoming from './lib/Incoming.svelte'
  import { fit } from './lib/fit'
  import { near } from './lib/near.svelte'
  import SendTo from './lib/SendTo.svelte'
  import { sift } from './lib/sift.svelte'
  import { past } from './lib/history.svelte'
  import Keys from './lib/Keys.svelte'
  import Logo from './lib/Logo.svelte'
  import { library } from './lib/clips.svelte'
  import { grouped } from './lib/order'
  import { need, page, rest, type View } from './lib/pages.svelte'
  import Shortcuts from './lib/Shortcuts.svelte'
  import Splash from './lib/Splash.svelte'
  import Toasts from './lib/Toasts.svelte'
  import { clipsTab, keepUp, rec, start as tape } from './lib/recorder.svelte'
  import { letter, nameOf, readLayout, shared } from './lib/keynames'
  import { applyLook, CAPTURE, inOtherTone, layout, paint, save, settings, tone, type Tool } from './lib/settings.svelte'
  import { check, next, update } from './lib/updates.svelte'
  import { TOOL } from './lib/tools'
  import { Trail } from './lib/trail'
  import WindowKeys from './lib/WindowKeys.svelte'
  import { hush, tune } from './look/sound'
  import { kit } from './look/worlds/kit.svelte'
  import { isWorld } from './look/worlds/worlds'

  /** A clip is enlarged over everything. */
  const watching = $derived(app.view === 'clips' && library.watching)
  const capture = $derived(CAPTURE.filter((t) => !settings.hidden.includes(t)))
  const files = $derived(settings.order.filter((t) => !CAPTURE.includes(t) && !settings.hidden.includes(t)))
  const shown = $derived([...capture, ...files])
  const groups = $derived(grouped(files))
  // Windows' transparency effects switched off, or a contrast theme in use.
  const plain = matchMedia('(prefers-reduced-transparency: reduce), (prefers-contrast: more), (forced-colors: active)')
  let systemSolid = $state(plain.matches)
  const forced = matchMedia('(forced-colors: active)')
  let contrast = $state(forced.matches)
  forced.onchange = () => (contrast = forced.matches)
  /** Any CSS colour as three numbers, for the parts of the window Windows draws. */
  const dab = new OffscreenCanvas(1, 1).getContext('2d', { willReadFrequently: true })!
  function rgb(colour: string) { dab.fillStyle = colour; dab.fillRect(0, 0, 1, 1); return [...dab.getImageData(0, 0, 1, 1).data.slice(0, 3)] }
  plain.onchange = () => (systemSolid = plain.matches)
  // On a PC that would struggle, or one that's saving its battery, Decant draws less. Looked at again on coming back, since a charger may have been unplugged.
  let slow = $state(false)
  const weigh = () => api.slowPc().then((s) => (slow = s), () => {})
  weigh()
  const calm = matchMedia('(prefers-reduced-motion: reduce)')
  let systemStill = $state(calm.matches)
  calm.onchange = () => (systemStill = calm.matches)

  // Narrow windows get the slim sidebar by themselves. Larger text needs a wider one, but never more than Decant opens with.
  let wide = $state(innerWidth)
  const flat = $derived(layout() !== 'side')
  const slim = $derived(!flat && (settings.slim || wide < Math.min(920, 58 * settings.text)))
  // Some styles have the tools along the top or the bottom. There, they have their names under them for as long as there's room for all of them,
  // which depends on the language and the font too. So it's measured: once they don't fit, `fits` is how wide the window has to be before they might.
  // The font and the shortcuts come a moment after the buttons, so it's measured again whenever a button or the room for them changes size.
  let fits = $state(0), fonts = $state(0)
  const tight = $derived(flat && wide < fits)
  const sizes = $derived([settings.look, settings.text, settings.spacing, lang.code, shown.join(), update.version, update.state, near.on, settings.keys.save, settings.keys.record, settings.keys.mark, fonts].join())
  document.fonts.onloadingdone = () => fonts++
  $effect.pre(() => { void sizes; fits = 0 })
  $effect(() => {
    void [sizes, groups]
    const list = flat ? nav?.querySelector<HTMLElement>('.scroll') : null
    if (!list) return
    const room = new ResizeObserver(() => { const over = list.scrollWidth - list.clientWidth; if (over > 1 && !tight) fits = wide + over })
    for (const e of [list, ...list.querySelectorAll('button')]) room.observe(e)
    return () => room.disconnect()
  })
  // In some languages a name is longer than its button. Clips and Record are side by side, and so are the big shortcuts, so those shrink together.
  $effect(() => {
    void sizes
    if (slim || tight || !nav) return
    const bar = nav, done = ['.studio .tray button > span', '.studio .handy button > .clip', '.files button > span'].map((which, i) => fit(bar, which, i < 2))
    return () => done.forEach((f) => f())
  })
  const Back = $derived(isWorld(settings.look) ? kit.back[settings.look] : undefined)
  const Front = $derived(isWorld(settings.look) ? kit.front[settings.look] : undefined)
  // Scenery moves only while somebody's here to see it, and never while the graphics card has a recording to make.
  let away = $state(!document.hasFocus())
  $effect(() => { document.documentElement.toggleAttribute('data-idle', away || rec.on || !settings.scenery) })
  // Short, skippable, and never in the way of someone who opened a file, wants less motion, or has a slow PC.
  const opens = settings.splash && settings.motion && !calm.matches && settings.lite !== 'on' && !document.hidden
  let opening = $state(opens)
  const welcome = () => { if (!settings.met) guide.now = 'setup' }
  if (!opens) setTimeout(welcome, 200)

  const painted = new Promise<void>((ok) => new PerformanceObserver((_, o) => { o.disconnect(); ok() }).observe({ type: 'paint', buffered: true }))
  $effect(() => { if (app.view) nav?.querySelector('.files .here')?.scrollIntoView({ block: 'nearest', inline: 'nearest' }) })
  $effect(() => {
    applyLook(systemSolid, systemStill, slow)
    // Windows' own menus and file windows follow the app's light or dark choice.
    getCurrentWindow().setTheme(settings.mode === 'system' ? null : settings.mode === 'light' ? 'light' : 'dark').catch(() => {})
    const look = getComputedStyle(document.body)
    const colour = (name: string) => rgb(look.getPropertyValue(name))
    const back = colour('--bg')
    const box = nav?.getBoundingClientRect(), round = nav ? parseFloat(getComputedStyle(nav).borderTopLeftRadius) : 0
    const line = contrast ? null : colour('--line')
    // With the opening animation on, the window starts as one sheet of glass next time.
    const sheet = settings.splash && settings.motion && !systemStill && !lite()
    const face = (): Face => {
      const glass = colour('--glass')
      if (sheet) return { back: tone() === 'oled' ? [0, 0, 0] : glass, panel: null }
      return { back: colour('--bg'), panel: box && !flat ? { x: box.x, y: box.y, w: box.width, gap: innerHeight - box.bottom, round, colour: glass } : null }
    }
    // Matching Windows, it may be the other one by the time Decant next opens.
    const now = face(), other = settings.mode === 'system' ? inOtherTone(face) : now
    const faces: [Face, Face] = tone() === 'light' ? [now, other] : [other, now]
    // Not before the page is on screen: until then, the window shows how it looked last time.
    painted.then(() => api.dressWindow(line, back, faces)).catch(() => {})
    dress(settings.icon, paint()).catch(() => {})
  })
  $effect(save)
  $effect(() => { void tune() })
  void readLayout()
  $effect(() => { if (rec.on) return hush() })
  $effect(keepUp)
  $effect(() => drafts.follow(cut))
  $effect(() => drafts.follow(mix))

  // A page's code is fetched before it's needed, or at worst as it is.
  $effect.pre(() => { void need(app.view) })
  const Page = $derived(app.view === 'pdf' ? undefined : page(app.view))
  // From its first visit on, it stays alive so an open document isn't lost when switching tools.
  let read = $state(false)
  $effect.pre(() => { if (app.view === 'pdf') read = true })
  const Pdf = $derived(read ? page('pdf') : undefined)

  function go(view: View) {
    // A box left open on a page that's no longer shown is invisible but still blocks every click.
    if (view !== app.view) document.querySelectorAll<HTMLDialogElement>('dialog[open]').forEach((d) => d.close(''))
    app.view = view
    if (view !== 'settings') settings.last = view
    setTimeout(() => nav?.querySelector('.here')?.scrollIntoView({ block: 'nearest', inline: 'nearest' }))
  }
  // ---- back and forward: the mouse's side buttons, Alt with an arrow, and the keys some keyboards have for it
  const trail = new Trail<View>()
  $effect(() => trail.visit({ view: app.view, clip: app.view === 'clips' ? library.open : null }))
  function travel(way: 'back' | 'forward') {
    // A question waits for an answer, and the setup and tour have buttons of their own.
    if (opening || guide.now || document.querySelector('dialog[open]')) return
    if (way === 'back' && frame.film) return void fullscreen()
    const to = trail[way]((p) => !p.clip || library.all.some((c) => c.path === p.clip))
    if (!to) return
    document.querySelectorAll<HTMLElement>('[popover]:popover-open').forEach((m) => m.hidePopover())
    if (to.view === 'clips') library.open = to.clip
    if (to.view !== app.view) go(to.view)
  }
  function side(e: MouseEvent) {
    if (e.button !== 3 && e.button !== 4) return
    e.preventDefault()
    // Not in the middle of dragging something with the other button.
    if (e.type === 'mouseup' && !e.buttons) travel(e.button === 3 ? 'back' : 'forward')
  }
  // Which way the sidebar highlight is travelling, and whether it's only a short hop.
  let place = -1
  /** `turn` counts every step taken, one way and back, for the styles in which something rolls along with the highlight. */
  let trip = $state({ up: false, near: false, leap: false, turn: 0 })
  let nav = $state<HTMLElement>()
  $effect.pre(() => {
    const to = app.view === 'settings' ? 999 : untrack(() => shown.indexOf(app.view as Tool))
    if (to !== place) trip = { up: to < place, near: Math.abs(to - place) < 3, leap: place >= 0 && (Math.abs(to - place) > 99 || (to < capture.length) !== (place < capture.length)), turn: untrack(() => trip.turn) + Math.max(-4, Math.min(4, to - place)) }
    place = to
    if (place >= 0) setTimeout(() => knock(trip.up ? -14 : 14)) // jars on the new page are still settling
  })
  // Settings is at the far end, and the keys at the top have another shape. So the highlight doesn't cross from one area to another: it drops in from just beside where it's going.
  $effect(() => {
    if (!trip.leap || still()) return
    const from = `${trip.up !== (flat && lang.rtl) ? 30 : -30}px`
    nav?.animate([{ translate: flat ? from : `0 ${from}`, scale: flat ? '0.7 0.96' : '0.96 0.7', opacity: 0 }, { opacity: 1, offset: 0.3 }, {}],
      { pseudoElement: '::before', duration: 180, easing: getComputedStyle(document.documentElement).getPropertyValue('--settle') })
  })
  let sizing: ReturnType<typeof setTimeout>
  function resized() {
    document.documentElement.toggleAttribute('data-sizing', true)
    clearTimeout(sizing)
    sizing = setTimeout(() => document.documentElement.removeAttribute('data-sizing'), 150)
  }

  /** Files dropped on these could be for anything, so Decant asks. */
  const NOFILES = ['settings', 'download', 'record', 'clips', 'history']
  function take(paths: string[], outside = false) {
    if (!paths.length) return
    opening = false
    if (outside || NOFILES.includes(app.view)) {
      // A PDF on its own is there to be read or edited.
      const alone = paths.length === 1 && !find.files.length && /\.pdf$/i.test(paths[0])
      if (!alone && !guide.now) return search(paths)
      go(alone ? 'pdf' : 'convert')
    }
    // Added to, not replaced: many files opened at once arrive one by one.
    app.incoming = [...app.incoming, ...paths]
  }
  async function takeOpened() {
    for (const { tool, paths } of await api.takeOpened()) {
      // What's on the taskbar's list does what the buttons do.
      if (tool === 'record') { opening = false; tape() }
      else if (tool === 'saveClip') { opening = false; clipsTab(); go('record') }
      else if (tool === 'clips') { opening = false; go('clips') }
      else if (tool === 'recent') { opening = false; for (const p of paths) void (/\.decant$/i.test(p) ? projects.open(p) : api.openFile(p)) }
      else {
        if (tool) { go(tool); opening &&= paths.length > 0 }
        take(paths, !tool)
      }
    }
  }
  /** The newest files and projects, for the taskbar. Nothing once history is off. */
  $effect(() => {
    const all = settings.remember ? [...past.all.slice(0, 40).filter((p) => p.tool !== 'rename').flatMap((p) => p.outputs.slice(0, 1).map((path) => ({ path, at: p.at }))), ...settings.projects] : []
    api.recentFiles([...new Set(all.sort((a, b) => b.at - a.at).map((p) => p.path))].slice(0, 12)).catch(() => {})
  })

  // --- things that can happen by themselves, when switched on in Settings
  $effect(() => { api.keepFromOriginals(settings.photoInfo, settings.keepDates) })
  $effect(keepWatch)
  $effect(() => { api.watchClipboard(settings.clipboard) })
  $effect(() => { api.readTextWith(settings.reader === 'offline').catch(() => {}) })
  $effect(near.keepUp)
  function copied(link: string) {
    if (app.view === 'download' && document.hasFocus()) return // they're already here to paste it
    say('Video link found on the clipboard.', false, { label: 'Download', go: () => { go('download'); app.link = link } })
    getCurrentWindow().requestUserAttention(UserAttentionType.Informational).catch(() => {})
  }
  // Nothing may fail silently: a button that seems to do nothing is worse than a message.
  addEventListener('unhandledrejection', (e) => say(typeof e.reason === 'string' ? e.reason : `Unexpected error in Decant: ${e.reason?.message ?? e.reason}`, true))

  // --- files held over the window
  const doing = $derived(({ compress: 'Drop to compress', video: 'Drop to edit', sound: 'Drop to edit', photo: 'Drop to edit', pdf: 'Drop to open', clean: 'Drop to check for metadata', rename: 'Drop to rename', convert: 'Drop to convert' } as Record<string, string>)[app.view] ?? 'Drop to choose a tool')
  let aim = $state<Tool | null>(null)
  let dwell: ReturnType<typeof setTimeout>
  const under = (x: number, y: number) => (document.elementFromPoint(x, y)?.closest<HTMLElement>('[data-tool]')?.dataset.tool as Tool | undefined) ?? null
  /** Resting on a tool in the sidebar opens it, so files can go to any tool without starting over. */
  function point(p: { x: number; y: number }) {
    app.pointer = { x: p.x / devicePixelRatio, y: p.y / devicePixelRatio }
    const t = under(app.pointer.x, app.pointer.y)
    if (t === aim) return
    aim = t
    clearTimeout(dwell)
    if (t && t !== app.view) dwell = setTimeout(() => go(t), 280)
  }

  // The window carries the jars, so moving it makes them slosh.
  let sat: number | null = null
  let stop: ReturnType<typeof setTimeout>
  function carried({ payload: { x } }: { payload: { x: number } }) {
    if (sat !== null && Math.abs(x - sat) < 400) knock((x - sat) / devicePixelRatio)
    sat = x
    clearTimeout(stop)
    stop = setTimeout(() => (sat = null), 200)
  }
  // Light follows the mouse across the glass.
  function shine(e: PointerEvent) {
    if (still()) return
    const r = nav!.getBoundingClientRect()
    nav!.style.setProperty('--mx', `${e.clientX - r.left}px`)
    nav!.style.setProperty('--my', `${e.clientY - r.top + nav!.scrollTop}px`)
  }
  let askStop = $state<Ask>()
  let askTray = $state<Ask>()
  let quitting = false
  const running = $derived(queue.jobs.filter((j) => j.busy).length)

  onMount(() => {
    follow()
    setTimeout(rest, 800)
    // Closing would stop the recorder, which may not be what's wanted.
    beforeClosing(async () => {
      if (quitting || (!rec.on && rec.clips === null)) { quitting = false; return true }
      const a = await askTray!.ask()
      if (a === 'keep') api.hideWindow()
      return a === 'ok'
    })
    listen('quit', async () => {
      quitting = true
      // Only comes up if there's something to ask about.
      if (running || app.unsaved) await api.showWindow()
      close()
    })
    beforeClosing(() => { drafts.flush(); return true })
    beforeClosing(async () => { await past.saved(); return true })
    beforeClosing(async () => !running || (await askStop!.ask()) === 'ok')
    getCurrentWindow().onMoved(carried)
    listen<string>('copied-link', (e) => copied(e.payload))
    listen<[string, string]>('watched-file', (e) => arrived(e.payload))
    listen<string[]>('watch-gone', (e) => missing(e.payload))
    if (settings.checkUpdates) setTimeout(() => check().catch(() => {}), 3000)
    listen('open-files', takeOpened).then(takeOpened)
    getCurrentWebview().onDragDropEvent(({ payload: p }) => {
      if (app.carrying) return
      // Dragging a tab or some text out of the page isn't dragging files in.
      if (p.type === 'enter') { app.dragging = p.paths.length > 0; point(p.position) }
      else if (p.type === 'over') point(p.position)
      else {
        app.dragging = false
        clearTimeout(dwell)
        aim = null
        if (p.type !== 'drop' || !p.paths.length) return
        const t = under(p.position.x / devicePixelRatio, p.position.y / devicePixelRatio)
        if (t) go(t)
        take(p.paths)
        knock(30)
      }
    })
  })

  /** Files copied in Explorer go straight into the list. On Download, it's the link that's wanted. */
  async function paste() {
    const files = await api.copiedFiles()
    if (files.length) return take(files)
    const text = (await navigator.clipboard.readText().catch(() => '')).trim()
    if (/^https?:\/\/\S+$/.test(text)) { go('download'); app.link = text }
    else say('Nothing to paste. Copy files or a link first.')
  }
  async function browse() {
    if (NOFILES.includes(app.view)) go('convert')
    await need(app.view)
    await tick()
    setTimeout(() => document.querySelector<HTMLButtonElement>(`${app.view === 'pdf' ? '.keep' : 'main > section'} .drop button`)?.click())
  }
  /** The two shortcuts that can be changed. Once something is running, the engine hears them in any app, this one included. */
  function ours(e: KeyboardEvent) {
    if (e.repeat || rec.on || rec.clips !== null || document.querySelector('dialog[open]')) return false
    const name = nameOf(e), { record, save } = settings.keys
    if ((name !== record && name !== save) || (shared(name) && (e.target as Element).closest('input, textarea, [contenteditable]'))) return false
    if (name === record) tape(); else { clipsTab(); go('record') }
    return true
  }
  function keys(e: KeyboardEvent) {
    if (e.key === 'F11') { e.preventDefault(); if (!e.repeat) fullscreen(); return }
    if (ours(e)) { e.preventDefault(); return }
    if (['F3', 'F5', 'F7'].includes(e.key)) { e.preventDefault(); return } // the browser's own: F5 would reload the page and lose the list
    const arrows = e.altKey && !e.ctrlKey && !e.shiftKey, [left, right] = lang.rtl ? ['forward', 'back'] as const : ['back', 'forward'] as const
    const way = { BrowserBack: 'back', BrowserForward: 'forward', ...(arrows && { ArrowLeft: left, ArrowRight: right }) }[e.key] as 'back' | 'forward' | undefined
    // In the timeline, Alt with an arrow moves the selected clip.
    if (way) { if (!e.defaultPrevented) { e.preventDefault(); travel(way) } return }
    if (!e.ctrlKey || e.altKey) return
    const typing = (e.target as Element).closest('input, textarea, [contenteditable]')
    const k = letter(e)
    if (k === 'k') {
      e.preventDefault()
      if (find.open) find.open = false
      else if (!guide.now && !document.querySelector('dialog[open]')) search()
      return
    }
    // A password is often pasted.
    if (document.querySelector('dialog[open]')) { if (!typing || !['c', 'v', 'x', 'a', 'z', 'y'].includes(k)) e.preventDefault(); return }
    if (e.key === 'Tab') {
      // From Settings, which comes last, forwards is the first tool and back is the last one.
      const at = shown.indexOf(app.view as Tool), by = e.shiftKey ? -1 : 1
      go(shown.at(at < 0 ? (by > 0 ? 0 : -1) : (at + by) % shown.length)!)
      e.preventDefault()
    }
    // 0 is the tenth key. In an open PDF it puts the zoom back, as it does everywhere else.
    const n = e.key === '0' && !(app.view === 'pdf' && document.querySelector('.editor')) ? 10 : Number(e.key)
    if (/^\d$/.test(e.key) && n >= 1 && n <= shown.length) { go(shown[n - 1]); e.preventDefault() }
    if (e.key === ',') { go('settings'); e.preventDefault() }
    if (k === 'o') { browse(); e.preventDefault() }
    if (k === 'v' && !typing && (app.view !== 'pdf' || !document.querySelector('.editor'))) { paste(); e.preventDefault() }
    // These are browser shortcuts that make no sense in an app.
    if (['r', 'p', 'f', 'g', 'j', 'u'].includes(k)) e.preventDefault()
  }
</script>

<svelte:window bind:innerWidth={wide} onfocus={() => { away = false; weigh() }} onblur={() => (away = true)} onmousedowncapture={side} onmouseupcapture={side} onkeydown={keys} onresize={resized} oncontextmenu={(e) => { if (!own(e.target as Element)) e.preventDefault() }} />

{#snippet key(tool: Tool, size: number)}
  {const Icon = $derived(TOOL[tool])}
  {const busy = $derived(queue.of(tool).filter((j) => j.busy).length)}
  <button data-tool={tool} class={{ here: app.view === tool, aim: aim === tool && app.view !== tool }} aria-current={app.view === tool ? 'page' : undefined} title={slim || flat ? t(NAMES[tool]) : undefined} aria-label={t(NAMES[tool])} onpointerenter={() => need(tool)} onfocus={() => need(tool)} onclick={() => go(tool)}>
    <Icon {size} strokeWidth={1.9} /><span>{t(NAMES[tool])}</span>
    {#if tool === 'record' && (rec.on || rec.clips !== null)}<b class={{ live: rec.on }} title={rec.on ? 'Recording' : 'Instant replay is on'}></b>{/if}
    {#if busy}<i class="num" aria-label="{busy} in progress">{busy}</i>{/if}
  </button>
{/snippet}

{#if Back}<div class="behind" aria-hidden="true"><Back /></div>{/if}
<div class={['frame', { slim, tight, up: trip.up, beside: trip.near, leap: trip.leap }]}>
  <nav class="glide fill" aria-label="Tools" inert={watching} data-tauri-drag-region style:--turn={trip.turn} bind:this={nav} onpointermove={shine} onpointerleave={() => nav!.style.removeProperty('--mx')}>
    {#if Front}<div class="trim" aria-hidden="true"><Front /></div>{/if}
    <div class="brand" data-tauri-drag-region="deep"><Logo level={queue.overall ?? 0.5} working={queue.overall !== null} {slim} />
      <button class="seek" data-tauri-drag-region="false" title="Search everything (Ctrl+K)" aria-label="Search everything" onclick={() => search()}><Search size={18} strokeWidth={2.1} /></button></div>
    <section class="studio" aria-label="Clips and recording">
      {#if capture.length}<div class="tray">{#each capture as tool (tool)}{@render key(tool, 23)}{/each}</div>{/if}
      <Keys slim={slim || tight} part="anywhere" />
    </section>
    {#if files.length}<div class="tray files" role="group" aria-label="Files"><div class="scroll" {@attach (el) => { void [groups, slim, tight, flat, settings.text]; return fades(el) }}>
      {#each groups as g (g.name)}<div class="group" role="group" aria-label={g.name ? t(g.name) : undefined}>{#if g.name}<small class="head" aria-hidden="true">{t(g.name)}</small>{/if}{#each g.tools as tool (tool)}{@render key(tool, 19)}{/each}</div>{/each}
    </div></div>{/if}
    {#if !flat}<Keys {slim} part="here" />{/if}
    <div class="tray end">
    {#if update.version}
      <button class="new" disabled={update.state === 'getting'} title="Decant {update.version} is available" aria-label={update.state === 'ready' ? 'Restart to update' : `Update to ${update.version}`} onclick={next}>
        <ArrowUpCircle size={19} strokeWidth={1.9} /><span class="num">{update.state === 'found' ? `Update to ${update.version}` : update.state === 'getting' ? `Downloading ${Math.round(update.progress * 100)}%` : 'Restart to update'}</span>
      </button>
    {/if}
    {#if near.on}
      <button class="new" title="Devices nearby can send files here" aria-label="Receiving is on" onclick={() => { sift.tab = 'auto'; sift.typed = ''; go('settings') }}><Smartphone size={19} strokeWidth={1.9} /><span>Receiving is on</span></button>
    {/if}
    <div class="last">
      <button class={{ here: app.view === 'settings' }} aria-current={app.view === 'settings' ? 'page' : undefined} title={slim || flat ? 'Settings' : undefined} aria-label="Settings" onpointerenter={() => need('settings')} onfocus={() => need('settings')} onclick={() => go('settings')}>
        <Settings2 size={19} strokeWidth={1.9} /><span>Settings</span>
      </button>
      <button class="help" popovertarget="shortcuts" title="Keyboard shortcuts" aria-label="Keyboard shortcuts"><strong>?</strong></button>
    </div>
    </div>
  </nav>
  <main>
    {#if Page}<Page />{/if}
    {#if Pdf}<div class="keep" hidden={app.view !== 'pdf'}><Pdf /></div>{/if}
    {#if app.dragging && !(app.view === 'video' && !cut.empty) && !(app.view === 'sound' && !mix.empty)}<Flood text={t(doing)!} />{/if}
    <!-- Over an enlarged clip, it shows them itself. -->
    {#if !watching}<Toasts />{/if}
  </main>
</div>

<p class="heard" role="status">{app.news}</p>
<Shortcuts id="shortcuts" />
<WindowKeys hidden={opening} />
<ContextMenu />
<Find {browse} {paste} />
{#if opening}<Splash done={() => { opening = false; welcome() }} />{/if}
{#if guide.now === 'setup'}{#await import('./lib/Setup.svelte') then { default: Setup }}<Setup icons={TOOL} done={(tour) => { settings.met = true; if (tour || (app.view !== 'settings' && !shown.includes(app.view))) go(tour ? (files[0] ?? shown[0]) : shown[0]); guide.now = tour ? 'tour' : null }} />{/await}
{:else if guide.now === 'tour'}{#await import('./lib/Tour.svelte') then { default: Tour }}<Tour done={() => (guide.now = null)} />{/await}{/if}

<SendTo />
<Incoming />

<Ask bind:this={askStop} title="Close Decant?" ok="Close anyway" danger>
  <p>{running === 1 ? '1 file isn’t finished. If you close now, it won’t be saved. Your original files aren’t affected.' : `${running} files aren’t finished. If you close now, they won’t be saved. Your original files aren’t affected.`}</p>
</Ask>

<Ask bind:this={askTray} title={rec.on ? 'Decant is still recording' : 'Instant replay is on'} ok="Close anyway">
  <p>{rec.on ? 'Closing stops the recording and saves it. Or keep Decant running in the system tray.' : 'Closing turns off instant replay. Or keep Decant running in the system tray.'}</p>
  {#snippet extra(close)}<button type="button" class="btn" onclick={() => close('keep')}>Keep running</button>{/snippet}
</Ask>

<style>
  .frame { height: 100%; display: grid; grid-template-columns: calc(16em + 20px) 1fr; }
  .slim { grid-template-columns: calc(4.6em + 20px) 1fr; }
  /* A solid vessel of coloured glass, lit from the top left. Nothing scrolls behind it, so there's nothing to blur. */
  nav {
    --lip: oklch(0.95 0.04 var(--h) / 0.17); --deep: oklch(0.08 0.03 var(--h) / 0.65);
    margin: 10px; border-radius: calc(var(--round) + 0.75em); color: var(--on-glass); padding: 1em 0.75em;
    background: radial-gradient(22em 15em at 10% -5%, var(--lit), transparent 75%), radial-gradient(16em 12em at 95% 105%, oklch(from var(--lit) calc(l - 0.05) c h), transparent 75%), var(--glass);
    box-shadow: inset 1px 1px 0.5px -0.2px oklch(0.95 0.04 var(--h) / 0.55), inset -1px -1px 1px -0.3px oklch(0.95 0.04 var(--h) / 0.2), 0 0 0 1px #0003, 0 2px 5px #0002, 0 8px 22px oklch(0.2 0.03 var(--h) / 0.18);
    display: flex; flex-direction: column; gap: 3px; min-height: 0; overflow: auto; }
  .brand { flex: none; display: flex; align-items: center; padding: 0.55em 0.7em 1.5em; }
  nav .seek { --push: 0px; flex: none; margin-inline-start: auto; width: 2.5em; height: 2.5em; min-height: 0; padding: 0; justify-content: center; border-radius: calc(var(--round) + 2px); color: var(--on-glass); }
  .slim .brand { flex-direction: column; gap: 0.7em; } nav.glide .seek { z-index: 1; }
  /* Light that follows the mouse, as if the glass were turned towards it. */
  nav::after { content: ''; position: absolute; inset: 0; z-index: 3; pointer-events: none; background: radial-gradient(10em 10em at var(--mx, -20em) var(--my, 0), oklch(0.97 0.05 var(--h2) / 0.13), transparent); }
  :global(:is([data-solid], [data-lite])) nav::after { display: none; }
  /* Slots cut into the glass. The tools sit in them like the keys of an old tape deck: one stays down, the rest are up. */
  .tray { flex: 0 1 auto; min-height: 0; display: flex; flex-direction: column; gap: 4px; margin: 0 -5px; padding: 4px 4px 6px; border-radius: calc(var(--round) + 4px); background: oklch(0.08 0.03 var(--h) / 0.3); box-shadow: inset 0 2px 5px oklch(0.08 0.03 var(--h) / 0.55), 0 1px 0 var(--lip); }
  nav button {
    display: flex; align-items: center; gap: 0.75em; flex: 0 1 2.75em; min-height: 1.6em; padding: 0 0.85em; border: 0; border-radius: var(--round);
    background: var(--key); color: var(--on-glass-soft); font-weight: 500; text-align: start;
    box-shadow: inset 0 1px 0 var(--lip), 0 2px 0 var(--deep); transition: background-color 0.14s, color 0.1s, box-shadow 0.14s;
  }
  /* Clips and recording: used the most, so they're first, larger, and lit in the accent colour. */
  .studio { flex: none; margin: 0 -5px 0.75em; padding: 4px 4px 0; border-radius: calc(var(--round) + 4px); background: color-mix(in oklch, var(--pour) 15%, transparent); box-shadow: inset 0 0 0 1.5px color-mix(in oklch, var(--pour) 52%, transparent), inset 0 8px 16px -10px var(--pour); }
  .studio .tray { flex-direction: row; margin: 0; padding: 0; background: none; box-shadow: none; gap: 5px; }
  .studio .tray button { position: relative; flex: 1 1 0; flex-direction: column; justify-content: center; gap: 0.3em; min-width: 0; min-height: 4.5em; padding: 0.2em 0.3em 0; font-weight: 600; color: var(--on-glass); }
  .studio .tray button.here { color: var(--on-pour); }
  .studio .tray span { max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: normal; text-align: center; line-height: 1.15; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; }
  .studio b, .studio i { position: absolute; top: 7px; inset-inline-end: 7px; margin: 0; }
  nav button > :global(*) { translate: 0 var(--push, 0px); transition: translate 0.2s var(--spring); }
  /* Pressed into the glass: shaded under the top edge, with light catching the bottom one. */
  nav button:hover {
    --push: 1px; background: oklch(from var(--glass) calc(l - 0.045) c h); color: var(--on-glass);
    box-shadow: inset 0 2px 4px var(--deep), 0 1px 0 var(--lip);
  }
  nav button:active, nav button.aim { --push: 2.5px; background: oklch(from var(--glass) calc(l - 0.09) c h); box-shadow: inset 0 4px 7px var(--deep), inset 0 0 0 1px var(--deep), 0 1px 0 var(--lip); }
  nav button:active, nav button:active > :global(*) { transition-duration: 0.04s; }
  nav button.here { --push: 1px; background: none; box-shadow: none; color: var(--on-pour); font-weight: 600; transition: color 0.08s 0.04s; }
  nav button.here:active { --push: 2px; }
  /* Its leading edge sets off first, so it stretches like a drop of liquid and then gathers itself. */
  nav::before {
    position-visibility: anchors-visible;
    inset: anchor(top) anchor(right) anchor(bottom) anchor(left); width: auto; height: auto; border-radius: var(--round);
    transition: 0.2s var(--settle); transition-property: top, bottom, left, right; transition-duration: 0.23s, 0.17s, 0.2s, 0.2s;
  }
  .up nav::before { transition-duration: 0.17s, 0.23s, 0.2s, 0.2s; }
  .beside nav::before { transition-timing-function: var(--spring); }
  .leap nav::before { transition: none; }
  .frame { --from: 1; } .up { --from: -1; }
  :global([data-tone='oled']) nav { background: #000; box-shadow: inset 0 0 0 1px oklch(from var(--glass) 0.42 calc(c * 2) h); }
  :global([data-solid]) nav { background: var(--glass); box-shadow: inset 0 0 0 1px var(--nav-line); }
  :global([data-solid][data-tone='oled']) nav { background: #000; }
  nav button:focus-visible { outline-color: var(--on-glass); }
  nav .new { outline: 1px solid var(--pour); outline-offset: -1px; color: var(--on-glass); }
  nav i { margin-inline-start: auto; min-width: 1.6em; padding: 0 0.4em; border-radius: 1em; background: color-mix(in oklch, currentColor 18%, transparent); font-style: normal; font-size: 0.86em; text-align: center; }
  nav b { margin-inline-start: auto; width: 9px; height: 9px; border-radius: 50%; background: currentColor; } nav b + i { margin-inline-start: 0; }
  nav b.live { background: #ff5247; box-shadow: 0 0 0 2px #fff8; animation: beat 1.6s ease-in-out infinite; } @keyframes beat { 50% { opacity: 0.4; } }
  .slim nav b { position: absolute; top: 6px; inset-inline-end: 6px; }
  /* A dozen tools have to fit in the smallest window. */
  @media (max-height: 760px) { .studio { margin-bottom: 0.5em; } .studio .tray button { flex-direction: row; gap: 0.35em; min-height: 2.7em; padding: 0 0.2em; font-size: 0.93em; } .studio .tray button :global(svg) { width: 16px; height: 16px; } nav { padding-block: 0.6em; } .brand { padding-block: 0.3em 0.9em; } }
  /* A short window can't fit every tool, so these scroll rather than slide under Settings. */
  .scroll { min-height: 0; display: flex; flex-direction: column; gap: inherit; margin: -4px -4px -6px; padding: 4px 4px 6px; overflow: hidden auto; overscroll-behavior: contain; scroll-padding-block: 1.8em; }
  /* Where there's more, that end fades out. The bar to scroll with is there once the mouse or the keyboard is, in the room beside the keys.
     It's only what's in the slot that fades: a fade on the slot itself would put it in front of the highlight. */
  .scroll:global(.long) { --up: 0px; --down: 0px; padding-inline-end: 0; mask-image: linear-gradient(#0000, #000 var(--up) calc(100% - var(--down)), #0000); } .scroll:global(.above) { --up: 2em; } .scroll:global(.below) { --down: 2em; }
  .scroll::-webkit-scrollbar { width: 4px; } .scroll::-webkit-scrollbar-thumb { border: 0; border-radius: 4px; background: transparent; }
  .scroll:is(:hover, :focus-within)::-webkit-scrollbar-thumb { background: color-mix(in oklch, var(--on-glass) 42%, transparent); }
  .group { display: contents; }
  .head { flex: none; padding: 0.35em 0.95em 0; font-size: 0.79em; font-weight: 600; line-height: 1.35; color: var(--on-glass-soft); } .group + .group .head { padding-top: 0.55em; }
  .tray.end { flex: none; } .tray.end button { flex: none; min-height: 2.3em; }
  .last { display: flex; gap: 4px; } .last button:first-child { flex: 1; min-width: 0; } .last .help { width: 2.6em; padding: 0; justify-content: center; } .help strong { font-weight: 700; font-size: 1.08em; }
  .heard { position: fixed; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .slim nav { align-items: center; overflow-x: hidden; } .slim .tray { padding-inline: 4px; }
  .slim .brand { padding-inline: 0; } .slim .studio { margin-inline: 0; } .slim .studio .tray { flex-direction: column; } .slim .studio .tray button { flex: none; min-height: 2.9em; padding: 0; }
  .slim nav button { position: relative; justify-content: center; width: 3.1em; padding: 0; }
  .slim nav span, .slim .studio .tray span { display: none; }
  .slim nav i { position: absolute; top: 2px; inset-inline-end: 0; }
  .slim .group .head { align-self: center; width: 1.7em; height: 1px; margin: 3px 0 2px; padding: 0; background: color-mix(in oklch, var(--on-glass-soft) 45%, transparent); font-size: 1em; text-indent: -99em; overflow: hidden; } .slim .group:first-child .head.head { display: none; }
  .slim .last { flex-direction: column; } .slim .last button:first-child { flex: none; } .slim .last .help { width: 3.1em; min-height: 1.9em; }
  @media (height < 560px) { .slim .last .help { display: none; } }
  main { min-width: 0; min-height: 0; position: relative; overflow: clip; container: page / inline-size; }
  .keep { height: 100%; }
  /* A style's scenery, behind everything. It never takes a click, and nothing in it is ever needed. */
  .behind { position: fixed; z-index: -1; inset: 0; overflow: clip; contain: strict; pointer-events: none; }
  .trim { position: absolute; inset: 0; z-index: -1; pointer-events: none; }
  :global([data-idle]) :is(.behind, .trim) :global(*), :global([data-idle]) :is(.behind, .trim) :global(:is(::before, ::after)) { animation-play-state: paused !important; }
</style>
