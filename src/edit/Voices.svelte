<script lang="ts">
  // What's said, line by line. Found on this PC, and every word can be corrected.
  import { save as saveAs } from '@tauri-apps/plugin-dialog'
  import { lang, t } from '../lang/index.svelte'
  import { toGet } from '../lib/addon'
  import { addons } from '../lib/addons.svelte'
  import { api, folderOf, precise } from '../lib/api'
  import { app, askGpu, say } from '../lib/app.svelte'
  import { Captions, ChevronDown, FileText, Languages, LoaderCircle, MicVocal, RefreshCw, Scissors, X } from '../look/icons'
  import { settings } from '../lib/settings.svelte'
  import { said, type Edit } from './edit.svelte'
  import { LARGEST, LOOKS, PLACES, SMALLEST, type Look, type Place } from './style'
  let { edit, close }: { edit: Edit; close: () => void } = $props()
  const model = $derived(addons.speech.find((m) => m.id === settings.speech))
  /** Clips whose words haven't been looked for yet. */
  const left = $derived(edit.clips.some((c) => { const s = edit.source(c.path); return s && edit.unheard(c.path) && s.info.tracks.length }))
  askGpu()
  /** What makes it quicker on this PC, if it isn't here yet. */
  const faster = $derived(app.gpu && addons.known && !addons.has('whisper-vulkan') ? addons.of('whisper-vulkan') : undefined)
  const coming = $derived(addons.going['whisper-vulkan'])
  const translating = $derived(edit.busy?.text === 'Translating')
  const busy = $derived(translating || edit.busy?.text === 'Transcribing')
  const now = $derived(edit.lines.findLastIndex((l) => l.from <= edit.now + 0.01))
  let list = $state<HTMLElement>()
  $effect(() => { const el = list?.children[now] as HTMLElement | undefined; if (edit.playing && el) list!.scrollTo({ top: el.offsetTop - list!.clientHeight / 2, behavior: 'smooth' }) })
  /** The choices for how captions look are open. */
  let styling = $state(false)
  /** The choices for listening again are open. */
  let again = $state(false)
  /** The audio track to listen to. Empty picks the microphone if it has one of its own. */
  let track = $state('')
  const own = $derived(edit.tracks.filter((x) => !x.lane))
  async function find() {
    const redo = again && !left
    if (!(await edit.listen(redo, track === '' ? null : +track))) return
    again = false
    if (!redo && edit.kind === 'video' && edit.lines.length) edit.captions = true
  }
  /** In a low window they'd open below what can be seen. */
  const shown = (el: HTMLElement) => el.scrollIntoView({ block: 'nearest', behavior: 'smooth' })
  /** The choices for translating are open. */
  let moving = $state(false)
  const INTO = ['en', 'es', 'fr', 'de']
  const into = $derived(INTO.includes(settings.translateTo) ? settings.translateTo : 'es')
  /** What still has to be downloaded for that, in millions of bytes. English takes the fast speech model. */
  const fetches = $derived.by(() => { const a = addons.of(into === 'en' ? 'whisper-fast' : `translate-en-${into}`); return a && addons.known && (!a.installed || toGet(a, addons.all).also.length) ? Math.round((toGet(a, addons.all).size - (a.installed ? a.size : 0)) / 1e6) : 0 })
  async function translate() {
    if (!(await edit.translate(into, track === '' ? null : +track))) return
    moving = false
    say('Captions translated.', false, { label: 'Undo', go: () => edit.undo() })
  }
  // What the speech model knows, by code.
  const CODES = 'af|ar|az|be|bg|bn|bs|ca|cs|cy|da|de|el|en|es|et|eu|fa|fi|fr|gl|gu|he|hi|hr|hu|hy|id|is|it|ja|ka|kk|km|kn|ko|lo|lt|lv|mk|ml|mn|mr|ms|my|ne|nl|no|pa|pl|pt|ro|ru|si|sk|sl|so|sq|sr|sv|sw|ta|te|th|tl|tr|uk|ur|uz|vi|yi|yo|zh'.split('|')
  const tongues = $derived.by(() => { const n = new Intl.DisplayNames([lang.region], { type: 'language' }); return CODES.map((c) => [c, n.of(c) ?? c]).sort((a, b) => a[1].localeCompare(b[1], lang.region)) })

  async function exportSrt() {
    const first = edit.source(edit.clips[0].path)
    const file = await saveAs({ defaultPath: `${folderOf(first.path)}\\${first.name.replace(/\.[^.]+$/, '')}.srt`, filters: [{ name: t('Subtitles'), extensions: ['srt'] }] })
    if (!file) return
    const at = /\.srt$/i.test(file) ? file : `${file}.srt`
    api.writeText(at, edit.srt).then(() => say('Subtitles saved.', false, { label: 'Show', go: () => void api.reveal(at).catch((e) => say(String(e), true)) }), (e) => say(String(e), true))
  }
  function trim() {
    const n = edit.cutPauses()
    if (n) say(n === 1 ? '1 pause cut out.' : `${n} pauses cut out.`, false, { label: 'Undo', go: () => edit.undo() })
    else say('There are no pauses longer than 1.2 seconds between words.')
  }
</script>

<aside class="card">
  <header><h2>{edit.kind === 'video' ? 'Captions' : 'Voices'}</h2><button class="btn bare icon" aria-label="Close" onclick={close}><X size={17} /></button></header>
  {#if busy || (edit.heard && !left)}
    {#if edit.kind === 'video' && !busy}<label class="show"><span><b>Show in the video</b><small class="soft">{t(LOOKS[edit.style.look].about)}</small></span><input class="switch" type="checkbox" role="switch" bind:checked={edit.captions} /></label>{/if}
    {#if edit.kind === 'video' && !busy && edit.captions}{@render style()}{/if}
  {/if}
  {#if busy}
    <div class="wait"><LoaderCircle size={22} class="spin" /><p>{translating ? t(edit.busy?.note || 'Translating captions') : model && !model.ready ? 'Getting the speech model' : 'Listening for voices'}</p>
      <progress value={edit.busy?.progress ?? undefined} max="1"></progress><button class="btn" onclick={() => edit.stop()}>Cancel</button></div>
  {:else if !edit.heard || left}
    <div class="wait">
      <MicVocal size={26} /><p>Finds every voice and writes down what’s said, on this PC.</p>
      {@render how()}
      <button class="btn pour" onclick={find}><Captions size={17} />Find voices</button>
      {#if model && !model.ready}<small class="soft">Needs a one-time download of {model.mb} MB.</small>{/if}
      {@render speed()}
    </div>
  {:else}
    <div class="do">
      <button class="btn" disabled={!edit.lines.length} title="Cuts out every silence between words that’s longer than 1.2 seconds." onclick={trim}><Scissors size={15} />Trim pauses (&gt;1.2 s)</button>
      <button class="btn" disabled={!edit.lines.length} title="Saves the captions as a subtitle file, with your corrections." onclick={exportSrt}><FileText size={15} />Export .SRT</button>
      <button class="btn" aria-expanded={again} onclick={() => { again = !again; moving = false }}><RefreshCw size={15} />Re-transcribe</button>
      <button class="btn" aria-expanded={moving} disabled={!edit.lines.length} onclick={() => { moving = !moving; again = false }}><Languages size={15} />Translate captions…</button>
    </div>
    {#if moving}<div class="again" {@attach shown}>
      <div class="how">
        <label>Translate into<select value={into} onchange={(e) => (settings.translateTo = e.currentTarget.value)}>{#each INTO as code}<option value={code}>{tongues.find((x) => x[0] === code)?.[1] ?? code}</option>{/each}</select></label>
        {#if into === 'en' && own.length > 1}{@render from()}{/if}
      </div>
      <p class="soft">{into === 'en' ? 'Listens again and writes down in English what’s said, whatever the language.' : 'This translates from English. If the captions are in another language, translate them into English first.'}</p>
      <p class="soft">This replaces the lines below, and your corrections with them. Undo brings them back.</p>
      {#if fetches}<small class="soft">Needs a one-time download of {fetches} MB.</small>{/if}
      <button class="btn pour" disabled={!!edit.busy} onclick={translate}><Languages size={17} />Translate</button>
    </div>{/if}
    {#if again}<div class="again" {@attach shown}>
      {@render how()}
      <p class="soft">This replaces the lines below, and your corrections with them. Undo brings them back.</p>
      {#if model && !model.ready}<small class="soft">Needs a one-time download of {model.mb} MB.</small>{/if}
      <button class="btn pour" onclick={find}><Captions size={17} />Re-transcribe</button>
      {@render speed()}
    </div>{/if}
  {/if}
  {#if edit.heard && !busy}
    {#if !edit.lines.length}<p class="soft none">No voices were found.</p>{/if}
    <div class="list" bind:this={list}>
      {#each edit.lines as l, i (i)}
        <div class={{ now: i === now && edit.now < l.to + 0.4 }}>
          <button class="num" title="Go to this line" onclick={() => (edit.now = l.from)}>{precise(l.from)}</button>
          <input value={said(l)} aria-label="Caption at {precise(l.from)}" spellcheck="false" onfocus={() => { if (!edit.playing) edit.now = l.from }} onchange={(e) => edit.rewrite(l, e.currentTarget.value)} />
          <button class="cut" title="Cut line" aria-label="Cut line at {precise(l.from)}" onclick={() => edit.cutLine(l)}><Scissors size={14} /></button>
        </div>
      {/each}
    </div>
  {/if}
</aside>

{#snippet style()}
  {const s = $derived(edit.style)}
  {const colour = $derived(s.colour || LOOKS[s.look].colour)}
  <div class="style">
    <button class="btn pick" aria-expanded={styling} onclick={() => (styling = !styling)}><span>Caption style</span><b>{t(LOOKS[s.look].name)}</b><ChevronDown size={15} /></button>
    {#if styling}<div class="looks" role="radiogroup" aria-label="Caption style">
      {#each Object.entries(LOOKS) as [k, look] (k)}
        <label class={{ here: s.look === k }} title={look.about}><input type="radio" name="caption-look" value={k} checked={s.look === k} onchange={() => edit.do(() => edit.restyle({ look: k as Look }))} />
          <i class={k} aria-hidden="true" style="--lit:{s.colour || look.colour}"><span>Aa <em>Bb</em></span></i><span>{t(look.name)}</span></label>
      {/each}
    </div>
    <div class="how">
      <label>Position<select value={s.place} onchange={(e) => { const place = e.currentTarget.value as Place; edit.do(() => edit.restyle({ place })) }}>{#each Object.entries(PLACES) as [k, name]}<option value={k}>{t(name)}</option>{/each}</select></label>
      <label>Size<span class="size"><input type="range" min={SMALLEST * 100} max={LARGEST * 100} step="5" value={s.size * 100} onpointerdown={() => edit.hold()} oninput={(e) => edit.restyle({ size: +e.currentTarget.value / 100 })} onchange={() => edit.release()} style="--at:{((s.size - SMALLEST) / (LARGEST - SMALLEST)) * 100}%" /><b class="num soft">{Math.round(s.size * 100)}%</b></span></label>
      <label>Highlight colour<span class="size">{#if s.colour}<button class="link" onclick={(e) => { e.preventDefault(); edit.do(() => edit.restyle({ colour: '' })) }}>Reset</button>{/if}
        <input type="color" value={colour} onclick={() => edit.hold()} oninput={(e) => edit.restyle({ colour: e.currentTarget.value })} onchange={() => edit.release()} onblur={() => edit.release()} /></span></label>
    </div>{/if}
  </div>
{/snippet}
{#snippet from()}<label>Audio track<select bind:value={track}><option value="">Auto</option>{#each own as x, i (x.key)}<option value={String(i)}>{t(x.name)}</option>{/each}</select></label>{/snippet}
{#snippet how()}
  <div class="how">
    <label>Accuracy<select bind:value={settings.speech}><option value="fast">Fast</option><option value="accurate">Accurate</option></select></label>
    {#if own.length > 1}{@render from()}{/if}
    <label>Language<select bind:value={settings.spoken}><option value="auto">Auto</option>{#each tongues as [code, name] (code)}<option value={code}>{name}</option>{/each}</select></label>
  </div>
{/snippet}
{#snippet speed()}
  {#if faster}<div class="fast">
    <span><b>Speed up captions with your graphics card</b><small class="soft">{#if coming}{t(coming.text)}{:else}Needs a one-time download of {Math.round(faster.size / 1e6)} MB.{/if}</small></span>
    {#if coming}<button class="btn" onclick={() => addons.cancel(faster)}>Cancel</button><progress value={coming.progress ?? undefined} max="1"></progress>{:else}<button class="btn" onclick={() => addons.install(faster)}>Download</button>{/if}
  </div>{/if}
{/snippet}

<style>
  aside { display: flex; flex-direction: column; min-height: 0; overflow-y: auto; width: 21em; flex: none; border-radius: calc(var(--round) * 1.3); background: var(--surface); border: 1px solid var(--line); } aside > :global(*) { flex-shrink: 0; }
  header { display: flex; align-items: center; justify-content: space-between; padding-block: 0.5em 0.3em; padding-inline: 1em 0.5em; } h2 { font-size: 1.15em; }
  .show { display: flex; align-items: center; gap: 1em; padding: 0.2em 1em 0.8em; } .show span { flex: 1; display: grid; } b { font-weight: 600; }
  .wait { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 0.8em; padding: 1em 1.4em 1.4em; text-align: center; text-wrap: balance; }
  .how { display: grid; gap: 0.5em; justify-self: stretch; } .how label { display: flex; align-items: center; justify-content: space-between; gap: 0.8em; font-weight: 500; } .how select { max-width: 12em; }
  .style { display: grid; gap: 0.8em; padding: 0 1em 0.9em; } .size { display: flex; align-items: center; gap: 0.6em; } .size input[type='range'] { width: 7.5em; } .size b { min-width: 2.9em; font-weight: 400; text-align: end; }
  .looks { display: grid; grid-template-columns: repeat(3, 1fr); gap: 0.45em; } .looks label { position: relative; display: grid; gap: 0.3em; justify-items: center; align-content: start; padding: 0.3em 0.3em 0.4em; border-radius: calc(var(--round) * 0.8); background: var(--sunk); font-size: 0.82em; text-align: center; line-height: 1.2; transition: scale 0.2s var(--spring), box-shadow 0.15s; }
  .looks label:hover { box-shadow: inset 0 0 0 1px var(--line); } .looks label:active { scale: 0.96; } .looks .here { box-shadow: inset 0 0 0 2px var(--pour); font-weight: 600; } .looks label:has(:focus-visible) { outline: 2px solid var(--focus); outline-offset: 2px; } .looks input { position: absolute; inset: 0; opacity: 0; margin: 0; }
  /* A small piece of video behind a small piece of each. */
  .pick { width: 100%; justify-content: flex-start; } .pick span { flex: 1; text-align: start; } .pick b { font-weight: 600; } .pick :global(svg) { transition: rotate 0.2s var(--spring); } .pick[aria-expanded='true'] :global(svg) { rotate: 180deg; }
  .looks i { justify-self: stretch; display: grid; place-content: center; height: 2.2em; font: 600 1.25em/1 'Segoe UI', sans-serif; color: #fff; border-radius: calc(var(--round) * 0.6); background: linear-gradient(135deg, #51707a, #2c3b44); } .looks em { display: inline-block; font-style: normal; color: var(--lit); }
  .looks .plain em { opacity: 0.5; } .looks .minimal { font-weight: 400; font-size: 1.05em; height: 2.62em; } .looks .minimal em { opacity: 0.35; }
  .looks .pop { font-family: 'Segoe UI Black', 'Segoe UI', sans-serif; font-weight: 900; paint-order: stroke fill; -webkit-text-stroke: 0.2em #000; } .looks .pop em { scale: 1.12; }
  .looks .cinema { paint-order: stroke fill; -webkit-text-stroke: 0.14em #000; letter-spacing: 0.06em; } .looks .box { font-weight: 700; } .looks .box span { padding: 0.25em 0.4em; background: #000000e1; }
  .fast { display: flex; flex-wrap: wrap; align-items: center; gap: 0.6em 0.8em; padding: 0.7em 0.8em; border-radius: var(--round); background: var(--sunk); text-align: start; align-self: stretch; } .fast span { flex: 1 1 9em; display: grid; } .again .fast { background: var(--surface); }
  .do { display: flex; flex-wrap: wrap; gap: 0.45em; padding: 0.1em 1em 0.8em; }
  .again { display: grid; gap: 0.7em; margin: 0 1em 0.8em; padding: 0.8em; border-radius: var(--round); background: var(--sunk); } .again .btn { justify-self: start; }
  progress { width: 100%; height: 6px; appearance: none; border: 0; } progress::-webkit-progress-bar { background: var(--sunk); border-radius: 6px; } progress::-webkit-progress-value { background: var(--pour); border-radius: 6px; transition: width 0.3s; }
  .wait :global(.spin) { animation: turn 1s linear infinite; } @keyframes turn { to { rotate: 360deg; } }
  .none { padding: 1em; text-align: center; }
  .list { flex: 1 1 0; min-height: 9em; overflow: auto; position: relative; padding: 0 0.5em 0.6em; }
  .list div { display: flex; align-items: center; gap: 0.3em; border-radius: calc(var(--round) * 0.6); transition: background 0.15s; }
  .list div.now { background: color-mix(in oklch, var(--pour) 20%, transparent); }
  .list button { border: 0; background: none; color: var(--soft); padding: 0.5em 0.4em; font-size: 0.86em; } .list button:hover { color: var(--ink); text-decoration: underline; } .now button { color: var(--ink); }
  .list .cut { display: grid; place-items: center; padding: 0.5em; border-radius: 5px; } .list .cut:hover { color: var(--hot); }
  .list input { flex: 1; min-width: 0; border: 0; background: none; padding: 0.4em; border-radius: 5px; user-select: text; cursor: text; } .list input:hover { background: color-mix(in oklch, var(--ink) 6%, transparent); } .list input:focus { background: var(--bg); }
</style>
