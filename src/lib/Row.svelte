<script lang="ts">
  import { t } from '../lang/index.svelte'
  import type { Snippet } from 'svelte'
  import { Copy, ExternalLink, FolderOpen, RotateCcw, X } from '../look/icons'
  import { api, clock, size } from './api'
  import { app, queue, say, type Job } from './app.svelte'
  import { context, type Choice } from './ContextMenu.svelte'
  import { onward } from './tools'
  import Jar from './Jar.svelte'
  import Onward from './Onward.svelte'
  import { settings } from './settings.svelte'
  import Thumb from './Thumb.svelte'
  let { job, label, children, more, retry, note = '' }: { job: Job; label: string; children?: Snippet; more?: Snippet; retry?: () => void; /** Shown while it waits to be started. */ note?: string } = $props()
  const d = $derived(job.detail)
  const wait = (s: number) => (s < 60 ? `${Math.max(5, Math.ceil(s / 5) * 5)} s left` : s < 5400 ? `${Math.round(s / 60)} min left` : `${(s / 3600).toFixed(1)} h left`)
  const left = $derived(job.state === 'running' && job.left !== null && job.text !== 'Cancelling' ? wait(job.left) : '')
  const pictured = $derived(d.path && ['image', 'video', 'pdf', 'audio'].includes(d.kind ?? ''))
  const fail = (e: unknown) => say(String(e), true)
  /** Finished files can be dragged straight into a chat, an email or a folder. */
  function carry(e: DragEvent) {
    e.preventDefault()
    app.carrying = true
    api.dragOut($state.snapshot(job.outputs)).catch(fail).finally(() => (app.carrying = false))
  }
  const open = () => api.openFile(job.outputs[0])
  const copy = () => api.copyFiles($state.snapshot(job.outputs)).then(() => say('Copied. Paste it anywhere with Ctrl+V.'))
  const reveal = (path: string) => api.reveal(path)
  const choices = (): Choice[] => [
    ...(job.outputs.length ? [
      { label: 'Open', icon: ExternalLink, go: open }, { label: 'Copy', icon: Copy, go: copy }, { label: 'Show in folder', icon: FolderOpen, go: () => reveal(job.outputs[0]) },
      null, ...onward($state.snapshot(job.outputs), job.tool),
    ] satisfies Choice[] : d.path ? [{ label: 'Show original in folder', icon: FolderOpen, go: () => reveal(d.path!) }] : []),
    null,
    ...((job.state === 'failed' || job.state === 'cancelled') && retry ? [{ label: 'Try again', icon: RotateCcw, go: retry }] : []),
    job.busy ? { label: 'Cancel', icon: X, go: () => queue.cancel(job) } : { label: 'Remove from list', icon: X, go: () => queue.dismiss(job) },
  ]
  const percent = $derived(job.state === 'running' && job.progress !== null ? `${Math.round(job.progress * 100)}%` : '')
</script>

<div class={['row card', job.state, { more }]} role="group" aria-label={job.name} draggable={job.outputs.length > 0} ondragstart={carry} {@attach context(choices)}>
  <Jar {label} level={job.level} state={job.state} />
  {#if settings.previews}{#if d.thumbnail}<Thumb url={d.thumbnail} />{:else if pictured}<Thumb path={d.path} sure={d.kind !== 'audio'} />{/if}{/if}
  <div class="what">
    <div class="name clip" title={d.path ?? d.url ?? job.name}>{job.name}</div>
    <div class={['sub num clip', { bad: job.state === 'failed' }]} title={job.busy ? '' : t(job.text)}>
      {#if job.state === 'failed'}{t(job.text)}
      {:else if job.busy}{[percent, job.text, left].filter(Boolean).join(' · ')}
      {:else if job.state === 'cancelled'}Cancelled
      {:else if job.state === 'done'}
        {#if job.before !== null && job.after !== null && job.outputs.length}{size(job.before)} → {size(job.after)} · <b>{t(job.text)}</b>{:else}{job.after !== null && job.outputs.length ? `${size(job.after)} · ` : ''}{t(job.text || (job.outputs.length ? 'Done' : ''))}{/if}
      {:else}{[d.size !== undefined && size(d.size), clock(d.duration ?? null), d.badge, note].filter(Boolean).join(' · ')}{/if}
    </div>
    {#if job.state === 'done' && job.before && job.after !== null && job.outputs.length}<div class="shrunk" aria-hidden="true"><i style="--to:{Math.max(0.02, job.after / job.before)}"></i></div>{/if}
  </div>
  {#if !job.busy && job.state !== 'done'}<div class="extra">{@render children?.()}</div>{/if}
  <div class="act">
    {#if job.outputs.length}
      {@render more?.()}
      <Onward paths={job.outputs} from={job.tool} name={job.name} />
      <button class="btn" title="Open" aria-label="Open {job.name}" onclick={() => open().catch(fail)}><ExternalLink size={15} /><span>Open</span></button>
      <button class="btn bare icon" title="Copy" aria-label="Copy {job.name}" onclick={() => copy().catch(fail)}><Copy size={16} /></button>
      <button class="btn" title="Show in folder" aria-label="Show {job.name} in folder" onclick={() => reveal(job.outputs[0]).catch(fail)}><FolderOpen size={16} /><span>Show</span></button>
    {/if}
    {#if (job.state === 'failed' || job.state === 'cancelled') && retry}
      <button class="btn" onclick={retry}><RotateCcw size={15} />Try again</button>
    {/if}
    {#if job.busy}
      <button class="btn" onclick={() => queue.cancel(job)}>Cancel</button>
    {:else}
      <button class="btn bare icon" aria-label="Remove {job.name} from the list" title="Remove from list" onclick={() => queue.dismiss(job)}><X size={17} /></button>
    {/if}
  </div>
</div>

<style>
  .row {
    display: flex; align-items: center; gap: 0.9em; padding-block: calc(0.75em * var(--gap)); padding-inline: 1em 0.8em;
    border-radius: var(--round); background: var(--surface); border: 1px solid var(--line);
  }
  .row[draggable='true'] { cursor: grab; } .row[draggable='true'] .act { cursor: default; }
  .row.failed { background: var(--bad-bg); border-color: transparent; }
  .what { flex: 1; min-width: 6em; }
  .name { font-weight: 600; }
  .sub { color: var(--soft); font-size: 0.93em; }
  .bad { color: var(--bad); white-space: normal; user-select: text; }
  /* What it was, and what it is now, as liquid in a tube. It drains to its new level. */
  .shrunk { height: 6px; max-width: 22em; margin-top: 5px; border-radius: 6px; background: var(--sunk); box-shadow: inset 0 0 0 1px var(--line); overflow: hidden; }
  .shrunk i { display: block; height: 100%; border-radius: inherit; background: var(--pour); transform: translateX(calc(var(--way) * (var(--to) - 1) * 100%)); animation: drain 0.7s 0.15s var(--settle) backwards; }
  @keyframes drain { from { transform: none; } }
  b { color: var(--good); font-weight: 600; }
  /* Buttons keep only their pictures once there's no room for words. */
  @container row (max-width: 34em) { .act :global(.btn > span) { display: none; } }
  @container row (max-width: 50em) { .more .act :global(.btn > span), .act :global(.onward > span) { display: none; } }
  @container row (max-width: 27em) { .row :global(.thumb) { display: none; } }
  .extra, .act { display: flex; align-items: center; gap: 0.5em; }
</style>
