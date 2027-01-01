<script lang="ts" module>
  // What can be done with the thing under the pointer, or under the keyboard. There's one menu in the app, and it's filled as it opens.
  // Put {@attach context(() => choices)} on anything. The choices call the same functions as its buttons.
  import type { Component } from 'svelte'
  import { asks, own } from './menu'
  /** One line in it. Null is a line between two groups. */
  export type Choice = { label: string; icon?: Component<{ size?: number }>; /** The keys that do the same, or a size. */ hint?: string; off?: boolean; go: () => unknown } | null
  let open = $state.raw<{ all: Choice[]; x: number; y: number; /** By the keyboard, so that goes to the first choice. */ keys: boolean } | null>(null)
  /** `choices` gets what was clicked, for lists that only need this once. An empty one opens nothing. */
  export function context(choices: (on: Element) => Choice[]) {
    return (el: HTMLElement) => {
      const show = (e: Event, on: Element, at: { x: number; y: number } | null) => {
        if (e.defaultPrevented || own(on)) return
        const all = choices(on)
        if (!all.length) return
        e.preventDefault()
        e.stopPropagation()
        const r = on.getBoundingClientRect()
        open = { all, keys: !at, ...(at ?? { x: Math.max(r.left, 0) + 12, y: Math.min(r.bottom, r.top + 46) - 6 }) }
      }
      const menu = (e: MouseEvent) => show(e, e.target as Element, e.clientX || e.clientY ? { x: e.clientX, y: e.clientY } : null)
      const key = (e: KeyboardEvent) => { if (asks(e)) show(e, e.target as Element, null) }
      el.addEventListener('contextmenu', menu)
      el.addEventListener('keydown', key)
      return () => { el.removeEventListener('contextmenu', menu); el.removeEventListener('keydown', key) }
    }
  }
</script>

<script lang="ts">
  import { untrack } from 'svelte'
  import { lang, t } from '../lang/index.svelte'
  import { say } from './app.svelte'
  import { arrows, within } from './menu'
  let menu = $state<HTMLElement>()
  /** Lines at either end, or two in a row, have nothing to divide. */
  const all = $derived((open?.all ?? []).filter((c, i, a) => c || (i > 0 && a[i - 1] && a.slice(i).some(Boolean))))
  $effect(() => {
    const now = open, el = menu
    if (!now || !el) return
    untrack(() => {
      if (el.matches(':popover-open')) el.hidePopover()
      el.showPopover()
      const at = within(now, { w: el.offsetWidth, h: el.offsetHeight }, { w: innerWidth, h: innerHeight }, lang.rtl)
      Object.assign(el.style, { left: `${at.x}px`, top: `${at.y}px` })
      // The first choice only for someone at the keyboard. With a mouse it would look chosen already.
      ;(now.keys ? el.querySelector<HTMLElement>('button:not(:disabled)') : el)?.focus({ preventScroll: true })
    })
  })
  const close = () => { if (menu?.matches(':popover-open')) menu.hidePopover() }
  function pick(go: () => unknown) {
    close()
    Promise.resolve().then(go).catch((e) => say(String(e), true))
  }
  function keys(e: KeyboardEvent) {
    // Escape is the browser's own. Tab would leave the menu open behind it.
    if (e.key === 'Tab') { e.preventDefault(); close() } else arrows(e)
    e.stopPropagation()
  }
</script>

<svelte:window onblur={close} onresize={close} onwheel={close} />

<div class="menu lg-thick" popover role="menu" tabindex="-1" aria-label="Actions" bind:this={menu} onkeydown={keys} oncontextmenu={(e) => e.preventDefault()}>
  {#each all as c}
    {#if c}{const Icon = $derived(c.icon)}<button role="menuitem" tabindex="-1" disabled={c.off} onclick={() => pick(c.go)}>{#if Icon}<Icon size={16} />{:else}<i></i>{/if}{t(c.label)}{#if c.hint}<small class="num">{c.hint}</small>{/if}</button>
    {:else}<hr />{/if}
  {/each}
</div>

<style>
  /* The pointer says where, in pixels from the left, whichever way the language reads. */
  .menu { position: fixed; position-area: none; margin: 0; max-width: min(26em, 94vw); max-height: 94vh; overflow: hidden auto; outline: 0; }
  i { width: 16px; }
</style>
