<script lang="ts">
  // The first time Decant opens: four short steps, each of which can be skipped. Everything takes effect at once, so the window itself is the preview.
  import { onMount, tick } from 'svelte'
  import { LANGUAGES, nearest, speak, t, type Language } from '../lang/index.svelte'
  import { Check } from '../look/icons'
  import { audition } from '../look/sound'
  import { api } from './api'
  import { NAMES, say } from './app.svelte'
  import Appearance from './Appearance.svelte'
  import Jar from './Jar.svelte'
  import Logo from './Logo.svelte'
  import { PROFILES } from './order'
  import { CAPTURE, settings, type Tool } from './settings.svelte'
  let { icons, done }: { icons: Record<Tool, typeof Check>; done: (tour: boolean) => void } = $props()
  const TITLES = ['Welcome to Decant', 'Choose how it looks', 'Choose your tools', 'A few extras']
  let el = $state<HTMLDialogElement>()
  let at = $state(0)
  let menu = $state(false)
  let tour = false
  api.menuShown().then((on) => (menu = on), () => {})
  const close = (show = false) => { tour = show; el!.close() }
  const shown = (tool: Tool) => !settings.hidden.includes(tool)
  const few = $derived(settings.hidden.length === settings.order.length - 1)
  function hide(tools: Tool[]) { settings.hidden = tools; if (settings.start !== 'last' && tools.includes(settings.start)) settings.start = 'last' }
  const flip = (tool: Tool) => hide(shown(tool) ? [...settings.hidden, tool] : settings.hidden.filter((x) => x !== tool))
  const groups = $derived([['Capture', CAPTURE], ['Files', settings.order.filter((x) => !CAPTURE.includes(x))]] as [string, Tool[]][])
  /** The next step is read from its name, and the keyboard goes on from there. */
  async function step(to: number) { at = to; await tick(); el!.querySelector<HTMLElement>('#setup')?.focus() }
  async function setMenu(on: boolean) { menu = on; await api.showMenu(on).catch((e) => say(String(e), true)); menu = await api.menuShown() }
  onMount(() => { el!.showModal(); el!.querySelector<HTMLElement>('footer .pour')?.focus() })
</script>

<dialog bind:this={el} onclose={() => done(tour)} aria-labelledby="setup">
  <header>
    <span class="dots" aria-label="Step {at + 1} of {TITLES.length}">{#each TITLES as _, i}<i class={{ on: i <= at }}></i>{/each}</span>
    <button class="btn bare" onclick={() => close()}>Skip setup</button>
  </header>
  {#key at}
    <div class="step">
      {#if at === 0}
        <div class="hello"><div class="glass"><Logo level={0.5} working height="62px" /></div>
          <h2 id="setup" tabindex="-1">{t(TITLES[0])}</h2>
          <p class="soft">Convert, download, compress, edit and record. Your files never leave this PC.</p>
          <label><span>Language</span><select value={settings.language ?? ''} onchange={(e) => { settings.language = (e.currentTarget.value || null) as Language | null; speak(settings.language) }}>
            <option value="">{t('Same as Windows')} ({LANGUAGES[nearest(navigator.languages)]})</option>
            {#each Object.entries(LANGUAGES) as [code, name]}<option value={code} lang={code}>{name}</option>{/each}
          </select></label></div>
      {:else if at === 1}
        <h2 id="setup" tabindex="-1">{t(TITLES[1])}</h2><p class="soft">Try a few. The window changes as you pick.</p>
        <Appearance few />
      {:else if at === 2}
        <h2 id="setup" tabindex="-1">{t(TITLES[2])}</h2><p class="soft">Hide the ones you won’t use. You can bring them back in Settings.</p>
        <div class="profiles" role="group" aria-label="Start from">{#each PROFILES as [name, shows] (name)}
          <button class="btn" aria-pressed={settings.order.every((x) => shown(x) === shows.includes(x))} onclick={() => hide(settings.order.filter((x) => !shows.includes(x)))}>{t(name)}</button>
        {/each}</div>
        {#each groups as [name, tools] (name)}<h3>{t(name)}</h3><div class="tools" role="group" aria-label={t(name)}>{#each tools as tool (tool)}{const Icon = $derived(icons[tool])}
          <button class={{ on: shown(tool) }} aria-pressed={shown(tool)} disabled={shown(tool) && few} onclick={() => flip(tool)}><Icon size={20} /><span class="clip">{t(NAMES[tool])}</span>{#if shown(tool)}<Check size={15} strokeWidth={3} />{/if}</button>
        {/each}</div>{/each}
      {:else}
        <h2 id="setup" tabindex="-1">{t(TITLES[3])}</h2><p class="soft">All of these are optional, and all of them are in Settings.</p>
        <div class="extras">
          <label><Jar size={38} level={settings.clips.on ? 0.85 : 0.2} state={settings.clips.on ? 'running' : 'ready'} /><span>Instant replay<small class="soft">{`Keeps the last ${settings.clips.seconds} seconds of your screen ready. Press ${settings.keys.save} in any game or app to save them.`}</small></span><input class="switch" type="checkbox" role="switch" bind:checked={settings.clips.on} /></label>
          <label><span>Right-click menu<small class="soft">Adds Convert, Compress and Edit to File Explorer.</small></span><input class="switch" type="checkbox" role="switch" checked={menu} onchange={(e) => setMenu(e.currentTarget.checked)} /></label>
          <label><span>Sound effects<small class="soft">Soft clicks and typing sounds that match your style.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={() => settings.sounds, (on) => { settings.sounds = on; if (on) audition(settings.look) }} /></label>
        </div>
      {/if}
    </div>
  {/key}
  <footer>
    {#if at}<button class="btn" onclick={() => step(at - 1)}>Back</button>{/if}<span></span>
    {#if at < TITLES.length - 1}<button class="btn pour big" onclick={() => step(at + 1)}>{at ? 'Next' : 'Set up'}</button>
    {:else}<button class="btn big" onclick={() => close()}>Start using Decant</button><button class="btn pour big" onclick={() => close(true)}>Show me around</button>{/if}
  </footer>
</dialog>

<style>
  dialog { width: min(45em, calc(100vw - 32px)); height: min(39em, calc(100vh - 32px)); padding: 0; border: 1px solid var(--line); border-radius: calc(var(--round) + 0.9em); background: var(--surface); color: var(--ink); box-shadow: 0 24px 70px #0006; outline: none; animation: open 0.26s var(--spring); }
  dialog[open] { display: flex; flex-direction: column; }
  dialog::backdrop { background: oklch(0.2 0.02 var(--h) / 0.34); }
  @keyframes open { from { opacity: 0; scale: 0.97; } }
  header, footer { flex: none; display: flex; align-items: center; gap: 0.6em; padding-block: 0.9em; padding-inline: 1.7em 1.1em; } footer { padding: 0.9em 1.2em 1.1em; border-top: 1px solid var(--line); } footer span { flex: 1; }
  .dots { flex: 1; display: flex; gap: 6px; } i { width: 30px; height: 5px; border-radius: 3px; background: var(--line); transition: background 0.2s; } i.on { background: var(--pour); }
  .step { flex: 1; min-height: 0; overflow: auto; padding: 0.2em 1.7em 1.2em; display: flex; flex-direction: column; gap: 0.95em; animation: in 0.2s var(--settle); } @keyframes in { from { opacity: 0; translate: calc(var(--way) * 14px) 0; } }
  .step > h2 { font-size: 1.7em; } h2:focus { outline: none; } h3 { font: 600 1em/1.3 var(--ui); color: var(--soft); margin: 0.2em 0 -0.6em; }
  .profiles { display: flex; flex-wrap: wrap; gap: 0.55em; } .step > h2 + p { margin: -0.9em 0 0; }
  .hello { margin: auto; display: grid; justify-items: center; gap: 0.9em; text-align: center; } .hello h2 { font-size: 2em; margin-top: 0.4em; } .hello p { max-width: 30em; margin: 0; text-wrap: balance; }
  .glass { padding: 2em 2.6em; border-radius: calc(var(--round) + 1.2em); background: radial-gradient(14em 10em at 10% -5%, var(--lit), transparent 75%), var(--glass); }
  .hello label { display: flex; align-items: center; gap: 0.8em; margin-top: 0.5em; font-weight: 500; }
  .tools { display: grid; grid-template-columns: repeat(auto-fill, minmax(12.5em, 1fr)); gap: 0.5em; }
  .tools button { display: flex; align-items: center; gap: 0.6em; min-width: 0; height: 2.7em; padding: 0 0.8em; border: 1px solid var(--edge); border-radius: var(--round); background: none; color: var(--soft); text-align: start; transition: background 0.12s, color 0.12s, scale 0.2s var(--spring); }
  .tools button:hover { background: var(--sunk); } .tools button:active { scale: 0.97; } .tools .on { color: var(--ink); background: var(--sunk); font-weight: 500; } .tools .clip { flex: 1; } .tools .on :global(svg:last-child) { color: var(--good); }
  .extras { display: grid; } .extras label { display: flex; align-items: center; gap: 1.1em; padding: 1.1em 0; border-top: 1px solid var(--line); font-weight: 500; } .extras label:first-child { border: 0; padding-top: 0.2em; } .extras span { flex: 1; } small { display: block; font-weight: 400; max-width: 34em; }
</style>
