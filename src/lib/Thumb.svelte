<script lang="ts" module>
  import { api } from './api'
  import { Shelf, turns } from './shelf'
  // Pictures are made two at a time, so a folder of 300 photos doesn't slow the work itself down.
  const made = new Shelf<string>(400, URL.revokeObjectURL)
  const making = turns(2), fetching = turns(4)
  const address = (b: ArrayBuffer, type = '') => URL.createObjectURL(new Blob([b], { type }))
  const local = (path: string) => made.take(path, () => making(async () => address(await api.thumbnail(path), 'image/jpeg')))
  /** From a website, by way of Decant: the page itself may not reach the internet. */
  const remote = (url: string) => made.take(url, () => fetching(async () => address(await api.remoteThumbnail(url))))
  /** Call this after a file is saved over, or its old picture would stay. */
  export const invalidateThumb = (path: string) => made.forget((key) => key.toLowerCase() === path.toLowerCase())
</script>

<script lang="ts">
  /** A small picture of a file. Gone without a trace if there's nothing to show. */
  let { path, url, sure = true }: { path?: string; url?: string | null; sure?: boolean } = $props()
  let src = $state<string | null>(null)
  let none = $state(false)
  function look(el: HTMLElement) {
    let mine: ReturnType<typeof local> | undefined
    const o = new IntersectionObserver(([e]) => {
      if (!e.isIntersecting) return
      o.disconnect()
      mine = url ? remote(url) : local(path!)
      mine.made.then((u) => (src = u), () => (none = true))
    }, { rootMargin: '200px' })
    o.observe(el)
    return () => { o.disconnect(); mine?.done() }
  }
</script>

{#if !none}<span class={['thumb', { wide: url, maybe: !sure && !src }]} {@attach look}>{#if src}<img {src} alt="" draggable="false" onerror={() => (none = true)} />{/if}</span>{/if}

<style>
  .thumb { flex: none; width: 46px; height: 46px; border-radius: calc(var(--round) * 0.7); background: var(--sunk); overflow: hidden; box-shadow: inset 0 0 0 1px var(--line); }
  .wide { width: auto; aspect-ratio: 16 / 9; }
  .maybe { width: 1px; margin-inline-start: calc(-0.9em - 1px); opacity: 0; }
  img { display: block; width: 100%; height: 100%; object-fit: cover; animation: show 0.18s ease-out; }
  @keyframes show { from { opacity: 0; scale: 1.08; } }
</style>
