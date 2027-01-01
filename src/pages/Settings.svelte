<script lang="ts">
  import { LANGUAGES, nearest, speak, t, type Language } from '../lang/index.svelte'
  import { ArrowDown, ArrowUp, Check } from '../look/icons'
  import { open } from '@tauri-apps/plugin-dialog'
  import { api, folderName, type SpeechModel } from '../lib/api'
  import { app, NAMES, say } from '../lib/app.svelte'
  import { spread } from '../lib/feel'
  import { Crop, Scissors } from '../look/icons'
  import { LOOKS, type LookId } from '../look/looks'
  import { audition } from '../look/sound'
  import Jar from '../lib/Jar.svelte'
  import Page from '../lib/Page.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import Seg from '../lib/Seg.svelte'
  import { check, update as newer } from '../lib/updates.svelte'
  import { GLASSES, look, OLEDS, pourColour, theme, resetLook, settings, type Tool } from '../lib/settings.svelte'

  const SHORTCUTS = [['Ctrl 1–9', 'Switch tool'], ['Ctrl O', 'Choose files'], ['Ctrl V', 'Paste files or a link'], ['Ctrl S', 'Save PDF'], ['Ctrl ,', 'Open settings'], ['F11', 'Full screen']]
  const shortcuts = $derived([...SHORTCUTS, [settings.keys.record.replaceAll('+', ' '), 'Stop recording (any app)'], [settings.keys.save.replaceAll('+', ' '), 'Save clip (instant replay on)']])
  const POURS = [['#f0a81e', 'Amber'], ['#ff8f66', 'Coral'], ['#e8638c', 'Rose'], ['#a98bf5', 'Violet'], ['#5b9dff', 'Blue'], ['#3fbfa3', 'Sea green'], ['#a3c94a', 'Lime']]
  const THEN = [['jpg', 'Convert to JPG'], ['png', 'Convert to PNG'], ['webp', 'Convert to WebP'], ['pdf', 'Convert to PDF'], ['docx', 'Convert to Word (DOCX)'], ['mp4', 'Convert to MP4'], ['mp3', 'Convert to MP3'], ['srt', 'Create subtitles (SRT)']]
  type Theme = ReturnType<typeof look>
  /** The theme's own pour first, then the rest. */
  const picked = $derived(settings.pour ?? theme().pour)
  const pours = $derived([[theme().pour, 'Theme default'], ...POURS.filter(([c]) => c !== theme().pour)])
  let updating = $state(false)
  let looking = $state(false)
  let models = $state<SpeechModel[]>([])
  const readModels = () => api.speechModels().then((m) => (models = m))
  readModels()
  let remover = $state(false)
  const readRemover = () => api.removerReady().then((r) => (remover = r))
  readRemover()
  async function setWatch(on: boolean) {
    if (on && !settings.watch.dir) {
      const dir = await open({ directory: true, title: 'Choose a folder to watch' })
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
  let menu = $state(false)
  api.menuShown().then((on) => (menu = on))

  function move(i: number, by: number) {
    const o = [...settings.order]
    ;[o[i], o[i + by]] = [o[i + by], o[i]]
    settings.order = o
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
  {#snippet actions()}<button class="btn bare" onclick={() => spread(resetLook)}>Reset appearance</button>{/snippet}
  <div class="cols">
    <div class="col">
    <section>
      <h2>Appearance</h2>
      <label class="line"><span>Language</span><select value={settings.language ?? ''} onchange={(e) => { settings.language = (e.currentTarget.value || null) as Language | null; speak(settings.language) }}>
        <option value="">{t('Same as Windows')} ({LANGUAGES[nearest(navigator.languages)]})</option>
        {#each Object.entries(LANGUAGES) as [code, name]}<option value={code} lang={code}>{name}</option>{/each}
      </select></label>
      <fieldset>
        <legend>Style</legend>
        <div class="looks glide ring">
          {#each Object.entries(LOOKS) as [id, l]}
            {const on = $derived(settings.look === id)}
            <button class={['look', `as-${id}`, { here: on }]} aria-pressed={on} title={t(l.about)} onclick={() => { spread(() => { settings.look = id as LookId; settings.round = l.round }); if (settings.sounds) audition(id as LookId) }}>
              <span class="taste"><Jar size={28} level={0.6} look={id as LookId} /><Scissors size={16} look={id} /><Crop size={16} look={id} /></span>
              <span class="called">{t(l.name)}</span>
            </button>
          {/each}
        </div>
        <small class="soft">{t(LOOKS[settings.look].about)}. {settings.look === 'glow' && document.documentElement.dataset.mode === 'light' ? 'Looks best in Dark or OLED.' : 'Changes materials, icons, jars, sounds and movement.'}</small>
      </fieldset>
      <Seg label="Mode" bind:value={() => settings.mode, (m) => spread(() => (settings.mode = m))} options={[['system', 'Auto'], ['light', 'Light'], ['slate', 'Slate'], ['dark', 'Dark'], ['oled', 'OLED']]} />
      {#if settings.mode === 'system'}<small class="soft">Auto follows Windows.</small>{/if}
      <fieldset>
        <legend>Theme</legend>
        <div class="glasses glide ring">
          {#snippet swatch(g: Theme, pick: () => void, black = false)}
            {const on = $derived(theme().id === g.id)}
            <button class={['glass', { on, black }]} aria-pressed={on} style="--h:{g.h};--h2:{g.h2};--c:{g.c};--pour:{g.pour}" onclick={() => spread(() => { pick(); settings.pour = null })}>
              <span class={['pane', { here: on }]}><Jar size={36} level={0.6} /></span>{g.name}
            </button>
          {/snippet}
          {#each GLASSES as id}{@render swatch(look(id), () => { settings.glass = id; settings.oled = null })}{/each}
          <p class="made">OLED themes<small class="soft">Choosing one turns on OLED mode.</small></p>
          {#each OLEDS as id}{@render swatch(look(id), () => { settings.mode = 'oled'; settings.oled = id }, true)}{/each}
        </div>
      </fieldset>
      <fieldset>
        <legend>Accent colour</legend>
        <div class="pours glide ring">
          {#each pours as [c, name]}
            <button class={['dot', { here: picked === c }]} style="background:{c}" aria-label={t(name)} title={t(name)} aria-pressed={picked === c} onclick={() => spread(() => (settings.pour = c === theme().pour ? null : c))}>{#if picked === c}<Check size={16} color="#17120a" strokeWidth={3} />{/if}</button>
          {/each}
          <label class="custom" title="Custom colour"><input class={{ here: !pours.some(([c]) => c === picked) }} type="color" aria-label="Custom colour" value={picked} oninput={(e) => (settings.pour = e.currentTarget.value)} /><span>Custom</span></label>
        </div>
      </fieldset>
      <label class="line"><span>Corner rounding</span><input type="range" min="0" max="18" bind:value={settings.round} style="--at:{(settings.round / 18) * 100}%" /></label>
      <label class="line"><span>Text size</span><input type="range" min="12" max="18" bind:value={settings.text} style="--at:{((settings.text - 12) / 6) * 100}%" /></label>
      <div class="line"><span>Spacing</span><Seg label="Spacing" bind:value={settings.spacing} options={[['cosy', 'Comfortable'], ['compact', 'Compact']]} /></div>
      <label class="line"><span>Icon-only sidebar</span><input class="switch" type="checkbox" role="switch" bind:checked={settings.slim} /></label>
      <label class="line"><span>Animation effects</span><input class="switch" type="checkbox" role="switch" bind:checked={settings.motion} /></label>
      <label class="line"><span>Transparency effects<small class="soft">See-through bars and menus. Off when transparency is off in Windows.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={settings.effects} /></label>
      <label class="line"><span>Performance mode<small class="soft">Simpler effects, for slower PCs. Auto also turns it on while battery saver is on.</small></span><select bind:value={settings.lite}><option value="auto">Auto</option><option value="on">On</option><option value="off">Off</option></select></label>
      <label class="line"><span>Thumbnails<small class="soft">Shows a preview beside each photo, video and PDF.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={settings.previews} /></label>
      <label class="line"><span>Sound effects<small class="soft">Plays on button clicks and when a file is done.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={() => settings.sounds, (on) => { settings.sounds = on; if (on) audition(settings.look) }} /></label>
      {#if settings.sounds}<label class="line"><span>Volume</span><input type="range" min="10" max="100" bind:value={settings.volume} onchange={() => audition(settings.look)} style="--at:{((settings.volume - 10) / 90) * 100}%" /></label>{/if}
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
          {#each settings.order as tool, i (tool)}
            <li>
              <label><input class="switch" type="checkbox" role="switch" checked={!settings.hidden.includes(tool)} disabled={!settings.hidden.includes(tool) && settings.hidden.length === settings.order.length - 1} onchange={(e) => toggle(tool, e.currentTarget.checked)} />{t(NAMES[tool])}</label>
              <button class="btn bare icon" aria-label="Move {t(NAMES[tool])} up" disabled={i === 0} onclick={() => move(i, -1)}><ArrowUp size={16} /></button>
              <button class="btn bare icon" aria-label="Move {t(NAMES[tool])} down" disabled={i === settings.order.length - 1} onclick={() => move(i, 1)}><ArrowDown size={16} /></button>
            </li>
          {/each}
        </ul>
        <label class="line"><span>Start with</span>
          <select bind:value={settings.start}><option value="last">Last used tool</option>{#each settings.order.filter((t) => !settings.hidden.includes(t)) as tool}<option value={tool}>{t(NAMES[tool])}</option>{/each}</select>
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
        <label class="line"><span>Files at once</span><select bind:value={settings.parallel}>{#each [1, 2, 3, 4, 6] as n}<option value={n}>{n}</option>{/each}</select></label>
        {#each models.filter((m) => m.ready) as m}
          <div class="line"><span>{m.id === 'fast' ? 'Speech model (fast)' : 'Speech model (accurate)'}<small class="soft num">{m.mb} MB. Downloads again when needed.</small></span><button class="btn" onclick={() => api.forgetSpeechModel(m.id).then(readModels, (e) => say(String(e), true))}>Remove</button></div>
        {/each}
        {#if remover}<div class="line"><span>Background remover<small class="soft num">44 MB. Downloads again when needed.</small></span><button class="btn" onclick={() => api.forgetRemover().then(readRemover, (e) => say(String(e), true))}>Remove</button></div>{/if}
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
  /* Five modes have to fit at the largest text size. They share the full width anyway. */
  section > :global(.seg > label) { padding-inline: 0.3em; }
  section { display: flex; flex-direction: column; align-items: stretch; gap: calc(1em * var(--gap)); padding: 1.3em 1.4em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); min-width: 0; }
  fieldset { border: 0; margin: 0; padding: 0; min-width: 0; } legend { padding: 0 0 0.5em; font-weight: 500; }
  .looks { display: grid; grid-template-columns: repeat(4, 1fr); gap: 0.6em 0.5em; margin-bottom: 0.5em; } .looks::before { border-radius: var(--round); }
  .look { display: grid; gap: 0.5em; padding: 0.7em 0.2em 0.55em; min-width: 0; border: 1px solid var(--line); border-radius: var(--round); background: var(--sunk); text-align: center; }
  .look:hover { background: color-mix(in oklch, var(--sunk), var(--ink) 5%); } .look:active { scale: 0.97; }
  .taste { display: flex; align-items: center; justify-content: center; gap: 4px; }
  .called { font: 600 1.05em/1.2 var(--display); } .look.here .called { text-decoration: underline; text-decoration-thickness: 2px; text-underline-offset: 4px; text-decoration-color: var(--pour); }
  .as-glass .called, .as-deck .called { font-family: 'Familjen Grotesk Variable', sans-serif; } .as-deck .called { font-family: Bahnschrift, sans-serif; } .as-plain .called { font-family: 'Segoe UI Variable Display', 'Segoe UI', sans-serif; } .as-paper .called { font-family: 'Literata Variable', Georgia, serif; }
  .as-clay .called { font-family: 'Nunito Variable', sans-serif; font-weight: 850; } .as-pixel .called { font-family: 'Jersey 15', sans-serif; font-weight: 400; font-size: 1.35em; line-height: 0.93; } .as-glow .called { font-family: 'Exo 2 Variable', sans-serif; font-weight: 350; }
  .glasses { display: grid; grid-template-columns: repeat(4, 1fr); gap: 0.6em 0.5em; }
  .made { grid-column: 1 / -1; margin-top: 0.3em; font-weight: 500; } .made small { display: block; font-weight: 400; }
  .black { grid-column: span 2; } .glasses .black .pane { background: #000; box-shadow: inset 0 0 0 1.5px oklch(0.55 calc(0.08 * var(--c)) var(--h)); --sunk: #000; }
  .glass { display: grid; gap: 0.4em; justify-items: center; padding: 0 0 0.4em; border: 0; background: none; font-size: 0.93em; }
  .pane { width: 100%; display: grid; place-items: center; padding: 0.6em 0; border-radius: var(--round); background: linear-gradient(118deg, transparent 22%, oklch(1 0 0 / 0.13) 23% 34%, transparent 35% 40%, oklch(1 0 0 / 0.08) 41% 45%, transparent 46%), radial-gradient(90% 80% at 20% 0, oklch(0.54 calc(0.085 * var(--c)) var(--h2)), transparent 80%), radial-gradient(80% 60% at 90% 110%, oklch(0.46 calc(0.08 * var(--c)) var(--h2)), transparent 80%), oklch(0.33 calc(0.056 * var(--c)) var(--h)); box-shadow: inset 1px 1px 0.5px oklch(0.95 0.04 var(--h) / 0.6), inset -1px -1px 1px oklch(0.95 0.04 var(--h) / 0.2), 0 2px 6px #0003; transition: translate 0.35s var(--spring); --sunk: oklch(0.9 0.02 var(--h)); --soft: oklch(0.85 0.02 var(--h)); }
  .glass:active .pane { scale: 0.95; transition-duration: 0.04s; } .dot:active { scale: 0.88; }
  :global([data-solid]) .pane { background: oklch(0.33 calc(0.056 * var(--c)) var(--h)); box-shadow: none; }
  .glass.on { font-weight: 600; } .glasses::before { border-radius: var(--round); outline-width: 2.5px; }
  .pours { display: flex; flex-wrap: wrap; gap: 0.6em; align-items: center; }
  .dot { width: 2.1em; height: 2.1em; padding: 0; border-radius: 50%; border: 0; display: grid; place-items: center; }
  .pours::before { border-radius: 50%; }
  .custom { display: flex; align-items: center; gap: 0.5em; margin-left: 0.3em; }
  input[type='color'] { appearance: none; width: 2.1em; height: 2.1em; padding: 0; border: 1px solid var(--line); border-radius: 50%; background: none; overflow: hidden; }
  input[type='color']::-webkit-color-swatch-wrapper { padding: 0; } input[type='color']::-webkit-color-swatch { border: 0; }
  .line { display: flex; align-items: center; justify-content: space-between; gap: 1em; min-height: 2.2em; }
  .line > span:first-child { flex: none; max-width: 60%; font-weight: 500; }
  .line > input[type='range'] { max-width: 60%; }
  .line :global(.to) { justify-content: flex-end; } .line :global(.to > .soft:first-child) { display: none; }
  dl, dd { margin: 0; } dt { font-weight: 500; } dd { display: flex; gap: 0.3em; } dl .line { min-height: 2em; }
  kbd { min-width: 1.9em; padding: 0.1em 0.5em; border-radius: calc(var(--round) * 0.5); border: 1px solid var(--line); background: var(--surface); box-shadow: 0 2px 0 -0.5px var(--side); font: 500 0.88em/1.6 'Segoe UI Variable Text', 'Segoe UI', sans-serif; text-align: center; }
  .line small { display: block; font-weight: 400; }
  ul { list-style: none; margin: 0; padding: 0; } li { display: flex; align-items: center; padding: calc(0.15em * var(--gap)) 0; }
  li label { display: flex; align-items: center; gap: 0.8em; flex: 1; }
  @media (max-width: 1080px) { .cols { grid-template-columns: 1fr; } }
</style>
