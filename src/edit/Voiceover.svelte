<script lang="ts">
  // Has a script read aloud, for a track of its own.
  import { lang, local } from '../lang/index.svelte'
  import { mb, toGet } from '../lib/addon'
  import { addons } from '../lib/addons.svelte'
  import { api } from '../lib/api'
  import Ask from '../lib/Ask.svelte'
  import { settings } from '../lib/settings.svelte'
  import type { Edit } from './edit.svelte'
  import { learnt, NARRATORS, voiceOr } from './voice'
  let { edit }: { edit: Edit } = $props()
  let box = $state<Ask>()
  /** It stays when the dialog closes, so that one word can be changed and the rest needn't be typed again. */
  let text = $state('')
  let own = $state.raw<{ id: string; name: string; language: string }[]>([])
  const o = $derived(settings.voiceover)
  const voice = $derived(voiceOr(o.voice, own))
  const size = $derived.by(() => { const a = addons.of('voiceover'); return a && addons.known && !a.installed ? mb(toGet(a, addons.all).size) : '' })
  const tongue = (code: string) => { try { return new Intl.DisplayNames([lang.region], { type: 'language' }).of(code) ?? code } catch { return code } }
  export async function open() {
    void addons.refresh()
    api.windowsVoices().then((v) => (own = v), () => {})
    if ((await box!.ask()) === 'ok' && text.trim()) await edit.narrate(text, voice, o.speed)
  }
</script>

<Ask bind:this={box} title="Generate voiceover" ok={size && learnt(voice) ? 'Download and generate' : 'Generate'} off={!/[\p{L}\p{N}]/u.test(text) || !!edit.busy}>
  <!-- svelte-ignore a11y_autofocus -->
  <textarea class="input" rows="7" maxlength="30000" autofocus aria-label="Script" placeholder="Type or paste what should be said." bind:value={text}></textarea>
  <label><span>Voice</span><select value={voice} onchange={(e) => (o.voice = e.currentTarget.value)}>
    <optgroup label={tongue('en-US')}>{#each NARRATORS.American as [id, name]}<option value={id}>{name}</option>{/each}</optgroup>
    <optgroup label={tongue('en-GB')}>{#each NARRATORS.British as [id, name]}<option value={id}>{name}</option>{/each}</optgroup>
    {#if own.length}<optgroup label="Windows voices">{#each own as v (v.id)}<option value={v.id}>{v.name} · {tongue(v.language)}</option>{/each}</optgroup>{/if}
  </select></label>
  <label><span>Speed</span><input type="range" min="0.5" max="2" step="0.05" bind:value={o.speed} ondblclick={() => (o.speed = 1)} style="--at:{((o.speed - 0.5) / 1.5) * 100}%" /><b class="num">{local(String(o.speed))}×</b></label>
  {#if learnt(voice)}<p class="soft">AI voices read English. For other languages, choose a Windows voice.</p>{#if size}<p class="soft">It’s a one-time {size} download. Your files stay on this PC.</p>{/if}{/if}
</Ask>

<style>
  textarea { resize: vertical; min-height: 6em; max-height: 50vh; line-height: 1.45; font: inherit; user-select: text; }
  label { display: flex; align-items: center; gap: 1em; font-weight: 500; } label > span { flex: 1; } label select { max-width: 17em; } label input { width: 12em; } b { min-width: 3.4em; text-align: end; font-weight: 600; }
</style>
