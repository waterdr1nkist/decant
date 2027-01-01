<script lang="ts">
  // What can be done with a whole list at once. Each button is only there when it would do something.
  import { t } from '../lang/index.svelte'
  import { queue, type Job } from './app.svelte'
  import type { Tool } from './settings.svelte'
  let { tool, retry, can = () => true }: { tool: Tool; retry: (job: Job) => void; /** Whether trying one again could help. */ can?: (job: Job) => boolean } = $props()
  const jobs = $derived(queue.of(tool))
  const busy = $derived(jobs.filter((j) => j.busy).length)
  const lost = $derived(jobs.filter((j) => (j.state === 'failed' || j.state === 'cancelled') && !j.detail.unfit && can(j)))
</script>

{#if lost.length > 1}<button class="btn bare" onclick={() => lost.forEach(retry)}>{t('Try again')} ({lost.length})</button>{/if}
{#if busy > 1}<button class="btn bare" onclick={() => queue.stop(tool)}>Cancel all</button>{/if}
{#if jobs.length > busy}<button class="btn bare" onclick={() => queue.clear(tool)}>Clear list</button>{/if}
