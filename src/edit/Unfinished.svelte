<script lang="ts">
  // Edits that were left unfinished, offered when there's nothing on the timeline.
  import { lang } from '../lang/index.svelte'
  import { X } from '../look/icons'
  import { clock } from '../lib/api'
  import { settings } from '../lib/settings.svelte'
  import Thumb from '../lib/Thumb.svelte'
  import { drafts } from './drafts.svelte'
  import type { Edit } from './edit.svelte'
  let { edit }: { edit: Edit } = $props()
  const mine = $derived(drafts.of(edit))
  const when = $derived(new Intl.DateTimeFormat(lang.region, { weekday: 'short', day: 'numeric', month: 'short', hour: 'numeric', minute: '2-digit' }))
</script>

{#if mine.length}
  <section aria-label="Unfinished edits">
    <h2>Unfinished edits</h2>
    <ul>
      {#each mine as d (d.id)}
        <li class="card">
          {#if settings.previews}<Thumb path={d.data.clips[0].path} sure={d.kind === 'video'} />{/if}
          <div class="what"><div class="name clip" title={d.data.clips[0].path}>{d.name}</div>
            <div class="soft num clip">{#if d.clips === 1}1 clip{:else}{d.clips} clips{/if}{` · ${clock(d.length)} · ${when.format(d.at)}`}</div></div>
          <button class="btn" aria-label="Continue {d.name}" onclick={() => drafts.resume(d)}>Continue</button>
          <button class="btn bare icon" aria-label="Discard {d.name}" title="Discard this edit. Your files aren’t deleted." onclick={() => drafts.discard([d])}><X size={16} /></button>
        </li>
      {/each}
    </ul>
  </section>
{/if}

<style>
  section { flex: none; } h2 { padding: 0.2em 0 0.6em; font-size: 1.1em; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(min(30em, 100%), 1fr)); gap: 0.5em; }
  li { display: flex; align-items: center; gap: 0.8em; padding-block: 0.55em; padding-inline: 0.8em 0.55em; border-radius: var(--round); background: var(--surface); border: 1px solid var(--line); }
  .what { flex: 1; min-width: 4em; } .name { font-weight: 600; } .what .soft { font-size: 0.93em; }
</style>
