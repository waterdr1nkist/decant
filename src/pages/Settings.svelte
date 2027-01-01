<script lang="ts">
  import { LANGUAGES, nearest, speak, t, type Language } from '../lang/index.svelte'
  import { ArrowDown, ArrowUp, Search, X } from '../look/icons'
  import { open } from '@tauri-apps/plugin-dialog'
  import { tick } from 'svelte'
  import { api, folderName, size, type SpeechModel } from '../lib/api'
  import { app, NAMES, say } from '../lib/app.svelte'
  import { spread, still } from '../lib/feel'
  import { audition, captured } from '../look/sound'
  import { drafts } from '../edit/drafts.svelte'
  import Appearance from '../lib/Appearance.svelte'
  import Caps from '../lib/Caps.svelte'
  import KeyBox from '../lib/KeyBox.svelte'
  import { letter, shared } from '../lib/keynames'
  import Line from '../lib/Line.svelte'
  import { grouped } from '../lib/order'
  import Page from '../lib/Page.svelte'
  import Part from '../lib/Part.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import Seg from '../lib/Seg.svelte'
  import { guide } from '../lib/guide.svelte'
  import { ANYWHERE, BY_TOOL } from '../lib/shortcuts'
  import { fits, sift, TABS } from '../lib/sift.svelte'
  import { check, update as newer } from '../lib/updates.svelte'
  import { CAPTURE, resetLook, settings, TOOLS, type Tool } from '../lib/settings.svelte'

  const THEN = [['jpg', 'Convert to JPG'], ['png', 'Convert to PNG'], ['webp', 'Convert to WebP'], ['pdf', 'Convert to PDF'], ['docx', 'Convert to Word (DOCX)'], ['mp4', 'Convert to MP4'], ['mp3', 'Convert to MP3'], ['srt', 'Create subtitles (SRT)']]
  let updating = $state(false)
  let looking = $state(false)
  let models = $state<SpeechModel[]>([])
  const readModels = () => api.speechModels().then((m) => (models = m))
  readModels()
  let remover = $state(false)
  const readRemover = () => api.removerReady().then((r) => (remover = r))
  let singer = $state(false)
  const readSinger = () => api.vocalsReady().then((r) => (singer = r))
  readRemover()
  readSinger()
  /** What the editors' working copies take up. */
  let kept = $state<number | null>(null)
  api.editsSize().then((n) => (kept = n), () => {})
  let clearing = $state(false)
  async function clearKept() {
    clearing = true
    const was = kept ?? 0
    try { kept = await api.clearEdits(); say(kept ? `Freed ${size(Math.max(0, was - kept))}. What’s in use by an open edit stays.` : `Freed ${size(was)}.`) } catch (e) { say(String(e), true) } finally { clearing = false }
  }
  async function setWatch(on: boolean) {
    if (on && !settings.watch.dir) {
      const dir = await open({ directory: true, title: t('Choose a folder to watch') })
      if (!dir) { settings.watch.on = true; queueMicrotask(() => (settings.watch.on = false)); return } // flips the switch back
      settings.watch.dir = dir
    }
    settings.watch.on = on
  }
  async function pickWatch() { settings.watch.dir = (await open({ directory: true, title: t('Choose a folder to watch'), defaultPath: settings.watch.dir ?? undefined })) ?? settings.watch.dir }
  async function lookForUpdate() {
    looking = true
    try { say((await check()) ? `Decant ${newer.version} is available. Update from the sidebar.` : 'You’re up to date.') }
    catch (e) { say(String(e), true) } finally { looking = false }
  }
  let displays = $state(1), beside = $state(true)
  api.besideGames().then(([n, on]) => { displays = n; beside = on })
  let menu = $state(false)
  api.menuShown().then((on) => (menu = on))

  // ---- the tabs, and the box that looks in all of them
  const typed = $derived(sift.typed.trim())
  let box = $state<HTMLInputElement>()
  let panel = $state<HTMLElement>()
  let none = $state(false)
  $effect(() => { void [sift.typed, sift.tab]; tick().then(() => (none = !!typed && !panel?.querySelector(':scope > section [data-find]'))) })
  function turn(tab: typeof sift.tab) { sift.tab = tab; sift.typed = ''; panel?.parentElement?.parentElement?.scrollTo(0, 0) }
  function along(e: KeyboardEvent) {
    const at = TABS.findIndex(([id]) => id === sift.tab)
    const to = { ArrowDown: at + 1, ArrowRight: at + 1, ArrowUp: at - 1, ArrowLeft: at - 1, Home: 0, End: -1 }[e.key]
    if (to === undefined) return
    e.preventDefault()
    turn(TABS.at(to % TABS.length)![0])
    ;(e.currentTarget as HTMLElement).querySelectorAll('button')[TABS.findIndex(([id]) => id === sift.tab)].focus()
  }
  function keys(e: KeyboardEvent) { if (e.ctrlKey && !e.altKey && letter(e) === 'f' && !document.querySelector('dialog[open]')) { e.preventDefault(); box?.focus(); box?.select() } }

  // ---- the order of the tools: by arrow, or by dragging
  const files = $derived(settings.order.filter((t) => !CAPTURE.includes(t)))
  const split = $derived(!grouped(files)[0].name)
  function put(from: number, to: number) { const o = [...files]; o.splice(to, 0, ...o.splice(from, 1)); settings.order = [...CAPTURE, ...o] }
  let list = $state<HTMLElement>()
  let drag = $state<{ from: number; to: number; /** How far it's been carried. */ by: number; tall: number } | null>(null)
  function grab(e: PointerEvent, from: number) {
    if (e.button) return
    e.preventDefault()
    const grip = e.currentTarget as HTMLElement, row = grip.closest('li')!, tall = row.offsetHeight
    // Measured from the list, so that scrolling while it's held counts too.
    const place = (y: number) => y - list!.getBoundingClientRect().top, began = place(e.clientY)
    drag = { from, to: from, by: 0, tall }
    grip.setPointerCapture(e.pointerId)
    const move = (e: PointerEvent) => { const by = Math.max(-from * tall, Math.min((files.length - 1 - from) * tall, place(e.clientY) - began)); drag = { from, to: from + Math.round(by / tall), by, tall } }
    const end = async (e: Event) => {
      grip.removeEventListener('pointermove', move); grip.removeEventListener('pointerup', end); grip.removeEventListener('pointercancel', end); removeEventListener('keydown', stop, true)
      const was = drag!, kept = e.type === 'pointerup' && was.to !== was.from
      drag = null
      if (kept) put(from, was.to)
      await tick()
      // Let go between two places, it settles into the nearer one.
      const left = was.by - (kept ? (was.to - from) * tall : 0)
      if (!still() && left) list!.children[(kept ? was.to : from) + CAPTURE.length]?.animate([{ translate: `0 ${left}px` }, { translate: '0 0' }], { duration: 170, easing: 'cubic-bezier(0.2, 0.9, 0.3, 1)' })
    }
    const stop = (e: KeyboardEvent) => { if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); void end(e) } }
    grip.addEventListener('pointermove', move); grip.addEventListener('pointerup', end); grip.addEventListener('pointercancel', end); addEventListener('keydown', stop, true)
  }
  /** Where a row is while another is carried past it. */
  const aside = (i: number) => !drag || i < 0 ? 0 : i === drag.from ? drag.by : i > drag.from && i <= drag.to ? -drag.tall : i < drag.from && i >= drag.to ? drag.tall : 0

  function toggle(t: Tool, on: boolean) {
    settings.hidden = on ? settings.hidden.filter((x) => x !== t) : [...settings.hidden, t]
    if (!on && settings.start === t) settings.start = 'last'
  }
  async function setMenu(on: boolean) {
    menu = on
    await api.showMenu(on).catch((e) => say(String(e), true))
    menu = await api.menuShown()
  }
  let downloader = $state('')
  api.downloaderVersion().then((v) => (downloader = v), () => {})
  async function update() {
    updating = true
    try {
      const v = await api.updateDownloader()
      say(v === downloader ? 'The downloader is already up to date.' : `Downloader updated to ${v}.`)
      downloader = v
    } catch (e) { say(String(e), true) } finally { updating = false }
  }
</script>

<svelte:window onkeydown={keys} />

<Page title="Settings">
  {#snippet actions()}
    <div class="look"><Search size={16} /><input class="input" type="text" spellcheck="false" autocomplete="off" role="searchbox" placeholder="Search settings" aria-label="Search settings" bind:this={box} bind:value={sift.typed} onkeydown={(e) => { if (e.key === 'Escape' && sift.typed) { e.stopPropagation(); sift.typed = '' } }} />
      {#if sift.typed}<button class="btn bare icon" title="Clear" aria-label="Clear" onclick={() => { sift.typed = ''; box!.focus() }}><X size={15} /></button>{/if}</div>
  {/snippet}
  <div class="tabs">
    <div class="rail glide fill" role="tablist" aria-label="Settings" aria-orientation="vertical" tabindex="-1" onkeydown={along}>
      {#each TABS as [id, name] (id)}
        {const on = $derived(!typed && sift.tab === id)}
        <button role="tab" id="tab-{id}" aria-selected={on} aria-controls="settings-panel" tabindex={sift.tab === id ? 0 : -1} class={{ here: on }} onclick={() => turn(id)}>{t(name)}</button>
      {/each}
    </div>
    <div class="panel" id="settings-panel" role="tabpanel" aria-labelledby={typed ? undefined : `tab-${sift.tab}`} aria-label={typed ? 'Results' : undefined} bind:this={panel}>
      <!-- Only the cards of the open tab are made, or while searching, whatever fits. -->
      <Part title="Appearance" tab="look">
        <Line label="Language"><select value={settings.language ?? ''} onchange={(e) => { settings.language = (e.currentTarget.value || null) as Language | null; speak(settings.language) }}>
          <option value="">{t('Same as Windows')} ({LANGUAGES[nearest(navigator.languages)]})</option>
          {#each Object.entries(LANGUAGES) as [code, name]}<option value={code} lang={code}>{name}</option>{/each}
        </select></Line>
        <Appearance />
        <Line label="Contrast" hint="High makes text and edges stronger, and bars and menus solid. Auto follows Windows." group><Seg label="Contrast" bind:value={() => settings.contrast, (c) => spread(() => (settings.contrast = c))} options={[['auto', 'Auto'], ['normal', 'Normal'], ['high', 'High']]} /></Line>
      </Part>
      <Part title="Text and layout" tab="look">
        <Line label="Text size" value="{settings.text} px"><input type="range" min="12" max="18" bind:value={settings.text} style="--at:{((settings.text - 12) / 6) * 100}%" /></Line>
        <Line label="Corner rounding" value="{settings.round} px"><input type="range" min="0" max="18" bind:value={settings.round} style="--at:{(settings.round / 18) * 100}%" /></Line>
        <Line label="Spacing" group><Seg label="Spacing" bind:value={settings.spacing} options={[['cosy', 'Comfortable'], ['compact', 'Compact']]} /></Line>
        <Line label="Icon-only sidebar"><input class="switch" type="checkbox" role="switch" bind:checked={settings.slim} /></Line>
        <Line label="Thumbnails" hint="Shows a preview beside each photo, video and PDF."><input class="switch" type="checkbox" role="switch" bind:checked={settings.previews} /></Line>
        {#if displays > 1}<Line label="Open on the other display" hint="When a game fills one display, Decant opens on another."><input class="switch" type="checkbox" role="switch" bind:checked={() => beside, (on) => { beside = on; api.besideGames(on) }} /></Line>{/if}
      </Part>
      <Part title="Motion and effects" tab="look">
        <Line label="Animation effects"><input class="switch" type="checkbox" role="switch" bind:checked={settings.motion} /></Line>
        <Line label="Transparency effects" hint="See-through bars and menus. Off when transparency is off in Windows."><input class="switch" type="checkbox" role="switch" bind:checked={settings.effects} /></Line>
        <Line label="Start-up animation"><input class="switch" type="checkbox" role="switch" bind:checked={settings.splash} /></Line>
        <Line label="Performance mode" hint="Simpler effects, for slower PCs. Auto also turns it on while battery saver is on."><select bind:value={settings.lite}><option value="auto">Auto</option><option value="on">On</option><option value="off">Off</option></select></Line>
      </Part>
      <Part title="Sounds" tab="look">
        <Line label="Sound effects" hint="Plays on button clicks and when a file is done."><input class="switch" type="checkbox" role="switch" bind:checked={() => settings.sounds, (on) => { settings.sounds = on; if (on) audition(settings.look) }} /></Line>
        {#if settings.sounds}<Line label="Typing sounds"><input class="switch" type="checkbox" role="switch" bind:checked={settings.typing} /></Line>{/if}
        <Line label="Clip sound" hint="Plays when instant replay saves a clip, even in a game."><input class="switch" type="checkbox" role="switch" bind:checked={() => settings.clipSound, (on) => { settings.clipSound = on; if (on) captured() }} /></Line>
        {#if settings.sounds || settings.clipSound}<Line label="Volume" value="{settings.volume}%"><input type="range" min="10" max="100" bind:value={settings.volume} onchange={() => audition(settings.look)} style="--at:{((settings.volume - 10) / 90) * 100}%" /></Line>{/if}
      </Part>
      <Part title="Start over" tab="look">
        <Line label="Reset appearance" hint="Puts everything on this tab back to how Decant came, except the language." group><button class="btn" onclick={() => spread(resetLook)}>Reset appearance</button></Line>
      </Part>

      <Part title="Tools" tab="tools">
        <ul bind:this={list} class={{ moving: drag }}>
          {#each [...CAPTURE, ...files] as tool, n (tool)}
            {const i = $derived(n - CAPTURE.length)}
            {#if fits(t(NAMES[tool])!, t('Tools'))}<li data-find={t(NAMES[tool])} class={{ held: drag?.from === i }} style:translate="0 {aside(i)}px">
              <label><input class="switch" type="checkbox" role="switch" checked={!settings.hidden.includes(tool)} disabled={!settings.hidden.includes(tool) && settings.hidden.length === settings.order.length - 1} onchange={(e) => toggle(tool, e.currentTarget.checked)} />{t(NAMES[tool])}</label>
              {#if i >= 0}<button class="btn bare icon" aria-label="Move {t(NAMES[tool])} up" disabled={i === 0} onclick={() => put(i, i - 1)}><ArrowUp size={16} /></button>
              <button class="btn bare icon" aria-label="Move {t(NAMES[tool])} down" disabled={i === files.length - 1} onclick={() => put(i, i + 1)}><ArrowDown size={16} /></button>
              {#if !typed}<span class="grip" title="Drag to reorder" aria-hidden="true" onpointerdown={(e) => grab(e, i)}></span>{/if}{/if}
            </li>{/if}
          {/each}
        </ul>
        {#if split}<Line label="Your own order" hint="Headings such as Edit and Organise only show in the sidebar while each group is kept together." group><button class="btn" onclick={() => (settings.order = [...TOOLS])}>Group by type</button></Line>{/if}
        <Line label="Start with">
          <select bind:value={settings.start}><option value="last">Last used tool</option>{#each [...CAPTURE, ...files].filter((t) => !settings.hidden.includes(t)) as tool}<option value={tool}>{t(NAMES[tool])}</option>{/each}</select>
        </Line>
      </Part>
      <Part title="Keyboard shortcuts" tab="tools">
        <Line label="Start or stop recording" hint={shared(settings.keys.record) ? 'This key still works as usual in other apps, so typing it starts or stops a recording too.' : 'Stops a recording from any app. Also starts one while instant replay is on.'} group><KeyBox label="Start or stop recording" bind:value={settings.keys.record} other={settings.keys.save} /></Line>
        <Line label="Save clip" hint={shared(settings.keys.save) ? 'This key still works as usual in other apps, so typing it saves a clip too.' : 'Works in any app while instant replay is on.'} group><KeyBox label="Save clip" bind:value={settings.keys.save} other={settings.keys.record} /></Line>
        {#each [{ name: 'In any tool', keys: ANYWHERE }, ...BY_TOOL] as g (g.name)}
          {const found = $derived(g.keys.filter(([keys, what]) => fits(t(what), `${keys} ${t(g.name)} ${t('Keyboard shortcuts')}`)))}
          {#if found.length}<div class="keys"><h3>{t(g.name)}</h3><dl>{#each found as [keys, what]}<div data-find={t(what)}><dt>{t(what)}</dt><dd><Caps {keys} /></dd></div>{/each}</dl></div>{/if}
        {/each}
      </Part>

      <Part title="Folders" tab="files">
        <Line label="Converted" group><SaveTo bind:dir={settings.convertDir} /></Line>
        <Line label="Downloaded" group><SaveTo bind:dir={settings.downloadDir} beside={false} /></Line>
        <Line label="Compressed" group><SaveTo bind:dir={settings.compressDir} /></Line>
        <Line label="Edited videos" group><SaveTo bind:dir={settings.videoDir} /></Line>
        <Line label="Edited audio" group><SaveTo bind:dir={settings.soundDir} /></Line>
        <Line label="Edited photos" group><SaveTo bind:dir={settings.photoDir} /></Line>
        <Line label="Copies without metadata" group><SaveTo bind:dir={settings.cleanDir} /></Line>
        <Line label="Recordings" group><SaveTo bind:dir={settings.recordDir} fallback="Videos\Decant" /></Line>
      </Part>
      <Part title="Files" tab="files">
        <Line label="Image quality" value={settings.imageQuality}><input type="range" min="40" max="100" bind:value={settings.imageQuality} style="--at:{((settings.imageQuality - 40) / 60) * 100}%" /></Line>
        <Line label="Photo metadata" hint="What new JPG, PNG and WebP files keep from the original photo."><select bind:value={settings.photoInfo}><option value="all">Keep all, including location</option><option value="noPlace">Keep date and camera</option><option value="none">Keep nothing</option></select></Line>
        <Line label="Keep original dates" hint="Converted, compressed and edited files keep the original’s created and modified dates."><input class="switch" type="checkbox" role="switch" bind:checked={settings.keepDates} /></Line>
        <Line label="Right-click menu" hint="Adds Decant to files and folders in File Explorer. On Windows 11, it’s under Show more options."><input class="switch" type="checkbox" role="switch" checked={menu} onchange={(e) => setMenu(e.currentTarget.checked)} /></Line>
        <Line label="Save history" hint="Keeps a list of finished files on the History page. The list stays on this PC."><input class="switch" type="checkbox" role="switch" bind:checked={settings.remember} /></Line>
        <Line label="Save unfinished edits" hint="Keeps your last five video and audio edits until you export them. They stay on this PC."><input class="switch" type="checkbox" role="switch" bind:checked={() => settings.drafts, (on) => { settings.drafts = on; if (!on) drafts.discard(drafts.all, () => (settings.drafts = true)) }} /></Line>
        <Line label="Editing cache" hint={kept ? `${size(kept)}. Separated vocals and audio copied out of videos. Decant makes them again when needed.` : 'Empty. Holds separated vocals and audio copied out of videos, up to 1 GB.'} group><button class="btn" disabled={!kept || clearing} onclick={clearKept}>Clear cache</button></Line>
        <Line label="Files at once"><select bind:value={settings.parallel}>{#each [1, 2, 3, 4, 6] as n}<option value={n}>{n}</option>{/each}</select></Line>
      </Part>
      {#if remover || singer || models.some((m) => m.ready)}<Part title="AI models" tab="files">
        {#each models.filter((m) => m.ready) as m}
          <Line label={m.id === 'fast' ? 'Speech model (fast)' : 'Speech model (accurate)'} hint="{m.mb} MB. Downloads again when needed." group><button class="btn" onclick={() => api.forgetSpeechModel(m.id).then(readModels, (e) => say(String(e), true))}>Remove</button></Line>
        {/each}
        {#if remover}<Line label="Background remover" hint="44 MB. Downloads again when needed." group><button class="btn" onclick={() => api.forgetRemover().then(readRemover, (e) => say(String(e), true))}>Remove</button></Line>{/if}
        {#if singer}<Line label="AI vocal remover" hint="59 MB. Downloads again when needed." group><button class="btn" onclick={() => api.forgetVocals().then(readSinger, (e) => say(String(e), true))}>Remove</button></Line>{/if}
      </Part>{/if}

      <Part title="Automation" tab="auto">
        <Line label="Watch folder" hint="Processes new files in it while Decant is open. Results go in a Decant subfolder."><input class="switch" type="checkbox" role="switch" checked={settings.watch.on} onchange={(e) => setWatch(e.currentTarget.checked)} /></Line>
        {#if settings.watch.on && fits(t('Watch folder'))}
          <div class="watch"><button class="link clip" title={settings.watch.dir} onclick={pickWatch}>{folderName(settings.watch.dir ?? '')}</button>
            <select aria-label="What to do with new files" bind:value={settings.watch.then}>
              {#each THEN as [v, name]}<option value={v}>{t(name)}</option>{/each}
              {#each settings.presets as p}<option value="preset:{p.name}">Compress: {t(p.name)}</option>{/each}
            </select></div>
        {/if}
        <Line label="Detect copied links" hint="Copy a YouTube link in any app and Decant offers to download it."><input class="switch" type="checkbox" role="switch" bind:checked={settings.clipboard} /></Line>
        <Line label="Check for updates automatically" hint="Checks GitHub when Decant opens."><input class="switch" type="checkbox" role="switch" bind:checked={settings.checkUpdates} /></Line>
      </Part>

      <Part title="About" tab="about">
        {#if !typed}<p class="soft">Decant {app.about?.version ?? ''} is free and open source. Your files never leave this PC.</p>{/if}
        <Line label="Updates" group><button class="link soft" onclick={() => api.openPage('/releases').catch((e) => say(String(e), true))}>Release notes</button>
          <button class="btn" disabled={looking} onclick={lookForUpdate}>{looking ? 'Checking' : 'Check for updates'}</button></Line>
        <Line label="Video downloader (yt-dlp)" hint={downloader ? `Version ${downloader}. Update it if downloads stop working.` : 'Update it if downloads stop working.'} group><button class="btn" disabled={updating} onclick={update}>{updating ? 'Updating' : 'Update'}</button></Line>
        <Line label="Setup and tour" hint="The first choices again, then a look around." group><button class="btn" onclick={() => (guide.now = 'setup')}>Setup and tour</button></Line>
      </Part>
      <div class="none" role="status">{#if none}<h2>No results</h2><p class="soft">Try another word for it.</p>{/if}</div>
    </div>
  </div>
</Page>

<style>
  .look { position: relative; display: flex; align-items: center; width: 17em; min-width: 0; } .look > :global(svg) { position: absolute; left: 0.75em; color: var(--soft); pointer-events: none; }
  .look .input { width: 100%; padding-inline: 2.3em; } .look .btn { position: absolute; right: 2px; width: 2em; min-height: 2em; }
  .tabs { display: grid; grid-template-columns: max-content minmax(0, 60em); gap: 1.4em; align-items: start; }
  .rail { position: sticky; top: 0; display: flex; flex-direction: column; gap: 3px; min-width: 10.5em; max-width: 15em; outline: 0; }
  .rail button { min-height: 2.5em; padding: 0.3em 0.95em; border: 0; border-radius: calc(var(--round) * 0.8); background: none; color: var(--soft); font-weight: 500; text-align: left; transition: background-color 0.12s, color 0.1s, scale 0.2s var(--spring); }
  .rail button:hover { background: color-mix(in oklch, var(--ink) 7%, transparent); color: var(--ink); } .rail button:active { scale: 0.97; transition-duration: 0.04s; }
  .rail .here, .rail .here:hover { background: none; color: var(--on-pour); font-weight: 600; }
  .panel { display: grid; grid-template-columns: minmax(0, 1fr); gap: 1.1em; }
  .none { text-align: center; } .none h2 { padding: 2.4em 0 0.4em; }
  .watch { display: flex; align-items: center; justify-content: space-between; gap: 1em; } .watch select { max-width: 60%; }
  h3 { font: 600 1.02em/1.3 var(--ui); padding: 0.7em 0 0.35em; } .keys { border-top: 1px solid var(--line); }
  dl, dd { margin: 0; } dl { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 21em), 1fr)); gap: 0 2.2em; } dl div { display: flex; align-items: center; justify-content: space-between; gap: 1em; min-height: 2.1em; }
  ul { list-style: none; margin: 0; padding: 0; } li { position: relative; min-height: 2.7em; display: flex; align-items: center; padding: calc(0.15em * var(--gap)) 0; border-radius: calc(var(--round) * 0.8); }
  li label { display: flex; align-items: center; gap: 0.8em; flex: 1; }
  .moving li { transition: translate 0.2s var(--spring); } .moving .held { z-index: 2; transition: none; background: var(--surface); box-shadow: 0 0 0 1px var(--line), var(--shadow); cursor: grabbing; }
  .grip { flex: none; align-self: stretch; width: 2.1em; touch-action: none; cursor: grab; background: radial-gradient(circle, var(--soft) 1.3px, #0000 1.8px) center / 6px 6px; mask: linear-gradient(#000, #000) center / 12px 18px no-repeat; } .grip:hover { background-image: radial-gradient(circle, var(--ink) 1.3px, #0000 1.8px); } .moving .grip { cursor: grabbing; }
  @container page (width < 50em) {
    .tabs { grid-template-columns: minmax(0, 1fr); gap: 0.9em; }
    .rail { position: relative; top: auto; flex-flow: row wrap; max-width: none; } .rail button { min-height: 2.2em; padding-inline: 0.8em; }
  }
  @container page (width < 36em) { .look { width: 100%; } }
</style>
