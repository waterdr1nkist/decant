<script lang="ts">
  // A sentence with something in bold in the middle, kept whole so that it can be put in any order: "Press <b>F9</b> to stop."
  let { of }: { of: string } = $props()
  const parts = $derived(of.split(/<\/?b>/))
</script>

{#each parts as p, i}{#if i % 2}<b>{p}</b>{:else}{p}{/if}{/each}
