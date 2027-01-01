<script lang="ts">
  // For when Windows can't read a picture: one button that gets what can, and then carries on.
  import { t } from '../lang/index.svelte'
  import { Download } from '../look/icons'
  import { mb, OCR, toGet } from './addon'
  import { addons } from './addons.svelte'
  import { getOcr } from './ocr.svelte'
  let { then }: { then: () => void } = $props()
  const it = $derived(addons.of(OCR)), going = $derived(addons.going[OCR])
  const size = $derived(it && !it.installed ? mb(toGet(it, addons.all).size) : '')
</script>

{#if going && it}<small class="soft num" role="status">{t(going.text)}{going.progress !== null ? ` · ${Math.round(going.progress * 100)}%` : ''}</small><button class="btn" onclick={() => addons.cancel(it)}>Cancel</button>
{:else}<button class="btn pour" title={size ? `A one-time ${size} download. After that it works offline.` : undefined} onclick={async () => { if (await getOcr()) then() }}><Download size={16} />Install Offline OCR{#if size}<small class="num">{size}</small>{/if}</button>{/if}

<style>
  .btn small { font-weight: 500; opacity: 0.85; }
</style>
