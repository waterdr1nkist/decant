<script lang="ts">
  // Points at five things worth knowing and gets out of the way. Escape, Skip or a click outside ends it.
  import { onMount, tick } from 'svelte'
  import { lang, t } from '../lang/index.svelte'
  import { still } from './feel'
  import { layout } from './settings.svelte'
  let { done: over }: { done: () => void } = $props()
  let ended = false
  const done = () => { if (!ended) { ended = true; over() } }
  const EVERY = [
    ['.studio:has(.tray)', 'Clips and recording', 'Turn on instant replay, then save the last moments of a game with one shortcut. Your clips are kept here, sorted by game.'],
    ['nav > .files', 'Every tool is here', 'Pick one to open it. You can also drag files onto a tool, and it opens with them.'],
    ['.seek', 'Find anything', 'Press Ctrl+K and type a few letters to reach any tool, setting, clip or finished file.'],
    ['main .drop', 'Add files any way you like', 'Drop them anywhere in the window, choose them here, or copy them and press Ctrl+V. Your originals are never changed.'],
    ['.tray.end', 'Make it yours', 'Change the style, colours, sounds and tools in Settings. You can also start this tour again from there.'],
  ] as const
  // Only what's on screen. Clips and Record may both be hidden, or there may be no file tools. The page itself is always there for the files.
  const STOPS = EVERY.filter(([where]) => where.startsWith('main') || document.querySelector<HTMLElement>(where)?.checkVisibility())
  let at = $state(0)
  let box = $state({ x: 0, y: 0, w: 0, h: 0 })
  let card = $state<HTMLDialogElement>()
  let size = $state({ w: 0, h: 0 })
  let view = $state({ w: innerWidth, h: innerHeight })
  function measure() {
    view = { w: innerWidth, h: innerHeight }
    let r = document.querySelector(STOPS[at][0])?.getBoundingClientRect()
    // There's no drop zone once files are in, or on a page that never has one. The whole page takes files either way.
    if (!r?.width) r = document.querySelector('main')?.getBoundingClientRect()
    if (r) box = { x: r.x - 5, y: r.y - 5, w: r.width + 10, h: r.height + 10 }
  }
  const end = () => card!.close()
  async function step(by: number) {
    const n = at + by
    if (n < 0) return
    if (n >= STOPS.length) return end()
    at = n
    measure()
    await tick()
    // Back goes on the first stop, and would take the keyboard with it.
    if (!card!.contains(document.activeElement) || document.activeElement === card) card!.querySelector<HTMLElement>('.pour')?.focus()
  }
  /** The tools are in a row, along the top or the bottom. */
  const bar = $derived(layout() !== 'side')
  // Beside what it's about. Some styles have the tools along the top or the bottom, and then it goes under or over them. Always inside the window.
  const spot = $derived.by(() => {
    const after = lang.rtl ? box.x - 16 - size.w : box.x + box.w + 16, beside = (!bar || STOPS[at][0].startsWith('main')) && after > 0 && after + size.w < view.w
    const under = box.y + box.h + 16, over = box.y - 16 - size.h
    const x = beside ? after : box.x + (box.w - size.w) / 2
    const y = beside ? box.y + Math.min(24, box.h / 2) : under + size.h < view.h - 12 ? under : over > 12 ? over : box.y + 20
    return { x: Math.max(12, Math.min(view.w - size.w - 12, x)), y: Math.max(12, Math.min(view.h - size.h - 12, y)) }
  })
  // Closing it puts the keyboard back where it was.
  onMount(() => { measure(); card!.showModal(); card!.querySelector<HTMLElement>('.pour')?.focus(); const again = setTimeout(measure, 300); return () => clearTimeout(again) })
  function keys(e: KeyboardEvent) { const way = lang.rtl ? -1 : 1; if (e.key === 'ArrowRight') step(way); else if (e.key === 'ArrowLeft') step(-way) }
</script>

<svelte:window onresize={measure} />
<div class={['hole', { calm: still() }]} style="left:{box.x}px;top:{box.y}px;width:{box.w}px;height:{box.h}px"></div>
<dialog class="lg-thick" bind:this={card} bind:offsetWidth={size.w} bind:offsetHeight={size.h} style="left:{spot.x}px;top:{spot.y}px" aria-labelledby="tour" onclose={done} onkeydown={keys} onclick={(e) => { if (e.target === card) { const r = card!.getBoundingClientRect(); if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom) end() } }}>
  <h2 id="tour">{t(STOPS[at][1])}</h2>
  <p>{t(STOPS[at][2])}</p>
  <div class="row">
    <span class="dots" aria-label="{at + 1} of {STOPS.length}">{#each STOPS as _, i}<i class={{ on: i === at }}></i>{/each}</span>
    {#if at < STOPS.length - 1}<button class="btn bare" onclick={end}>Skip</button>{/if}
    {#if at}<button class="btn" onclick={() => step(-1)}>Back</button>{/if}
    <button class="btn pour" onclick={() => step(1)}>{at < STOPS.length - 1 ? 'Next' : 'Done'}</button>
  </div>
</dialog>

<style>
  .hole { position: fixed; z-index: 80; border-radius: calc(var(--round) + 6px); box-shadow: 0 0 0 200vmax oklch(0.15 0.02 var(--h) / 0.56), 0 0 0 2px var(--pour); pointer-events: none; transition: left 0.28s var(--settle), top 0.28s var(--settle), width 0.28s var(--settle), height 0.28s var(--settle); animation: dim 0.2s; }
  .calm { transition: none; } @keyframes dim { from { opacity: 0; } }
  dialog { position: fixed; margin: 0; width: min(23em, calc(100vw - 24px)); padding: 1.2em 1.3em 1.1em; border-radius: calc(var(--round) * 0.8 + 0.8em); outline: none; transition: left 0.28s var(--settle), top 0.28s var(--settle); }
  dialog::backdrop { background: none; }
  p { margin: 0.45em 0 1.1em; text-wrap: pretty; } .row { display: flex; align-items: center; gap: 0.4em; } .dots { flex: 1; display: flex; gap: 6px; }
  i { width: 7px; height: 7px; border-radius: 4px; background: var(--line); transition: width 0.22s var(--spring), background 0.15s; } .on { width: 20px; background: var(--pour); }
</style>
