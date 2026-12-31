<script lang="ts">
  import { FileText, Download, Minimize2, ArrowUpCircle, Repeat, Scissors, Settings2, X } from '@lucide/svelte'
  import { listen } from '@tauri-apps/api/event'
  import { getCurrentWebview } from '@tauri-apps/api/webview'
  import { getCurrentWindow, UserAttentionType } from '@tauri-apps/api/window'
  import { onMount } from 'svelte'
  import logo from './assets/logo.svg'
  import { api } from './lib/api'
  import { app, Job, queue, say } from './lib/app.svelte'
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

  $effect(() => {
    applyLook(systemDark)
    // Keeps the native title bar in step with the app's own light or dark choice.
    getCurrentWindow().setTheme(settings.mode === 'system' ? null : settings.mode).catch(() => {})
  })
  $effect(save)

  function go(view: Tool | 'settings') {
    app.view = view
    if (view !== 'settings') settings.last = view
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
    const [f] = await api.inspect([path])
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

  onMount(() => {
    getCurrentWindow().show()
    api.about().then((a) => (app.about = a))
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
    const n = Number(e.key)
    if (n >= 1 && n <= shown.length) { go(shown[n - 1]); e.preventDefault() }
    if (e.key === ',') { go('settings'); e.preventDefault() }
    // These are browser shortcuts that make no sense in an app.
    if (['r', 'p', 'f', 'g', 'j', 'u'].includes(e.key.toLowerCase())) e.preventDefault()
  }
</script>

<svelte:window onkeydown={keys} oncontextmenu={(e) => { if (!(e.target as Element).closest('input, textarea')) e.preventDefault() }} />

<div class={['frame', { slim: settings.slim }]}>
  <nav aria-label="Tools">
    <div class="brand"><img src={logo} alt="" width="30" height="30" /><span>Decant</span></div>
    {#each shown as t (t)}
      {const T = $derived(TOOL[t])}
      {const busy = $derived(queue.of(t).filter((j) => j.busy).length)}
      <button class={{ on: app.view === t }} aria-current={app.view === t ? 'page' : undefined} title={settings.slim ? T.name : undefined} aria-label={T.name} onclick={() => go(t)}>
        <T.icon size={19} strokeWidth={1.9} /><span>{T.name}</span>
        {#if busy}<i class="num" aria-label="{busy} running">{busy}</i>{/if}
      </button>
    {/each}
    {#if update.version}
      <button class="new" disabled={update.state === 'getting'} title="Decant {update.version} is out" aria-label={update.state === 'ready' ? 'Restart to update' : `Update to ${update.version}`} onclick={next}>
        <ArrowUpCircle size={19} strokeWidth={1.9} /><span class="num">{update.state === 'found' ? `Update to ${update.version}` : update.state === 'getting' ? `Getting it, ${Math.round(update.progress * 100)}%` : 'Restart to update'}</span>
      </button>
    {/if}
    <button class={['last', { on: app.view === 'settings' }]} title={settings.slim ? 'Settings' : undefined} aria-label="Settings" onclick={() => go('settings')}>
      <Settings2 size={19} strokeWidth={1.9} /><span>Settings</span>
    </button>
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
  <div class={['toast', { bad: app.toast.bad }]} role={app.toast.bad ? 'alert' : 'status'}>
    <span>{app.toast.text}</span>
    {#if app.toast.action}<button class="do" onclick={() => { const a = app.toast!.action!; app.toast = null; a.go() }}>{app.toast.action.label}</button>{/if}
    <button aria-label="Dismiss" onclick={() => (app.toast = null)}><X size={16} /></button>
  </div>
{/if}

<style>
  .frame { height: 100%; display: grid; grid-template-columns: 15em 1fr; }
  .slim { grid-template-columns: 4.6em 1fr; }
  nav { background: var(--glass); color: var(--on-glass); padding: 1em 0.75em; display: flex; flex-direction: column; gap: 3px; min-height: 0; overflow: auto; }
  .brand { display: flex; align-items: center; gap: 0.65em; padding: 0.2em 0.6em 1.3em; font: 700 1.45em/1 var(--display); letter-spacing: -0.03em; }
  .brand img { border-radius: 8px; }
  nav button {
    display: flex; align-items: center; gap: 0.75em; min-height: 2.75em; padding: 0 0.85em; border: 0; border-radius: var(--round);
    background: none; color: var(--on-glass-soft); font-weight: 500; text-align: left; transition: background 0.12s, color 0.12s;
  }
  nav button:hover { background: var(--glass-2); color: var(--on-glass); }
  nav button.on { background: var(--pour); color: var(--on-pour); font-weight: 600; }
  nav button:focus-visible { outline-color: var(--on-glass); }
  nav .last { margin-top: auto; }
  nav .new { margin-top: auto; border: 1px solid var(--pour); color: var(--on-glass); } nav .new + .last { margin-top: 3px; }
  nav i { margin-left: auto; min-width: 1.6em; padding: 0 0.4em; border-radius: 1em; background: color-mix(in oklch, currentColor 18%, transparent); font-style: normal; font-size: 0.86em; text-align: center; }
  .slim nav { align-items: center; }
  .slim .brand { padding-inline: 0; }
  .slim nav button { position: relative; justify-content: center; width: 3.1em; padding: 0; }
  .slim nav span { display: none; }
  .slim nav i { position: absolute; top: 2px; right: 0; }
  main { min-width: 0; min-height: 0; position: relative; }
  .keep { height: 100%; }
  .toast {
    position: fixed; z-index: 50; left: 50%; bottom: 5.5em; translate: -50% 0; display: flex; align-items: center; gap: 0.8em; max-width: min(36em, 80vw);
    padding: 0.7em 0.7em 0.7em 1.1em; border-radius: var(--round); background: var(--ink); color: var(--bg); box-shadow: var(--shadow); animation: rise 0.2s var(--ease);
  }
  .toast span { white-space: pre-line; user-select: text; }
  .toast.bad { background: var(--bad-bg); color: var(--bad); }
  .toast button { display: grid; place-items: center; border: 0; background: none; padding: 4px; }
  .toast .do { padding: 0.35em 0.9em; border-radius: calc(var(--round) * 0.7); background: var(--pour); color: var(--on-pour); font-weight: 600; }
  @keyframes rise { from { opacity: 0; translate: -50% 8px; } }
</style>
