<script lang="ts" generics="T extends { id: number; name: string; length: number }">
  // The pieces of a video or a sound, in the order they're joined.
  import { ArrowLeft, ArrowRight, X } from '@lucide/svelte'
  import { precise } from './api'
  import type { Reel } from './reel.svelte'
  let { reel }: { reel: Reel<T> } = $props()
</script>

<ol class="glide ring">
  {#each reel.all as c, i (c.id)}
    <li class={{ here: c === reel.now }}>
      <button class="pick" aria-current={c === reel.now} onclick={() => (reel.at = i)}><b class="num">{i + 1}</b><span class="clip">{c.name}</span><span class="num soft">{precise(c.length)}</span></button>
      {#if reel.all.length > 1}
        <button class="btn bare icon" aria-label="Move {c.name} earlier" disabled={i === 0} onclick={() => reel.move(i, -1)}><ArrowLeft size={15} /></button>
        <button class="btn bare icon" aria-label="Move {c.name} later" disabled={i === reel.all.length - 1} onclick={() => reel.move(i, 1)}><ArrowRight size={15} /></button>
      {/if}
      <button class="btn bare icon" aria-label="Remove {c.name}" title="Remove" onclick={() => reel.remove(c)}><X size={15} /></button>
    </li>
  {/each}
</ol>

<style>
  ol { list-style: none; margin: 0; padding: 0.3em 0 0; display: flex; flex-wrap: wrap; gap: 0.5em; }
  li { display: flex; align-items: center; max-width: 100%; padding: 0.15em 0.2em 0.15em 0; border: 1px solid var(--line); border-radius: var(--round); background: var(--surface); }
  ol::before { border-radius: var(--round); outline-color: var(--pour); outline-offset: -1px; }
  .pick { display: flex; align-items: center; gap: 0.6em; min-width: 0; min-height: 2.4em; padding: 0 0.4em 0 0.9em; border: 0; background: none; } .pick .clip { max-width: 14em; }
</style>
