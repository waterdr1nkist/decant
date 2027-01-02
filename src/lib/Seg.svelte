<script lang="ts" generics="T extends string | number">
  import { t } from '../lang/index.svelte'
  let { options, value = $bindable(), label }: { options: [T, string][]; value: T; label: string } = $props()
  const name = $props.id()
</script>

<div class="seg glide" role="radiogroup" aria-label={label}>
  {#each options as [v, text]}
    <label class={{ here: value === v }}><input type="radio" {name} value={v} bind:group={value} />{t(text)}</label>
  {/each}
</div>

<style>
  /* It keeps its one line until that's wider than the page itself. */
  .seg { display: inline-flex; flex: none; flex-wrap: wrap; max-width: 100%; padding: 3px; gap: 2px; border-radius: calc(var(--round) * 0.8 + 2px); background: var(--sunk); }
  label { position: relative; transition: color 0.1s, scale 0.22s var(--spring); padding: 0.32em 0.95em; border-radius: calc(var(--round) * 0.7); font-weight: 500; color: var(--soft); white-space: nowrap; text-align: center; flex: 1; }
  label:hover { color: var(--ink); } label:active { scale: 0.95; transition-duration: 0.04s; }
  .here { color: var(--ink); }
  .seg::before {
    border-radius: calc(var(--round) * 0.7);
    background: linear-gradient(oklch(1 0 0 / 0.1), transparent), var(--surface); box-shadow: inset 0 1px 0 var(--lg-rim), 0 0 0 0.5px var(--lg-edge), 0 1px 3px #0003;
  }
  input { position: absolute; opacity: 0; inset: 0; margin: 0; }
  label:has(:focus-visible) { outline: 2px solid var(--focus); outline-offset: 1px; }
</style>
