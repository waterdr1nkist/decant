<script lang="ts">
  // What reads text in pictures. Choosing the one that isn't here yet gets it.
  import { t } from '../lang/index.svelte'
  import { mb, OCR, toGet } from './addon'
  import { addons } from './addons.svelte'
  import { getOcr } from './ocr.svelte'
  import { settings } from './settings.svelte'
  const it = $derived(addons.of(OCR)), going = $derived(addons.going[OCR])
  const size = $derived(it && !it.installed ? mb(toGet(it, addons.all).size) : '')
  async function choose(el: HTMLSelectElement) {
    const to = el.value as typeof settings.reader
    if (to === 'windows' || (await getOcr())) settings.reader = to
    // It was stopped, or there's no internet.
    else el.value = settings.reader
  }
</script>

{#if going && it}<span class="soft num" role="status">{t(going.text)}{going.progress !== null ? ` · ${Math.round(going.progress * 100)}%` : ''}</span><button class="btn" onclick={() => addons.cancel(it)}>Cancel</button>{/if}
<select aria-label="Text recognition" disabled={!!going} value={settings.reader === 'offline' && it?.installed ? 'offline' : 'windows'} onchange={(e) => void choose(e.currentTarget)}>
  <option value="windows">Windows</option><option value="offline">{size ? `Offline OCR (one-time ${size} download)` : 'Offline OCR'}</option>
</select>
