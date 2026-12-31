<script lang="ts">
  import { ArrowDown, ArrowUp, Check } from '@lucide/svelte'
  import { api } from '../lib/api'
  import { app, say } from '../lib/app.svelte'
  import Jar from '../lib/Jar.svelte'
  import Page from '../lib/Page.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import Seg from '../lib/Seg.svelte'
  import { GLASS, pourColour, resetLook, settings, type Glass, type Tool } from '../lib/settings.svelte'

  const NAMES: Record<Tool, string> = { convert: 'Convert', download: 'Download', compress: 'Compress', pdf: 'Edit PDF' }
  const POURS = [['#f0a81e', 'Amber'], ['#ff8f66', 'Coral'], ['#e8638c', 'Rose'], ['#a98bf5', 'Violet'], ['#5b9dff', 'Blue'], ['#3fbfa3', 'Sea green'], ['#a3c94a', 'Lime']]
  let updating = $state(false)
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
  async function update() {
    updating = true
    try {
      const v = await api.updateDownloader()
      say(v === app.about?.downloader ? 'The downloader is already up to date.' : `Downloader updated to ${v}.`)
      if (app.about) app.about.downloader = v
    } catch (e) { say(String(e), true) } finally { updating = false }
  }
</script>

<Page title="Settings">
  {#snippet actions()}<button class="btn bare" onclick={resetLook}>Reset appearance</button>{/snippet}
  <div class="cols">
    <section>
      <h2>Appearance</h2>
      <Seg label="Mode" bind:value={settings.mode} options={[['system', 'Match Windows'], ['light', 'Light'], ['dark', 'Dark']]} />
      <fieldset>
        <legend>Glass</legend>
        <div class="glasses">
          {#each Object.entries(GLASS) as [key, g]}
            <button class={['glass', { on: settings.glass === key }]} aria-pressed={settings.glass === key} style="--h:{g.h};--c:{g.c};--pour:{g.pour}" onclick={() => { settings.glass = key as Glass; settings.pour = null }}>
              <span class="pane"><Jar size={44} level={0.6} /></span>{g.name}
            </button>
          {/each}
        </div>
      </fieldset>
      <fieldset>
        <legend>Pour</legend>
        <div class="pours">
          {#each POURS as [c, name]}
            <button class="dot" style="background:{c}" aria-label={name} title={name} aria-pressed={pourColour() === c} onclick={() => (settings.pour = c)}>{#if pourColour() === c}<Check size={16} color="#17120a" strokeWidth={3} />{/if}</button>
          {/each}
          <label class="custom" title="Any colour"><input type="color" aria-label="Custom colour" value={pourColour()} oninput={(e) => (settings.pour = e.currentTarget.value)} /><span>Custom</span></label>
        </div>
      </fieldset>
      <label class="line"><span>Corners</span><input type="range" min="0" max="18" bind:value={settings.round} style="--at:{(settings.round / 18) * 100}%" /></label>
      <label class="line"><span>Text size</span><input type="range" min="12" max="18" bind:value={settings.text} style="--at:{((settings.text - 12) / 6) * 100}%" /></label>
      <div class="line"><span>Spacing</span><Seg label="Spacing" bind:value={settings.spacing} options={[['cosy', 'Cosy'], ['compact', 'Compact']]} /></div>
      <label class="line"><span>Slim sidebar</span><input class="switch" type="checkbox" role="switch" bind:checked={settings.slim} /></label>
      <label class="line"><span>Animation</span><input class="switch" type="checkbox" role="switch" bind:checked={settings.motion} /></label>
    </section>
    <div class="right">
      <section>
        <h2>Tools</h2>
        <ul>
          {#each settings.order as t, i (t)}
            <li>
              <label><input class="switch" type="checkbox" role="switch" checked={!settings.hidden.includes(t)} disabled={!settings.hidden.includes(t) && settings.hidden.length === 3} onchange={(e) => toggle(t, e.currentTarget.checked)} />{NAMES[t]}</label>
              <button class="btn bare icon" aria-label="Move {NAMES[t]} up" disabled={i === 0} onclick={() => move(i, -1)}><ArrowUp size={16} /></button>
              <button class="btn bare icon" aria-label="Move {NAMES[t]} down" disabled={i === 3} onclick={() => move(i, 1)}><ArrowDown size={16} /></button>
            </li>
          {/each}
        </ul>
        <label class="line"><span>Open with</span>
          <select bind:value={settings.start}><option value="last">The tool I used last</option>{#each settings.order.filter((t) => !settings.hidden.includes(t)) as t}<option value={t}>{NAMES[t]}</option>{/each}</select>
        </label>
      </section>
      <section>
        <h2>Files</h2>
        <div class="line"><span>Converted</span><SaveTo bind:dir={settings.convertDir} /></div>
        <div class="line"><span>Downloaded</span><SaveTo bind:dir={settings.downloadDir} beside={false} /></div>
        <div class="line"><span>Compressed</span><SaveTo bind:dir={settings.compressDir} /></div>
        <label class="line"><span>Photo quality <b class="num">{settings.imageQuality}</b></span><input type="range" min="40" max="100" bind:value={settings.imageQuality} style="--at:{((settings.imageQuality - 40) / 60) * 100}%" /></label>
        <label class="line"><span>Right-click menu<small class="soft">Convert or compress files straight from Windows. On Windows 11, look under Show more options.</small></span><input class="switch" type="checkbox" role="switch" checked={menu} onchange={(e) => setMenu(e.currentTarget.checked)} /></label>
        <label class="line"><span>Jobs at once</span><select bind:value={settings.parallel}>{#each [1, 2, 3, 4, 6] as n}<option value={n}>{n}</option>{/each}</select></label>
      </section>
      <section>
        <h2>About</h2>
        <p class="soft">Decant {app.about?.version ?? ''} is free and open source. Files never leave this PC.</p>
        <div class="line"><span>Video downloader<small class="soft num">Version {app.about?.downloader ?? ''}. Update it if downloads stop working.</small></span>
          <button class="btn" disabled={updating} onclick={update}>{updating ? 'Updating' : 'Update'}</button></div>
      </section>
    </div>
  </div>
</Page>

<style>
  .cols { display: grid; grid-template-columns: 1fr 1fr; gap: 1.2em; align-items: start; }
  .right { display: grid; gap: 1.2em; }
  section { display: flex; flex-direction: column; align-items: stretch; gap: calc(1em * var(--gap)); padding: 1.3em 1.4em; border-radius: calc(var(--round) * 1.4); background: var(--surface); border: 1px solid var(--line); min-width: 0; }
  fieldset { border: 0; margin: 0; padding: 0; min-width: 0; } legend { padding: 0 0 0.5em; font-weight: 500; }
  .glasses { display: grid; grid-template-columns: repeat(5, 1fr); gap: 0.5em; }
  .glass { display: grid; gap: 0.4em; justify-items: center; padding: 0 0 0.4em; border: 0; background: none; font-size: 0.93em; }
  .pane { width: 100%; display: grid; place-items: center; padding: 0.8em 0; border-radius: var(--round); background: oklch(0.33 calc(0.056 * var(--c)) var(--h)); --sunk: oklch(0.9 0.02 var(--h)); --soft: oklch(0.85 0.02 var(--h)); }
  .glass.on { font-weight: 600; } .glass.on .pane { outline: 2.5px solid var(--focus); outline-offset: 2px; }
  .pours { display: flex; flex-wrap: wrap; gap: 0.6em; align-items: center; }
  .dot { width: 2.1em; height: 2.1em; padding: 0; border-radius: 50%; border: 0; display: grid; place-items: center; }
  .dot[aria-pressed='true'] { outline: 2px solid var(--focus); outline-offset: 2px; }
  .custom { display: flex; align-items: center; gap: 0.5em; margin-left: 0.3em; }
  input[type='color'] { appearance: none; width: 2.1em; height: 2.1em; padding: 0; border: 1px solid var(--line); border-radius: 50%; background: none; overflow: hidden; }
  input[type='color']::-webkit-color-swatch-wrapper { padding: 0; } input[type='color']::-webkit-color-swatch { border: 0; }
  .line { display: flex; align-items: center; justify-content: space-between; gap: 1em; min-height: 2.2em; }
  .line > span:first-child { flex: none; max-width: 60%; font-weight: 500; }
  .line > input[type='range'] { max-width: 60%; }
  .line :global(.to) { justify-content: flex-end; } .line :global(.to > .soft:first-child) { display: none; }
  .line small { display: block; font-weight: 400; }
  ul { list-style: none; margin: 0; padding: 0; } li { display: flex; align-items: center; padding: calc(0.15em * var(--gap)) 0; }
  li label { display: flex; align-items: center; gap: 0.8em; flex: 1; }
  @media (max-width: 1080px) { .cols { grid-template-columns: 1fr; } }
</style>
