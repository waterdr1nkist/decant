<script lang="ts" generics="T extends string | number">
  let { options, value = $bindable(), label }: { options: [T, string][]; value: T; label: string } = $props()
  const name = $props.id()
</script>

<div class="seg" role="radiogroup" aria-label={label}>
  {#each options as [v, text]}
    <label class={{ on: value === v }}><input type="radio" {name} value={v} bind:group={value} />{text}</label>
  {/each}
</div>

<style>
  .seg { position: relative; anchor-scope: --on; display: inline-flex; padding: 3px; gap: 2px; border-radius: calc(var(--round) * 0.8 + 2px); background: var(--sunk); }
  label { position: relative; padding: 0.32em 0.95em; border-radius: calc(var(--round) * 0.7); font-weight: 500; color: var(--soft); white-space: nowrap; text-align: center; flex: 1; }
  label:hover { color: var(--ink); }
  .on { anchor-name: --on; color: var(--ink); }
  /* One pill that slides to whichever choice is on. */
  .seg::before {
    content: ''; position: absolute; position-anchor: --on; inset: anchor(top) anchor(right) anchor(bottom) anchor(left); border-radius: calc(var(--round) * 0.7);
    background: linear-gradient(oklch(1 0 0 / 0.1), transparent), var(--surface); box-shadow: inset 0 1px 0 var(--lg-rim), 0 0 0 0.5px var(--lg-edge), 0 1px 3px #0003; transition: left 0.35s var(--spring), right 0.35s var(--spring);
  }
  input { position: absolute; opacity: 0; inset: 0; margin: 0; }
  label:has(:focus-visible) { outline: 2px solid var(--focus); outline-offset: 1px; }
</style>
