<script lang="ts">
  // Decant's logo in the theme's own colours. The liquid rises with the work in progress.
  import { flask } from './flask'
  let { size = 30, level = 0.5 }: { size?: number; level?: number } = $props()
  const uid = $props.id()
</script>

<svg width={size} height={size} viewBox="0 0 512 512" aria-hidden="true">
  <clipPath id={uid}><path transform="rotate(38 256 256)" d={flask} /></clipPath>
  <rect class="back" width="512" height="512" rx="112" />
  <g clip-path="url(#{uid})">
    <rect class="body" width="512" height="512" />
    <g class="liquid" style="transform:translateY({410 - level * 300}px)"><path d="M-300 0q64-34 128 0t128 0 128 0 128 0 128 0 128 0 128 0 128 0v900H-300z" /></g>
  </g>
</svg>

<style>
  svg { flex: none; border-radius: 22%; box-shadow: 0 -1px 1px oklch(0.08 0.03 var(--h) / 0.7), 0 1px 0 var(--lip); }
  .back { fill: oklch(0.2 calc(0.05 * var(--c)) var(--h)); }
  .body { fill: oklch(0.91 calc(0.022 * var(--c)) var(--h)); }
  .liquid { fill: var(--pour); transform-origin: 256px 256px; transition: transform 0.7s var(--settle); }
  path { transition: fill 0.3s; }
</style>
