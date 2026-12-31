<script lang="ts">
  import type { Snippet } from 'svelte'
  import { FolderOpen, RotateCcw, X } from '@lucide/svelte'
  import { api, clock, size } from './api'
  import { queue, say, type Job } from './app.svelte'
  import Jar from './Jar.svelte'
  let { job, label, children, more, retry }: { job: Job; label: string; children?: Snippet; more?: Snippet; retry?: () => void } = $props()
  const d = $derived(job.detail)
  const percent = $derived(job.state === 'running' && job.progress !== null ? `${Math.round(job.progress * 100)}%` : '')
</script>

<li class={job.state}>
  <Jar {label} level={job.level} state={job.state} />
  <div class="what">
    <div class="name clip" title={d.path ?? d.url ?? job.name}>{job.name}</div>
    <div class={['sub num clip', { bad: job.state === 'failed' }]} title={job.state === 'failed' ? job.text : ''} role="status">
      {#if job.state === 'failed'}{job.text}
      {:else if job.busy}{percent}{percent && job.text ? ' · ' : ''}{job.text}
      {:else if job.state === 'cancelled'}Stopped
      {:else if job.state === 'done'}
        {#if job.before !== null && job.after !== null && job.outputs.length}{size(job.before)} to {size(job.after)} · <b>{job.text}</b>{:else}{job.text || (job.outputs.length ? 'Done' : '')}{/if}
      {:else}{[d.size !== undefined && size(d.size), clock(d.duration ?? null), d.badge].filter(Boolean).join(' · ')}{/if}
    </div>
  </div>
  {#if !job.busy && job.state !== 'done'}<div class="extra">{@render children?.()}</div>{/if}
  <div class="act">
    {#if job.outputs.length}
      {@render more?.()}
      <button class="btn" onclick={() => api.reveal(job.outputs[0]).catch((e) => say(String(e), true))}><FolderOpen size={16} />Show</button>
    {/if}
    {#if (job.state === 'failed' || job.state === 'cancelled') && retry}
      <button class="btn" onclick={retry}><RotateCcw size={15} />Try again</button>
    {/if}
    {#if job.busy}
      <button class="btn" onclick={() => queue.cancel(job)}>Stop</button>
    {:else}
      <button class="btn bare icon" aria-label="Remove {job.name} from the list" title="Remove from list" onclick={() => queue.remove(job)}><X size={17} /></button>
    {/if}
  </div>
</li>

<style>
  li {
    display: flex; align-items: center; gap: 0.9em; padding: calc(0.75em * var(--gap)) 0.8em calc(0.75em * var(--gap)) 1em;
    border-radius: var(--round); background: var(--surface); border: 1px solid var(--line);
  }
  li.failed { background: var(--bad-bg); border-color: transparent; }
  .what { flex: 1; min-width: 6em; }
  .name { font-weight: 600; }
  .sub { color: var(--soft); font-size: 0.93em; }
  .bad { color: var(--bad); white-space: normal; user-select: text; }
  b { color: var(--good); font-weight: 600; }
  .extra, .act { display: flex; align-items: center; gap: 0.5em; }
</style>
