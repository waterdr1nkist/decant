<script lang="ts">
  import { LANGUAGES, nearest, speak, t, type Language } from '../lang/index.svelte'
  import { ArrowDown, ArrowUp } from '../look/icons'
  import { open } from '@tauri-apps/plugin-dialog'
  import { api, folderName, type SpeechModel } from '../lib/api'
  import { app, NAMES, say } from '../lib/app.svelte'
  import { spread } from '../lib/feel'
  import { audition, captured } from '../look/sound'
  import { drafts } from '../edit/drafts.svelte'
  import Appearance from '../lib/Appearance.svelte'
  import Page from '../lib/Page.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import Seg from '../lib/Seg.svelte'
  import { guide } from '../lib/guide.svelte'
  import { check, update as newer } from '../lib/updates.svelte'
  import { CAPTURE, resetLook, settings, type Tool } from '../lib/settings.svelte'

  const SHORTCUTS = [['Ctrl 1–9', 'Switch tool'], ['Ctrl K', 'Search everything'], ['Ctrl O', 'Choose files'], ['Ctrl V', 'Paste files or a link'], ['Ctrl S', 'Save PDF'], ['Ctrl ,', 'Open settings'], ['F11', 'Full screen']]
  const shortcuts = $derived([...SHORTCUTS, [settings.keys.record.replaceAll('+', ' '), 'Stop recording (any app)'], [settings.keys.save.replaceAll('+', ' '), 'Save clip (instant replay on)']])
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
  async function setWatch(on: boolean) {
    if (on && !settings.watch.dir) {
      const dir = await open({ directory: true, title: t('Choose a folder to watch') })
      if (!dir) { settings.watch.on = true; queueMicrotask(() => (settings.watch.on = false)); return } // flips the switch back
      settings.watch.dir = dir
    }
    settings.watch.on = on
  }
  async function pickWatch() { settings.watch.dir = (await open({ directory: true, defaultPath: settings.watch.dir ?? undefined })) ?? settings.watch.dir }
  async function lookForUpdate() {
    looking = true
    try { say((await check()) ? `Decant ${newer.version} is available. Update from the sidebar.` : 'You’re up to date.') }
    catch (e) { say(String(e), true) } finally { looking = false }
  }
  let displays = $state(1), beside = $state(true)
  api.besideGames().then(([n, on]) => { displays = n; beside = on })
  let menu = $state(false)
  api.menuShown().then((on) => (menu = on))

  const files = $derived(settings.order.filter((t) => !CAPTURE.includes(t)))
  function move(i: number, by: number) {
    const o = [...files]
    ;[o[i], o[i + by]] = [o[i + by], o[i]]
    settings.order = [...CAPTURE, ...o]
  }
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

<Page title="Settings">
  {#snippet actions()}<button class="btn bare" onclick={() => (guide.now = 'setup')}>Setup and tour</button><button class="btn bare" onclick={() => spread(resetLook)}>Reset appearance</button>{/snippet}
  <div class="cols">
    <div class="col">
    <section>
      <h2>Appearance</h2>
      <label class="line"><span>Language</span><select value={settings.language ?? ''} onchange={(e) => { settings.language = (e.currentTarget.value || null) as Language | null; speak(settings.language) }}>
        <option value="">{t('Same as Windows')} ({LANGUAGES[nearest(navigator.languages)]})</option>
        {#each Object.entries(LANGUAGES) as [code, name]}<option value={code} lang={code}>{name}</option>{/each}
      </select></label>
      <Appearance />
      <label class="line"><span>Corner rounding</span><input type="range" min="0" max="18" bind:value={settings.round} style="--at:{(settings.round / 18) * 100}%" /></label>
      <label class="line"><span>Text size</span><input type="range" min="12" max="18" bind:value={settings.text} style="--at:{((settings.text - 12) / 6) * 100}%" /></label>
      <div class="line"><span>Spacing</span><Seg label="Spacing" bind:value={settings.spacing} options={[['cosy', 'Comfortable'], ['compact', 'Compact']]} /></div>
      <label class="line"><span>Icon-only sidebar</span><input class="switch" type="checkbox" role="switch" bind:checked={settings.slim} /></label>
      <label class="line"><span>Animation effects</span><input class="switch" type="checkbox" role="switch" bind:checked={settings.motion} /></label>
      <label class="line"><span>Transparency effects<small class="soft">See-through bars and menus. Off when transparency is off in Windows.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={settings.effects} /></label>
      <label class="line"><span>Start-up animation</span><input class="switch" type="checkbox" role="switch" bind:checked={settings.splash} /></label>
      {#if displays > 1}<label class="line"><span>Open on the other display<small class="soft">When a game fills one display, Decant opens on another.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={() => beside, (on) => { beside = on; api.besideGames(on) }} /></label>{/if}
      <label class="line"><span>Performance mode<small class="soft">Simpler effects, for slower PCs. Auto also turns it on while battery saver is on.</small></span><select bind:value={settings.lite}><option value="auto">Auto</option><option value="on">On</option><option value="off">Off</option></select></label>
      <label class="line"><span>Thumbnails<small class="soft">Shows a preview beside each photo, video and PDF.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={settings.previews} /></label>
      <label class="line"><span>Sound effects<small class="soft">Plays on button clicks and when a file is done.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={() => settings.sounds, (on) => { settings.sounds = on; if (on) audition(settings.look) }} /></label>
      {#if settings.sounds}<label class="line"><span>Typing sounds</span><input class="switch" type="checkbox" role="switch" bind:checked={settings.typing} /></label>{/if}
      <label class="line"><span>Clip sound<small class="soft">Plays when instant replay saves a clip, even in a game.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={() => settings.clipSound, (on) => { settings.clipSound = on; if (on) captured() }} /></label>
      {#if settings.sounds || settings.clipSound}<label class="line"><span>Volume</span><input type="range" min="10" max="100" bind:value={settings.volume} onchange={() => audition(settings.look)} style="--at:{((settings.volume - 10) / 90) * 100}%" /></label>{/if}
    </section>
      <section>
        <h2>Keyboard shortcuts</h2>
        <dl>
          {#each shortcuts as [keys, what]}<div class="line"><dt>{t(what)}</dt><dd>{#each keys.split(' ') as k}<kbd>{k}</kbd>{/each}</dd></div>{/each}
        </dl>
      </section>
    </div>
    <div class="col">
      <section>
        <h2>Tools</h2>
        <ul>
          {#each [...CAPTURE, ...files] as tool, n (tool)}
            {const i = $derived(n - CAPTURE.length)}
            <li>
              <label><input class="switch" type="checkbox" role="switch" checked={!settings.hidden.includes(tool)} disabled={!settings.hidden.includes(tool) && settings.hidden.length === settings.order.length - 1} onchange={(e) => toggle(tool, e.currentTarget.checked)} />{t(NAMES[tool])}</label>
              {#if i >= 0}<button class="btn bare icon" aria-label="Move {t(NAMES[tool])} up" disabled={i === 0} onclick={() => move(i, -1)}><ArrowUp size={16} /></button>
              <button class="btn bare icon" aria-label="Move {t(NAMES[tool])} down" disabled={i === files.length - 1} onclick={() => move(i, 1)}><ArrowDown size={16} /></button>{/if}
            </li>
          {/each}
        </ul>
        <label class="line"><span>Start with</span>
          <select bind:value={settings.start}><option value="last">Last used tool</option>{#each [...CAPTURE, ...files].filter((t) => !settings.hidden.includes(t)) as tool}<option value={tool}>{t(NAMES[tool])}</option>{/each}</select>
        </label>
      </section>
      <section>
        <h2>Files</h2>
        <div class="line"><span>Converted</span><SaveTo bind:dir={settings.convertDir} /></div>
        <div class="line"><span>Downloaded</span><SaveTo bind:dir={settings.downloadDir} beside={false} /></div>
        <div class="line"><span>Compressed</span><SaveTo bind:dir={settings.compressDir} /></div>
        <div class="line"><span>Edited videos</span><SaveTo bind:dir={settings.videoDir} /></div>
        <div class="line"><span>Edited audio</span><SaveTo bind:dir={settings.soundDir} /></div>
        <div class="line"><span>Edited photos</span><SaveTo bind:dir={settings.photoDir} /></div>
        <div class="line"><span>Copies without metadata</span><SaveTo bind:dir={settings.cleanDir} /></div>
        <div class="line"><span>Recordings</span><SaveTo bind:dir={settings.recordDir} fallback="Videos\Decant" /></div>
        <label class="line"><span>Image quality <b class="num">{settings.imageQuality}</b></span><input type="range" min="40" max="100" bind:value={settings.imageQuality} style="--at:{((settings.imageQuality - 40) / 60) * 100}%" /></label>
        <label class="line"><span>Photo metadata<small class="soft">What new JPG, PNG and WebP files keep from the original photo.</small></span>
          <select bind:value={settings.photoInfo}><option value="all">Keep all, including location</option><option value="noPlace">Keep date and camera</option><option value="none">Keep nothing</option></select>
        </label>
        <label class="line"><span>Keep original dates<small class="soft">Converted, compressed and edited files keep the original’s created and modified dates.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={settings.keepDates} /></label>
        <label class="line"><span>Right-click menu<small class="soft">Adds Convert, Compress and Edit to File Explorer. On Windows 11, they’re under Show more options.</small></span><input class="switch" type="checkbox" role="switch" checked={menu} onchange={(e) => setMenu(e.currentTarget.checked)} /></label>
        <label class="line"><span>Save history<small class="soft">Keeps a list of finished files on the History page. The list stays on this PC.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={settings.remember} /></label>
        <label class="line"><span>Save unfinished edits<small class="soft">Keeps your last five video and audio edits until you export them. They stay on this PC.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={() => settings.drafts, (on) => { settings.drafts = on; if (!on) drafts.discard(drafts.all, () => (settings.drafts = true)) }} /></label>
        <label class="line"><span>Files at once</span><select bind:value={settings.parallel}>{#each [1, 2, 3, 4, 6] as n}<option value={n}>{n}</option>{/each}</select></label>
        {#each models.filter((m) => m.ready) as m}
          <div class="line"><span>{m.id === 'fast' ? 'Speech model (fast)' : 'Speech model (accurate)'}<small class="soft num">{m.mb} MB. Downloads again when needed.</small></span><button class="btn" onclick={() => api.forgetSpeechModel(m.id).then(readModels, (e) => say(String(e), true))}>Remove</button></div>
        {/each}
        {#if remover}<div class="line"><span>Background remover<small class="soft num">44 MB. Downloads again when needed.</small></span><button class="btn" onclick={() => api.forgetRemover().then(readRemover, (e) => say(String(e), true))}>Remove</button></div>{/if}
        {#if singer}<div class="line"><span>AI vocal remover<small class="soft num">59 MB. Downloads again when needed.</small></span><button class="btn" onclick={() => api.forgetVocals().then(readSinger, (e) => say(String(e), true))}>Remove</button></div>{/if}
      </section>
      <section>
        <h2>Automation</h2>
        <label class="line"><span>Watch folder<small class="soft">Processes new files in it while Decant is open. Results go in a Decant subfolder.</small></span><input class="switch" type="checkbox" role="switch" checked={settings.watch.on} onchange={(e) => setWatch(e.currentTarget.checked)} /></label>
        {#if settings.watch.on}
          <div class="line"><button class="link clip" title={settings.watch.dir} onclick={pickWatch}>{folderName(settings.watch.dir ?? '')}</button>
            <select aria-label="What to do with new files" bind:value={settings.watch.then}>
              {#each THEN as [v, name]}<option value={v}>{t(name)}</option>{/each}
              {#each settings.presets as p}<option value="preset:{p.name}">Compress: {t(p.name)}</option>{/each}
            </select></div>
        {/if}
        <label class="line"><span>Detect copied links<small class="soft">Copy a YouTube link in any app and Decant offers to download it.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={settings.clipboard} /></label>
        <label class="line"><span>Check for updates automatically<small class="soft">Checks GitHub when Decant opens.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={settings.checkUpdates} /></label>
      </section>
      <section>
        <h2>About</h2>
        <p class="soft">Decant {app.about?.version ?? ''} is free and open source. Your files never leave this PC.</p>
        <div class="line"><span>Updates<small class="soft"><button class="link soft" onclick={() => api.openPage('/releases').catch((e) => say(String(e), true))}>Release notes</button></small></span>
          <button class="btn" disabled={looking} onclick={lookForUpdate}>{looking ? 'Checking' : 'Check for updates'}</button></div>
        <div class="line"><span>Video downloader (yt-dlp)<small class="soft num">{downloader ? `Version ${downloader}. Update it if downloads stop working.` : 'Update it if downloads stop working.'}</small></span>
          <button class="btn" disabled={updating} onclick={update}>{updating ? 'Updating' : 'Update'}</button></div>
      </section>
    </div>
  </div>
</Page>

<style>
  .cols { display: grid; grid-template-columns: 1fr 1fr; gap: 1.2em; align-items: start; }
  .col { display: grid; gap: 1.2em; }
  section { display: flex; flex-direction: column; align-items: stretch; gap: calc(1em * var(--gap)); padding: 1.3em 1.4em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); min-width: 0; }
  .line { display: flex; align-items: center; justify-content: space-between; gap: 1em; min-height: 2.2em; }
  .line > span:first-child { flex: none; max-width: 60%; font-weight: 500; }
  .line > input[type='range'] { max-width: 60%; }
  .line :global(.to) { justify-content: flex-end; } .line :global(.to > .soft:first-child) { display: none; }
  dl, dd { margin: 0; } dt { font-weight: 500; } dd { display: flex; gap: 0.3em; } dl .line { min-height: 2em; }
  kbd { min-width: 1.9em; padding: 0.1em 0.5em; border-radius: calc(var(--round) * 0.5); border: 1px solid var(--line); background: var(--surface); box-shadow: 0 2px 0 -0.5px var(--side); font: 500 0.88em/1.6 'Segoe UI Variable Text', 'Segoe UI', sans-serif; text-align: center; }
  .line small { display: block; font-weight: 400; }
  ul { list-style: none; margin: 0; padding: 0; } li { min-height: 2.7em; display: flex; align-items: center; padding: calc(0.15em * var(--gap)) 0; }
  li label { display: flex; align-items: center; gap: 0.8em; flex: 1; }
  @container page (width < 56em) { .cols { grid-template-columns: minmax(0, 1fr); } }
</style>
