<script lang="ts" module>
  import { api } from './api'
  // Pictures are made two at a time, so a folder of 300 photos doesn't slow the work itself down.
  const made = new Map<string, Promise<string>>()
  const line: (() => void)[] = []
  let busy = 0
  function pump() { while (busy < 2 && line.length) { busy++; line.pop()!() } } // newest first: that's what's on screen
  function picture(path: string) {
    let p = made.get(path)
    if (!p) {
      p = new Promise<string>((ok, no) => line.push(() => api.thumbnail(path).then((b) => ok(URL.createObjectURL(new Blob([b], { type: 'image/jpeg' }))), no).finally(() => { busy--; pump() })))
      made.set(path, p)
      if (made.size > 400) { const [old, url] = made.entries().next().value!; made.delete(old); url.then(URL.revokeObjectURL, () => {}) }
      pump()
    }
    return p
  }
</script>

<script lang="ts">
  /** A small picture of a file. Gone without a trace if there's nothing to show. */
  let { path, url, sure = true }: { path?: string; url?: string | null; sure?: boolean } = $props()
  let src = $state<string | null>(null)
  let none = $state(false)
  function look(el: HTMLElement) {
    if (url) { src = url; return }
    const o = new IntersectionObserver(([e]) => {
      if (!e.isIntersecting) return
      o.disconnect()
      picture(path!).then((u) => (src = u), () => (none = true))
    }, { rootMargin: '200px' })
    o.observe(el)
    return () => o.disconnect()
  }
</script>

{#if !none}<span class={['thumb', { wide: url, maybe: !sure && !src }]} {@attach look}>{#if src}<img {src} alt="" draggable="false" onerror={() => (none = true)} />{/if}</span>{/if}

<style>
  .thumb { flex: none; width: 46px; height: 46px; border-radius: calc(var(--round) * 0.7); background: var(--sunk); overflow: hidden; box-shadow: inset 0 0 0 1px var(--line); }
  .wide { width: auto; aspect-ratio: 16 / 9; }
  .maybe { width: 1px; margin-left: calc(-0.9em - 1px); opacity: 0; }
  img { display: block; width: 100%; height: 100%; object-fit: cover; animation: show 0.18s ease-out; }
  @keyframes show { from { opacity: 0; scale: 1.08; } }
</style>
