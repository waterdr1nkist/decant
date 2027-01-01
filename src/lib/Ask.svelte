<script lang="ts">
  // A small dialog. Resolves to true for the main button, false for anything else.
  import type { Snippet } from 'svelte'
  let { title, ok, no: nay = 'Cancel', danger = false, easy = false, off = false, children, extra }: { title: string; ok: string; no?: string; /** It can't be taken back. */ danger?: boolean; /** Nothing's lost by going ahead, so Enter does. */ easy?: boolean; /** Something still has to be filled in. */ off?: boolean; children?: Snippet; extra?: Snippet<[(v: string) => void]> } = $props()
  const name = $props.id()
  let el = $state<HTMLDialogElement>()
  let no = $state<HTMLButtonElement>(), yes = $state<HTMLButtonElement>()
  let answer: (v: string) => void = () => {}
  export function ask() {
    el!.returnValue = ''
    if (el!.open) answer('') // asked again before the last question was answered
    else {
      el!.showModal()
      // Enter shouldn't throw anything away: start on Cancel, unless there's something to type.
      if (!el!.contains(document.activeElement) || !(document.activeElement instanceof HTMLInputElement || document.activeElement instanceof HTMLTextAreaElement)) (easy ? yes : no)?.focus()
    }
    return new Promise<string>((r) => (answer = r))
  }
  const close = (v: string) => el!.close(v)
  /** Takes the question back. */
  export function shut() { if (el!.open) close('') }
</script>

<dialog class="lg-thick" aria-labelledby={name} bind:this={el} onclose={() => answer(el!.returnValue)}>
  <form method="dialog">
    <h2 id={name}>{title}</h2>
    {@render children?.()}
    <div class="row">{@render extra?.(close)}<span></span><button type="button" class="btn" bind:this={no} onclick={() => close('')}>{nay}</button><button class={['btn', danger ? 'harm' : 'pour']} bind:this={yes} disabled={off} value="ok">{ok}</button></div>
  </form>
</dialog>

<style>
  dialog { border-radius: calc(var(--round) * 0.8 + 1.2em); padding: 1.5em; width: min(29em, 90vw); outline: none; animation: open 0.22s var(--spring); }
  dialog::backdrop { background: oklch(0.2 0.02 var(--h) / 0.42); backdrop-filter: blur(5px); }
  :global([data-solid]) dialog::backdrop { backdrop-filter: none; background: #0008; }
  @keyframes open { from { opacity: 0; scale: 0.96; } }
  form { display: flex; flex-direction: column; gap: 1em; }
  .row { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 0.5em; margin-top: 0.4em; } .row span { flex: 1; }
</style>
