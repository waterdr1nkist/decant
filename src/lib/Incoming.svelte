<script lang="ts">
  // Somebody nearby wants to send files. Nothing is saved until the answer is yes, and no answer is a no.
  import { size } from './api'
  import Ask from './Ask.svelte'
  import { near } from './near.svelte'
  import { others } from './near'
  import { Monitor, Smartphone } from '../look/icons'
  import { handheld } from './near'
  let box = $state<Ask>()
  /** Stays while the window closes, so its words don't vanish first. */
  let a = $state.raw(near.ask)
  $effect(() => {
    const now = near.ask
    if (!now) return box!.shut()
    a = now
    void box!.ask().then((v) => near.answer(now, v === 'ok'))
  })
</script>

<Ask bind:this={box} title={a ? `${a.from} wants to send you files` : ''} ok="Accept" no="Decline">
  {#if a}
    <div class="who">{#if handheld(a.kind)}<Smartphone size={18} />{:else}<Monitor size={18} />{/if}<b class="num">{a.count === 1 ? '1 file' : `${a.count} files`} · {size(a.size)}</b><span class="soft num">{a.ip}</span></div>
    <ul>{#each a.names as n, i (i)}<li title={n}>{n}</li>{/each}{#if others(a)}<li class="soft">and {others(a)} more</li>{/if}</ul>
    <p class="soft">Accept only if you know who this is. Nothing you have is replaced.</p>
  {/if}
</Ask>

<style>
  .who { display: flex; align-items: center; gap: 0.6em; } .who span { margin-inline-start: auto; }
  ul { max-height: 11em; overflow: auto; margin: 0; padding: 0.6em 0.9em; list-style: none; border-radius: calc(var(--round) * 0.8); background: var(--sunk); } li { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; line-height: 1.7; }
</style>
