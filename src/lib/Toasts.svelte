<script lang="ts">
  // Messages, the newest at the bottom. One with something to click isn't pushed out by the next.
  import { flip } from 'svelte/animate'
  import { cubicOut } from 'svelte/easing'
  import { t } from '../lang/index.svelte'
  import { X } from '../look/icons'
  import { near } from './near.svelte'
  import { hold, toasts, unsay } from './app.svelte'
  import { still } from './feel'
  const leave = (_: Element) => (still() ? { duration: 0 } : { duration: 120, easing: cubicOut, css: (x: number) => `opacity:${x};scale:${0.96 + x * 0.04}` })
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="toasts" onpointerenter={() => hold(true)} onpointerleave={() => hold(false)} onfocusin={() => hold(true)} onfocusout={() => hold(false)}>
  {#if near.coming}
    {const c = $derived(near.coming)}
    <div class="toast lg-thick" role="status" out:leave><span class="num">Receiving from {c.from} · {Math.round(c.progress * 100)}%</span><button class="do" disabled={c.stopping} onclick={() => near.stop()}>Stop</button></div>
  {/if}
  {#each toasts as m (m.id)}
    <div class={['toast lg-thick', { bad: m.bad }]} role={m.bad ? 'alert' : 'status'} out:leave animate:flip={{ duration: still() ? 0 : 160, easing: cubicOut }}>
      <span>{t(m.text)}</span>
      {#if m.action}<button class="do" onclick={() => { const a = m.action!; unsay(m); a.go() }}>{t(m.action.label)}</button>{/if}
      <button aria-label="Dismiss" onclick={() => unsay(m)}><X size={16} /></button>
    </div>
  {/each}
</div>

<style>
  .toasts { position: absolute; z-index: 50; left: 50%; bottom: calc(5.5em + var(--rise, 0px)); translate: -50% 0; display: grid; justify-items: center; gap: 0.5em; width: max-content; max-width: min(36em, 92%); }
  .toast { display: flex; align-items: center; gap: 0.8em; max-width: 100%; padding-block: 0.7em; padding-inline: 1.1em 0.7em; border-radius: calc(var(--round) * 0.7 + 0.5em); animation: rise 0.22s var(--spring); }
  .toast span { white-space: pre-line; user-select: text; }
  .toast.bad { background: color-mix(in oklch, var(--bad-bg) 94%, transparent); color: var(--bad); }
  .toast button { display: grid; place-items: center; border: 0; background: none; padding: 4px; }
  .toast .do { padding: 0.35em 0.9em; border-radius: calc(var(--round) * 0.7); background: var(--gloss), var(--pour); box-shadow: var(--shine); color: var(--on-pour); font-weight: 600; }
  .toast .do:active { translate: 0 1px; box-shadow: var(--latched); }
  @keyframes rise { from { opacity: 0; translate: 0 8px; } }
</style>
