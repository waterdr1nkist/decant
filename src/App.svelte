<script lang="ts">
  import { FileText, Download, Minimize2, ArrowUpCircle, Repeat, Scissors, Settings2, X } from '@lucide/svelte'
  import { listen } from '@tauri-apps/api/event'
  import { getCurrentWebview } from '@tauri-apps/api/webview'
  import { getCurrentWindow, UserAttentionType } from '@tauri-apps/api/window'
  import { onMount, untrack } from 'svelte'
  import logo from './assets/logo.svg'
  import { api } from './lib/api'
  import { app, Job, queue, loaded, say } from './lib/app.svelte'
  import { applyLook, compressWith, save, settings, type Tool } from './lib/settings.svelte'
  import { check, next, update } from './lib/updates.svelte'
  import Compress from './pages/Compress.svelte'
  import Convert from './pages/Convert.svelte'
  import DownloadPage from './pages/Download.svelte'
  import Pdf from './pages/Pdf.svelte'
  import Settings from './pages/Settings.svelte'
  import Video from './pages/Video.svelte'

  const TOOL = {
    convert: { name: 'Convert', icon: Repeat },
    download: { name: 'Download', icon: Download },
    compress: { name: 'Compress', icon: Minimize2 },
    video: { name: 'Edit video', icon: Scissors },
    pdf: { name: 'Edit PDF', icon: FileText },
  }
  const shown = $derived(settings.order.filter((t) => !settings.hidden.includes(t)))
  const dark = matchMedia('(prefers-color-scheme: dark)')
  let systemDark = $state(dark.matches)
  dark.onchange = () => (systemDark = dark.matches)
  // Windows' transparency effects switched off, or a contrast theme in use.
  const plain = matchMedia('(prefers-reduced-transparency: reduce), (prefers-contrast: more), (forced-colors: active)')
  let systemSolid = $state(plain.matches)
  const forced = matchMedia('(forced-colors: active)')
  let contrast = $state(forced.matches)
  forced.onchange = () => (contrast = forced.matches)
  /** Any CSS colour as three numbers, for the native title bar. */
  const dab = new OffscreenCanvas(1, 1).getContext('2d', { willReadFrequently: true })!
  function rgb(colour: string) { dab.fillStyle = colour; dab.fillRect(0, 0, 1, 1); return [...dab.getImageData(0, 0, 1, 1).data.slice(0, 3)] }
  plain.onchange = () => (systemSolid = plain.matches)
  const calm = matchMedia('(prefers-reduced-motion: reduce)')
  let systemStill = $state(calm.matches)
  calm.onchange = () => (systemStill = calm.matches)

  $effect(() => {
    applyLook(systemDark, systemSolid, systemStill)
    // Keeps the native title bar in step with the app's own light or dark choice.
    getCurrentWindow().setTheme(settings.mode === 'system' ? null : settings.mode === 'light' ? 'light' : 'dark').catch(() => {})
    const look = getComputedStyle(document.body)
    api.titleColour(contrast ? null : rgb(look.backgroundColor), contrast ? null : rgb(look.color)).catch(() => {})
  })
  $effect(save)

  function go(view: Tool | 'settings') {
    // A box left open on a page that's no longer shown is invisible but still blocks every click.
    if (view !== app.view) document.querySelectorAll<HTMLDialogElement>('dialog[open]').forEach((d) => d.close(''))
    app.view = view
    if (view !== 'settings') settings.last = view
  }
  // Which way the sidebar highlight is travelling, and whether it's only a short hop.
  let place = -1
  let trip = $state({ up: false, near: false, leap: false })
  let nav = $state<HTMLElement>()
  $effect.pre(() => {
    const to = app.view === 'settings' ? 99 : untrack(() => shown.indexOf(app.view as Tool))
    if (to !== place) trip = { up: to < place, near: Math.abs(to - place) < 3, leap: place >= 0 && Math.abs(to - place) > 9 }
    place = to
  })
  // Settings is at the far end, so the highlight doesn't cross all that empty space. It drops in from just beside where it's going.
  $effect(() => {
    if (!trip.leap || document.documentElement.hasAttribute('data-still')) return
    nav?.animate([{ translate: `0 ${trip.up ? 30 : -30}px`, scale: '0.96 0.7', opacity: 0 }, { opacity: 1, offset: 0.3 }, {}],
      { pseudoElement: '::before', duration: 180, easing: getComputedStyle(document.documentElement).getPropertyValue('--settle') })
  })
  let sizing: ReturnType<typeof setTimeout>
  function resized() {
    document.documentElement.toggleAttribute('data-sizing', true)
    clearTimeout(sizing)
    sizing = setTimeout(() => document.documentElement.removeAttribute('data-sizing'), 150)
  }

  const first = settings.start === 'last' ? settings.last : settings.start
  app.view = settings.hidden.includes(first) ? (settings.order.find((t) => !settings.hidden.includes(t)) ?? 'convert') : first

  function take(paths: string[]) {
    if (!paths.length) return
    if (app.view === 'settings' || app.view === 'download') go(paths.every((p) => /\.pdf$/i.test(p)) ? 'pdf' : 'convert')
    // Added to, not replaced: many files opened at once arrive one by one.
    app.incoming = [...app.incoming, ...paths]
  }
  async function takeOpened() {
    for (const { tool, paths } of await api.takeOpened()) {
      if (tool && paths.length) go(tool)
      take(paths)
    }
  }

  // --- things that can happen by themselves, when switched on in Settings
  $effect(() => { api.watchFolder(settings.watch.on ? settings.watch.dir : null) })
  $effect(() => { api.watchClipboard(settings.clipboard) })
  function copied(link: string) {
    if (app.view === 'download' && document.hasFocus()) return // they're already here to paste it
    say('You copied a video link.', false, { label: 'Download it', go: () => { go('download'); app.link = link } })
    getCurrentWindow().requestUserAttention(UserAttentionType.Informational).catch(() => {})
  }
  async function arrived(path: string) {
    const { dir, then } = settings.watch
    const [[f]] = await Promise.all([api.inspect([path]), loaded])
    if (!f || !dir) return
    const out = `${dir}\\Decant`
    const p = settings.presets.find((p) => `preset:${p.name}` === then)
    if (p && f.kind && app.about?.shrinkable.includes(f.name.split('.').pop()!.toLowerCase())) {
      const job = new Job('compress', f.name, { path, size: f.size, kind: f.kind })
      queue.add(job)
      queue.start(job, { kind: 'compress', src: path, options: compressWith(p, settings.compress.gpu && !!app.about?.gpu) }, out)
    } else if (!p && f.targets.includes(then)) {
      const job = new Job('convert', f.name, { path, size: f.size, kind: f.kind!, targets: f.targets })
      job.target = then
      queue.add(job)
      queue.start(job, { kind: 'convert', src: path, target: then, quality: settings.imageQuality, model: settings.speech }, out)
    }
  }

  // Nothing may fail silently: a button that seems to do nothing is worse than a message.
  addEventListener('unhandledrejection', (e) => say(`That didn't work. ${e.reason?.message ?? e.reason}`, true))

  onMount(() => {
    getCurrentWindow().show()
    listen<string>('copied-link', (e) => copied(e.payload))
    listen<string>('watched-file', (e) => arrived(e.payload))
    if (settings.checkUpdates) setTimeout(() => check().catch(() => {}), 3000)
    listen('open-files', takeOpened).then(takeOpened)
    getCurrentWebview().onDragDropEvent(({ payload: p }) => {
      if (p.type === 'enter' || p.type === 'over') app.dragging = app.view !== 'settings' && app.view !== 'download'
      else {
        app.dragging = false
        if (p.type === 'drop') take(p.paths)
      }
    })
  })

  function keys(e: KeyboardEvent) {
    if (!e.ctrlKey || e.altKey) return
    if (document.querySelector('dialog[open]')) { e.preventDefault(); return }
    const n = Number(e.key)
    if (n >= 1 && n <= shown.length) { go(shown[n - 1]); e.preventDefault() }
    if (e.key === ',') { go('settings'); e.preventDefault() }
    // These are browser shortcuts that make no sense in an app.
    if (['r', 'p', 'f', 'g', 'j', 'u'].includes(e.key.toLowerCase())) e.preventDefault()
  }
</script>

<svelte:window onkeydown={keys} onresize={resized} oncontextmenu={(e) => { if (!(e.target as Element).closest('input, textarea')) e.preventDefault() }} />

<div class={['frame', { slim: settings.slim, ...trip }]}>
  <nav class="glide fill" aria-label="Tools" bind:this={nav}>
    <div class="brand"><img src={logo} alt="" width="30" height="30" /><span>Decant</span></div>
    <div class="tray">
    {#each shown as t (t)}
      {const T = $derived(TOOL[t])}
      {const busy = $derived(queue.of(t).filter((j) => j.busy).length)}
      <button class={{ here: app.view === t }} aria-current={app.view === t ? 'page' : undefined} title={settings.slim ? T.name : undefined} aria-label={T.name} onclick={() => go(t)}>
        <T.icon size={19} strokeWidth={1.9} /><span>{T.name}</span>
        {#if busy}<i class="num" aria-label="{busy} running">{busy}</i>{/if}
      </button>
    {/each}
    </div>
    <div class="tray end">
    {#if update.version}
      <button class="new" disabled={update.state === 'getting'} title="Decant {update.version} is out" aria-label={update.state === 'ready' ? 'Restart to update' : `Update to ${update.version}`} onclick={next}>
        <ArrowUpCircle size={19} strokeWidth={1.9} /><span class="num">{update.state === 'found' ? `Update to ${update.version}` : update.state === 'getting' ? `Getting it, ${Math.round(update.progress * 100)}%` : 'Restart to update'}</span>
      </button>
    {/if}
    <button class={[{ here: app.view === 'settings' }]} title={settings.slim ? 'Settings' : undefined} aria-label="Settings" onclick={() => go('settings')}>
      <Settings2 size={19} strokeWidth={1.9} /><span>Settings</span>
    </button>
    </div>
  </nav>
  <main>
    {#if app.view === 'convert'}<Convert />
    {:else if app.view === 'download'}<DownloadPage />
    {:else if app.view === 'compress'}<Compress />
    {:else if app.view === 'video'}<Video />
    {:else if app.view === 'settings'}<Settings />{/if}
    <!-- Stays alive so an open document isn't lost when switching tools. -->
    <div class="keep" hidden={app.view !== 'pdf'}><Pdf /></div>
  </main>
</div>

{#if app.toast}
  <div class={['toast lg-thick', { bad: app.toast.bad }]} role={app.toast.bad ? 'alert' : 'status'}>
    <span>{app.toast.text}</span>
    {#if app.toast.action}<button class="do" onclick={() => { const a = app.toast!.action!; app.toast = null; a.go() }}>{app.toast.action.label}</button>{/if}
    <button aria-label="Dismiss" onclick={() => (app.toast = null)}><X size={16} /></button>
  </div>
{/if}

<style>
  .frame { height: 100%; display: grid; grid-template-columns: calc(15em + 20px) 1fr; }
  .slim { grid-template-columns: calc(4.6em + 20px) 1fr; }
  /* A solid vessel of coloured glass, lit from the top left. Nothing scrolls behind it, so there's nothing to blur. */
  nav {
    /* The light coming through, in the theme's second hue. */
    --lit: oklch(from var(--glass) calc(l + 0.15) calc(c * 1.35) var(--h2));
    --lip: oklch(0.95 0.04 var(--h) / 0.17); --deep: oklch(0.08 0.03 var(--h) / 0.65);
    margin: 10px; border-radius: calc(var(--round) + 0.75em); color: var(--on-glass); padding: 1em 0.75em;
    background: radial-gradient(22em 15em at 10% -5%, var(--lit), transparent 75%), radial-gradient(16em 12em at 95% 105%, oklch(from var(--lit) calc(l - 0.05) c h), transparent 75%), var(--glass);
    box-shadow: inset 1px 1px 0.5px -0.2px oklch(0.95 0.04 var(--h) / 0.55), inset -1px -1px 1px -0.3px oklch(0.95 0.04 var(--h) / 0.2), 0 0 0 1px #0003, 0 2px 5px #0002, 0 8px 22px oklch(0.2 0.03 var(--h) / 0.18);
    display: flex; flex-direction: column; gap: 3px; min-height: 0; overflow: auto; }
  .brand { display: flex; align-items: center; gap: 0.65em; padding: 0.2em 0.6em 1.3em; font: 700 1.45em/1 var(--display); letter-spacing: -0.03em; }
  .brand { text-shadow: 0 -1px 0 oklch(0.08 0.03 var(--h) / 0.7); }
  .brand img { border-radius: 8px; box-shadow: 0 -1px 1px oklch(0.08 0.03 var(--h) / 0.7), 0 1px 0 var(--lip); }
  /* Slots cut into the glass. The tools sit in them like the keys of an old tape deck: one stays down, the rest are up. */
  .tray { display: flex; flex-direction: column; gap: 4px; margin: 0 -5px; padding: 4px 4px 6px; border-radius: calc(var(--round) + 4px); background: oklch(0.08 0.03 var(--h) / 0.3); box-shadow: inset 0 2px 5px oklch(0.08 0.03 var(--h) / 0.55), 0 1px 0 var(--lip); }
  .end { margin-top: auto; }
  nav button {
    display: flex; align-items: center; gap: 0.75em; min-height: 2.75em; padding: 0 0.85em; border: 0; border-radius: var(--round);
    background: oklch(from var(--glass) calc(l + 0.035) c h); color: var(--on-glass-soft); font-weight: 500; text-align: left;
    box-shadow: inset 0 1px 0 var(--lip), 0 2px 0 var(--deep); transition: background-color 0.14s, color 0.1s, box-shadow 0.14s;
  }
  nav button > :global(*) { translate: 0 var(--push, 0px); transition: translate 0.2s var(--spring); }
  /* Pressed into the glass: shaded under the top edge, with light catching the bottom one. */
  nav button:hover {
    --push: 1px; background: oklch(from var(--glass) calc(l - 0.045) c h); color: var(--on-glass);
    box-shadow: inset 0 2px 4px var(--deep), 0 1px 0 var(--lip);
  }
  nav button:active { --push: 2.5px; background: oklch(from var(--glass) calc(l - 0.09) c h); box-shadow: inset 0 4px 7px var(--deep), inset 0 0 0 1px var(--deep), 0 1px 0 var(--lip); }
  nav button:active, nav button:active > :global(*) { transition-duration: 0.04s; }
  nav button.here { --push: 1px; background: none; box-shadow: none; color: var(--on-pour); font-weight: 600; transition: color 0.08s 0.04s; }
  nav button.here:active { --push: 2px; }
  /* Its leading edge sets off first, so it stretches like a drop of liquid and then gathers itself. */
  nav::before {
    inset: anchor(top) anchor(right) anchor(bottom) anchor(left); width: auto; height: auto; border-radius: var(--round);
    transition: 0.2s var(--settle); transition-property: top, bottom, left, right; transition-duration: 0.23s, 0.17s, 0.2s, 0.2s;
  }
  .up nav::before { transition-duration: 0.17s, 0.23s, 0.2s, 0.2s; }
  .near nav::before { transition-timing-function: var(--spring); }
  .leap nav::before { transition: none; }
  .frame { --from: 1; } .up { --from: -1; }
  :global([data-tone='oled']) nav { background: #000; box-shadow: inset 0 0 0 1px oklch(from var(--glass) 0.42 calc(c * 2) h); }
  :global([data-solid]) nav { background: var(--glass); box-shadow: none; }
  :global([data-solid][data-tone='oled']) nav { background: #000; box-shadow: inset 0 0 0 1px var(--line); }
  nav button:focus-visible { outline-color: var(--on-glass); }
  nav .new { outline: 1px solid var(--pour); outline-offset: -1px; color: var(--on-glass); }
  nav i { margin-left: auto; min-width: 1.6em; padding: 0 0.4em; border-radius: 1em; background: color-mix(in oklch, currentColor 18%, transparent); font-style: normal; font-size: 0.86em; text-align: center; }
  .slim nav { align-items: center; } .slim .tray { padding-inline: 4px; }
  .slim .brand { padding-inline: 0; }
  .slim nav button { position: relative; justify-content: center; width: 3.1em; padding: 0; }
  .slim nav span { display: none; }
  .slim nav i { position: absolute; top: 2px; right: 0; }
  main { min-width: 0; min-height: 0; position: relative; overflow: clip; }
  .keep { height: 100%; }
  .toast {
    position: fixed; z-index: 50; left: 50%; bottom: 5.5em; translate: -50% 0; display: flex; align-items: center; gap: 0.8em; max-width: min(36em, 80vw);
    padding: 0.7em 0.7em 0.7em 1.1em; border-radius: calc(var(--round) * 0.7 + 0.5em); animation: rise 0.22s var(--spring);
  }
  .toast span { white-space: pre-line; user-select: text; }
  .toast.bad { background: color-mix(in oklch, var(--bad-bg) 94%, transparent); color: var(--bad); }
  .toast button { display: grid; place-items: center; border: 0; background: none; padding: 4px; }
  .toast .do:active { translate: 0 1px; box-shadow: var(--latched); }
  .toast .do { padding: 0.35em 0.9em; border-radius: calc(var(--round) * 0.7); background: var(--gloss), var(--pour); box-shadow: var(--shine); color: var(--on-pour); font-weight: 600; }
  @keyframes rise { from { opacity: 0; translate: -50% 8px; } }
</style>
