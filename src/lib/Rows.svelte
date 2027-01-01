<script lang="ts">
  // The list of files. New ones drop into place one after another, and the rest close up when one leaves.
  import type { Snippet } from 'svelte'
  import { flip } from 'svelte/animate'
  import { backOut, cubicOut } from 'svelte/easing'
  import type { Job } from './app.svelte'
  import { still } from './feel'
  let { jobs, row }: { jobs: Job[]; row: Snippet<[Job]> } = $props()
  const calm = () => still() || jobs.length > 80
  // Files that arrive together take turns, but never keep anyone waiting.
  let turn = 0
  function arrive(_: Element) {
    if (calm()) return { duration: 0 }
    const wait = Math.min(turn++, 8) * 28
    queueMicrotask(() => setTimeout(() => (turn = 0)))
    return { delay: wait, duration: 240, easing: backOut, css: (t: number, u: number) => `opacity:${Math.min(1, t * 1.6)};transform:translateY(${u * -14}px) scale(${1 - u * 0.03})` }
  }
  const leave = (_: Element) => (calm() ? { duration: 0 } : { duration: 130, easing: cubicOut, css: (t: number, u: number) => `opacity:${t};transform:translateX(calc(var(--way) * ${u * 24}px))` })
</script>

<ul class={{ many: jobs.length > 80 }}>
  {#each jobs as job (job.id)}
    <li in:arrive out:leave animate:flip={{ duration: () => (calm() ? 0 : 200), easing: cubicOut }}>{@render row(job)}</li>
  {/each}
</ul>

<style>
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: calc(0.55em * var(--gap)); }
  li { container: row / inline-size; }
  /* A long list only draws the rows you can see. Short ones don't need it, and it would trim the shadows under their buttons. */
  .many li { content-visibility: auto; contain-intrinsic-height: auto 4.6em; }
</style>
