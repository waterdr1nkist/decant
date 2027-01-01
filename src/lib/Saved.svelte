<script lang="ts">
  // Before and after, as two levels of liquid side by side.
  import { Tween } from 'svelte/motion'
  import { cubicOut } from 'svelte/easing'
  import { size } from './api'
  import { still } from './feel'
  import Jar from './Jar.svelte'
  let { before, after }: { before: number; after: number } = $props()
  const n = Tween.of(() => before - after, { duration: () => (still() ? 0 : 500), easing: cubicOut })
</script>

<div class="saved num" role="img" aria-label="{size(before)} before, {size(after)} after">
  <Jar size={34} level={0.92} /><Jar size={34} level={Math.max(0.04, 0.92 * (after / before))} />
  <span class="clip"><b>{size(Math.max(0, n.current))} saved</b><small class="soft">{size(before)} → {size(after)}</small></span>
</div>

<style>
  .saved { display: flex; align-items: flex-end; gap: 0.35em; min-width: 0; }
  .saved > :global(.jar:first-child) { --pour: color-mix(in oklch, var(--soft) 60%, var(--surface)); }
  span { margin-inline-start: 0.4em; line-height: 1.2; } b { font-weight: 600; } small { display: block; font-size: 0.88em; }
</style>
