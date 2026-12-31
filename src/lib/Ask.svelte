<script lang="ts">
  // A small dialog. Resolves to true for the main button, false for anything else.
  import type { Snippet } from 'svelte'
  let { title, ok, children, extra }: { title: string; ok: string; children?: Snippet; extra?: Snippet<[(v: string) => void]> } = $props()
  let el = $state<HTMLDialogElement>()
  let answer: (v: string) => void = () => {}
  export function ask() {
    el!.returnValue = ''
    el!.showModal()
    return new Promise<string>((r) => (answer = r))
  }
  const close = (v: string) => el!.close(v)
</script>

<dialog bind:this={el} onclose={() => answer(el!.returnValue)}>
  <form method="dialog">
    <h2>{title}</h2>
    {@render children?.()}
    <div class="row">{@render extra?.(close)}<span></span><button type="button" class="btn" onclick={() => close('')}>Cancel</button><button class="btn pour" value="ok">{ok}</button></div>
  </form>
</dialog>

<style>
  dialog { border: 1px solid var(--line); border-radius: calc(var(--round) * 1.6); background: var(--surface); color: var(--ink); padding: 1.5em; width: min(29em, 90vw); box-shadow: var(--shadow); outline: none; }
  dialog::backdrop { background: #0006; }
  form { display: flex; flex-direction: column; gap: 1em; }
  .row { display: flex; gap: 0.5em; margin-top: 0.4em; } .row span { flex: 1; }
</style>
