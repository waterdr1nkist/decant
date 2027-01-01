<script lang="ts">
  // A moment, typed as 75, 1:15 or 1:02:03.5.
  import { parseTime, precise } from './api'
  let { label, value, title, set }: { label: string; value: number; title?: string; set: (t: number) => void } = $props()
  function typed(el: HTMLInputElement) {
    const t = parseTime(el.value)
    if (t !== null) set(t)
    el.value = precise(value)
  }
</script>

<label>{label}<input class="input num" dir="ltr" value={precise(value)} {title} onchange={(e) => typed(e.currentTarget)} /></label>

<style>
  label { display: flex; align-items: center; gap: 0.5em; font-weight: 500; } input { width: 6.4em; }
</style>
