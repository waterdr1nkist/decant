<script lang="ts">
  import { untrack } from 'svelte'
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { Copy, Star } from '../look/icons'
  import Badge from './Badge.svelte'
  import { api, clock, size } from '../lib/api'
  import { app, say } from '../lib/app.svelte'
  import { context, type Choice } from '../lib/ContextMenu.svelte'
  import { library, look, type Clip, type Look } from '../lib/clips.svelte'
  import { lite, still } from '../lib/feel'
  let { clip, when, chosen, choosing, choose, copy, choices, at, place, of }: { clip: Clip; when: string; chosen: boolean; /** Others are chosen, so a click chooses this one too. */ choosing: boolean; choose: () => void; copy: () => void; choices: () => Choice[]; /** Its row and column. */ at: string; /** Which of how many it is, since only some are on the page. */ place: number; of: number } = $props()
  let about = $state.raw<Look | null>(null)
  let moving = $state('')
  let wait: ReturnType<typeof setTimeout>
  const starred = $derived(library.starred(clip))

  /** Changes only when the file does, and not each time the folder is read again. */
  const file = $derived(`${clip.path} ${clip.changed}`)
  /** Has its picture while it's on screen or nearly, and gives it back after. */
  function seen(el: HTMLElement) {
    void file
    let held: ReturnType<typeof look> | undefined
    const o = new IntersectionObserver((all) => {
      if (!all.at(-1)!.isIntersecting) { held?.done(); held = undefined; about = null; return }
      if (held) return
      const mine = (held = look(untrack(() => clip)))
      // One that failed may still have been on its way to the disk, so it's asked for again next time.
      mine.made.then((l) => { if (held === mine) about = l }, () => { if (held === mine) held = undefined })
    }, { rootMargin: '300px' })
    o.observe(el)
    return () => { o.disconnect(); held?.done(); held = undefined; clearTimeout(wait) }
  }
  /** Plays without sound while the mouse rests on it. */
  function over() {
    if (still() || lite()) return
    wait = setTimeout(() => api.allowPreview(clip.path).then(() => (moving = convertFileSrc(clip.path)), () => {}), 220)
  }
  const away = () => { clearTimeout(wait); moving = '' }
  function carry(e: DragEvent) {
    e.preventDefault()
    away()
    app.carrying = true
    api.dragOut([clip.path]).catch((e) => say(String(e), true)).finally(() => (app.carrying = false))
  }
</script>

<li class={['card', { chosen, choosing }]} style:grid-area={at} aria-posinset={place} aria-setsize={of} data-clip={clip.path} {@attach seen} {@attach context(choices)}>
  <button class="shot" aria-label="Open {clip.name}, {when}" draggable="true" ondragstart={carry} onpointerenter={over} onpointerleave={away}
    onclick={(e) => { if (choosing || e.ctrlKey) choose(); else { away(); library.open = clip.path } }}>
    {#if about}<img src={about.url} alt="" draggable="false" />{/if}
    {#if moving}<video src={moving} muted autoplay loop playsinline onerror={away}></video>{/if}
    {#if about}<span class="long num">{clock(about.info.duration) || '0:00'}</span>{/if}
    {#if clip.marks.length}<span class="marks num" title={clip.marks.length === 1 ? '1 marked moment' : `${clip.marks.length} marked moments`}><i></i>{clip.marks.length}</span>{/if}
  </button>
  <input class="pick" type="checkbox" checked={chosen} aria-label="Select {clip.name}" title="Select" onchange={choose} />
  <button class={['star', { on: starred }]} aria-pressed={starred} aria-label="Favourite {clip.name}" title={starred ? 'Remove from favourites' : 'Add to favourites'} onclick={() => library.star(clip)}><Star size={16} fill={starred ? 'currentColor' : 'none'} /></button>
  <div class="about">
    <Badge game={clip.game} size="2.3em" />
    <div><div class="name clip" title={clip.path}>{clip.name}{#if clip.rest}<span class="soft" style="margin-inline-start:0.35em">{clip.rest}</span>{/if}</div>
      <div class="soft num clip">{[clip.game !== clip.name && clip.game, when, size(clip.size)].filter(Boolean).join(' · ')}</div></div>
    <button class="btn bare icon" title="Copy, to paste in a chat" aria-label="Copy {clip.name}" onclick={copy}><Copy size={16} /></button>
  </div>
</li>

<style>
  li { position: relative; min-width: 0; border-radius: calc(var(--round) * 1.1); background: var(--surface); box-shadow: 0 0 0 1px var(--line); overflow: clip; transition: box-shadow 0.15s, translate 0.22s var(--spring); }
  li:hover { box-shadow: 0 0 0 1px color-mix(in oklch, var(--line), var(--ink) 35%), 0 6px 18px #0003; translate: 0 -2px; }
  li.chosen { box-shadow: 0 0 0 2px var(--pour-line); }
  li:has(.shot:active) { translate: 0 1px; transition-duration: 0.04s; }
  .shot { position: relative; display: block; width: 100%; aspect-ratio: 16 / 9; padding: 0; border: 0; background: #0b0c0e; overflow: hidden; }
  .shot:focus-visible { outline-offset: -3px; }
  img, video { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; animation: show 0.16s ease-out; }
  @keyframes show { from { opacity: 0; } }
  /* On pictures of any colour, so these bring their own background. */
  .long, .star, .marks { position: absolute; background: #0b0c0ed9; color: #fff; border-radius: calc(var(--round) * 0.5); }
  .long { inset-inline-end: 0.55em; bottom: 0.55em; padding: 0.05em 0.45em; font-size: 0.9em; font-weight: 600; }
  .marks { inset-inline-start: 0.55em; bottom: 0.55em; display: flex; align-items: center; gap: 0.35em; padding: 0.05em 0.45em; font-size: 0.9em; font-weight: 600; } .marks i { width: 0.6em; height: 0.75em; background: var(--pour); clip-path: polygon(0 0, 100% 0, 100% 100%, 50% 72%, 0 100%); }
  .star { top: 0.55em; inset-inline-end: 0.55em; display: grid; place-items: center; width: 2.1em; height: 2.1em; padding: 0; border: 0; opacity: 0; transition: opacity 0.12s, scale 0.22s var(--spring); }
  .star:active { scale: 0.88; } .star.on { color: #ffd257; }
  .pick { appearance: none; position: absolute; top: 0.55em; inset-inline-start: 0.55em; width: 2.1em; height: 2.1em; margin: 0; border-radius: calc(var(--round) * 0.5); background: #0b0c0ed9; opacity: 0; transition: opacity 0.12s; }
  .pick::after { content: ''; position: absolute; inset: 0.5em; border: 2px solid #fff; border-radius: calc(var(--round) * 0.3); }
  .pick:checked::after { background: var(--pour); box-shadow: inset 0 0 0 2px #0b0c0e; }
  li:hover :is(.star, .pick), .star.on, .pick:checked, .choosing .pick, :is(.star, .pick):focus-visible { opacity: 1; }
  .about { display: flex; align-items: center; gap: 0.65em; padding-block: 0.55em 0.6em; padding-inline: 0.75em 0.4em; } .about .btn { margin-inline-start: -0.3em; } .about > div { flex: 1; min-width: 0; }
  .name { font-weight: 600; } .name .soft { font-weight: 400; } .about .soft { font-size: 0.93em; }
</style>
