<script lang="ts">
  // What's said, line by line. Found on this PC, and every word can be corrected.
  import { api, precise, type SpeechModel } from '../lib/api'
  import { Captions, LoaderCircle, MicVocal, X } from '../look/icons'
  import { settings } from '../lib/settings.svelte'
  import { gap, type Edit, type Line } from './edit.svelte'
  let { edit, close }: { edit: Edit; close: () => void } = $props()
  let models = $state<SpeechModel[]>([])
  const model = $derived(models.find((m) => m.id === settings.speech))
  const look = () => api.speechModels().then((m) => (models = m), () => {})
  look()
  /** Clips whose words haven't been looked for yet. */
  const left = $derived(edit.clips.some((c) => { const s = edit.source(c.path); return s && !s.words && s.info.tracks.length }))
  const busy = $derived(edit.busy?.text === 'Transcribing')
  const now = $derived(edit.lines.findLastIndex((l) => l.from <= edit.now + 0.01))
  let list = $state<HTMLElement>()
  $effect(() => { const el = list?.children[now] as HTMLElement | undefined; if (edit.playing && el) list!.scrollTo({ top: el.offsetTop - list!.clientHeight / 2, behavior: 'smooth' }) })
  async function find() { if (await edit.listen()) { look(); if (edit.kind === 'video' && edit.lines.length) edit.captions = true } }
  const text = (l: Line) => l.words.map((w, i) => w.text + (l.words[i + 1] ? gap(w.text, l.words[i + 1].text) : '')).join('')
</script>

<aside>
  <header><h2>{edit.kind === 'video' ? 'Captions' : 'Voices'}</h2><button class="btn bare icon" aria-label="Close" onclick={close}><X size={17} /></button></header>
  {#if busy || (edit.heard && !left)}
    {#if edit.kind === 'video' && !busy}<label class="show"><span><b>Show in the video</b><small class="soft">Each word lights up as it’s spoken.</small></span><input class="switch" type="checkbox" role="switch" bind:checked={edit.captions} /></label>{/if}
  {/if}
  {#if busy}
    <div class="wait"><LoaderCircle size={22} class="spin" /><p>{model && !model.ready ? 'Getting the speech model' : 'Listening for voices'}</p>
      <progress value={edit.busy?.progress ?? undefined} max="1"></progress><button class="btn" onclick={() => edit.stop()}>Cancel</button></div>
  {:else if !edit.heard || left}
    <div class="wait">
      <MicVocal size={26} /><p>Finds every voice and writes down what’s said, on this PC.</p>
      <label>Accuracy<select bind:value={settings.speech}><option value="fast">Fast</option><option value="accurate">Accurate</option></select></label>
      <button class="btn pour" onclick={find}><Captions size={17} />Find voices</button>
      {#if model && !model.ready}<small class="soft">Needs a one-time download of {model.mb} MB.</small>{/if}
    </div>
  {/if}
  {#if edit.heard && !busy}
    {#if !edit.lines.length}<p class="soft none">No voices were found.</p>{/if}
    <div class="list" bind:this={list}>
      {#each edit.lines as l, i (i)}
        <div class={{ now: i === now && edit.now < l.to + 0.4 }}>
          <button class="num" title="Go to this line" onclick={() => (edit.now = l.from)}>{precise(l.from)}</button>
          <input value={text(l)} aria-label="Caption at {precise(l.from)}" spellcheck="false" onfocus={() => { if (!edit.playing) edit.now = l.from }} onchange={(e) => edit.rewrite(l, e.currentTarget.value)} />
        </div>
      {/each}
    </div>
  {/if}
</aside>

<style>
  aside { display: flex; flex-direction: column; min-height: 0; width: 21em; flex: none; border-radius: calc(var(--round) * 1.3); background: var(--surface); border: 1px solid var(--line); overflow: clip; }
  header { display: flex; align-items: center; justify-content: space-between; padding: 0.5em 0.5em 0.3em 1em; } h2 { font-size: 1.15em; }
  .show { display: flex; align-items: center; gap: 1em; padding: 0.2em 1em 0.8em; } .show span { flex: 1; display: grid; } b { font-weight: 600; }
  .wait { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 0.8em; padding: 1em 1.4em 1.4em; text-align: center; text-wrap: balance; }
  .wait label { display: flex; align-items: center; gap: 0.6em; font-weight: 500; }
  progress { width: 100%; height: 6px; appearance: none; border: 0; } progress::-webkit-progress-bar { background: var(--sunk); border-radius: 6px; } progress::-webkit-progress-value { background: var(--pour); border-radius: 6px; transition: width 0.3s; }
  .wait :global(.spin) { animation: turn 1s linear infinite; } @keyframes turn { to { rotate: 360deg; } }
  .none { padding: 1em; text-align: center; }
  .list { flex: 1 1 0; min-height: 0; overflow: auto; position: relative; padding: 0 0.5em 0.6em; }
  .list div { display: flex; align-items: center; gap: 0.3em; border-radius: calc(var(--round) * 0.6); transition: background 0.15s; }
  .list div.now { background: color-mix(in oklch, var(--pour) 20%, transparent); }
  .list button { border: 0; background: none; color: var(--soft); padding: 0.5em 0.4em; font-size: 0.86em; } .list button:hover { color: var(--ink); text-decoration: underline; } .now button { color: var(--ink); }
  .list input { flex: 1; min-width: 0; border: 0; background: none; padding: 0.4em; border-radius: 5px; user-select: text; cursor: text; } .list input:hover { background: color-mix(in oklch, var(--ink) 6%, transparent); } .list input:focus { background: var(--bg); }
</style>
