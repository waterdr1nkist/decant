<script lang="ts" module>
  /** What somebody has said yes to downloading. It's fetched with the first job that needs it, and until then they aren't asked twice. */
  const agreed = new Set<string>()
</script>

<script lang="ts">
  // Asks whether the AI or the basic way should be used for something that takes an add-on. Edit video, Edit photos, Convert and the clip viewer all
  // ask the same.
  import { mb, toGet } from './addon'
  import { addons } from './addons.svelte'
  import { api, type How } from './api'
  import { say } from './app.svelte'
  import Ask from './Ask.svelte'
  let id = $state<'slowmo-ai' | 'upscaler'>('upscaler')
  /** There's no graphics card that can help. */
  let bare = $state(false)
  let box = $state<Ask>()
  const size = $derived.by(() => { const a = addons.of(id); return a ? mb(toGet(a, addons.all).size) : '' })
  /** The AI way if it's here or they'd like it, the basic one if not, and nothing if they'd rather not. */
  export async function way(want: typeof id): Promise<How | ''> {
    const [card] = await Promise.all([api.graphicsReady().catch(() => false), addons.refresh()])
    // The upscaler can't do anything without one. New frames can be drawn by the processor, but it takes very long.
    if (!card && want === 'upscaler') { say('AI upscaling needs a graphics card with Vulkan, and none was found. The basic method is used.'); return 'basic' }
    if (addons.has(want)) agreed.delete(want)
    if (card && (addons.has(want) || agreed.has(want))) return 'ai'
    id = want
    bare = !card
    const said = ({ ok: 'ai', basic: 'basic' } as const)[await box!.ask()] ?? ''
    if (said === 'ai' && !addons.has(want)) agreed.add(want)
    return said
  }
  const here = $derived(addons.has(id))
</script>

<Ask bind:this={box} title={id === 'upscaler' ? 'Use AI to upscale?' : 'Use AI to draw new frames?'} ok={here ? 'Use AI model' : 'Download'}>
  {#if id === 'upscaler'}<p>The AI model draws fine detail as it makes the picture larger. The basic method only stretches it.</p>
  {:else}<p>The AI model draws new frames between the ones there are, so movement stays smooth. The basic method shows the same frames for longer.</p>{/if}
  {#if bare}<p>No graphics card that could help was found. Drawing new frames without one is very slow: a few seconds of video can take many minutes.</p>{/if}
  {#if !here}<p class="soft">It’s a one-time {size} download. Your files stay on this PC.</p>{/if}
  {#snippet extra(close)}<button type="button" class="btn" onclick={() => close('basic')}>Use basic method</button>{/snippet}
</Ask>
