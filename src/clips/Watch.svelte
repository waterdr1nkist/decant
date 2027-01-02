<script lang="ts">
  // A clip enlarged over the whole window, just to be watched. It grows out of its card and goes back into it. Changing it is one press away, in Viewer.svelte.
  import { onMount, tick, untrack } from 'svelte'
  import { cubicOut } from 'svelte/easing'
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { lang } from '../lang/index.svelte'
  import { ArrowLeft, ArrowRight, Copy, ExternalLink, Play, Scissors, Star, Trash2 } from '../look/icons'
  import Badge from './Badge.svelte'
  import Controls from './Controls.svelte'
  import { api, clock, size } from '../lib/api'
  import { say } from '../lib/app.svelte'
  import { library, look, type Clip, type Look } from '../lib/clips.svelte'
  import { context, type Choice } from '../lib/ContextMenu.svelte'
  import { still } from '../lib/feel'
  import { frame, fill } from '../lib/frame.svelte'
  import { letter } from '../lib/keynames'
  import { settings } from '../lib/settings.svelte'
  import Toasts from '../lib/Toasts.svelte'
  import { next } from './marks'
  let { clip: given, first, last, step, remove, copy, choices }: { clip: Clip; /** There's nothing before it, or after it. */ first: boolean; last: boolean; step: (by: number) => void; remove: () => void; copy: () => void; choices: () => Choice[] } = $props()

  // It's still on screen for a moment after it's been closed, while it goes back into its card.
  let kept = untrack(() => given)
  const clip = $derived((kept = given ?? kept))

  let root = $state<HTMLElement>(), box = $state<HTMLElement>(), video = $state<HTMLVideoElement>()
  let controls = $state<Controls>()
  let about = $state.raw<Look | null>(null)
  let url = $state('')
  let plays = $state(true), playing = $state(false)
  let now = $state(0), long = $state(0), ratio = $state(16 / 9)
  /** Its shape is known, so it can grow into it. */
  let shaped = $state(false)
  const marks = $derived(clip.marks.filter((m) => !long || m.at <= long))

  /** Changes only when the file does, and not each time the folder is read again. */
  const file = $derived(`${clip.path} ${clip.changed}`)
  $effect.pre(() => {
    void file
    return untrack(() => {
      const mine = clip, held = look(mine)
      let gone = false
      about = null; url = ''; plays = true; playing = false; now = long = 0
      held.made.then((l) => { if (gone) return; about = l; long ||= l.info.duration; if (l.info.width && l.info.height) ratio = l.info.width / l.info.height }, () => {}).finally(() => (shaped = true))
      api.allowPreview(mine.path).then(() => { if (!gone) url = convertFileSrc(mine.path) }, () => { if (!gone) plays = false })
      return () => { gone = true; held.done() }
    })
  })
  function begun() {
    if (!video) return
    if (Number.isFinite(video.duration)) long = video.duration
    // A turned phone video is only known to be one by now.
    if (video.videoWidth) ratio = video.videoWidth / video.videoHeight
  }
  let tock = 0
  function run() { cancelAnimationFrame(tock); if (video) now = video.currentTime; if (playing) tock = requestAnimationFrame(run) }
  const toggle = () => { if (video?.paused) void video.play().catch(() => {}); else video?.pause() }
  function seek(to: number) { if (!video) return; now = Math.max(0, Math.min(long, to)); video.currentTime = Math.min(now, long - 0.02) }
  function jump() { const m = next(marks, now); if (m) seek(m.at) }

  // While it plays and nothing is touched, there's only the picture.
  let calm = $state(false)
  let rest: ReturnType<typeof setTimeout>
  function stir() { calm = false; clearTimeout(rest); rest = setTimeout(() => (calm = true), 2200) }

  const shut = () => { library.open = null }
  const edit = () => library.edit(now)
  const full = () => fill(box!).catch(() => {})

  // ---- out of its card, and back into it
  const card = () => [...document.querySelectorAll<HTMLElement>('[data-clip]')].find((c) => c.dataset.clip === clip.path)?.querySelector<HTMLElement>('.shot')
  const inSight = (r?: DOMRect) => !!r && r.bottom > 0 && r.top < innerHeight
  /** What turns one place into the other: how far it is, and how much smaller. */
  const between = (to: DOMRect, from: DOMRect) => ({ x: from.x + from.width / 2 - to.x - to.width / 2, y: from.y + from.height / 2 - to.y - to.height / 2, k: Math.min(from.width / to.width, from.height / to.height) })
  /** Over everything, the sidebar too. It isn't inside its page then, so it doesn't leave along with it by itself. */
  const overWindow = (el: HTMLElement) => { document.body.append(el); return () => el.remove() }
  let come = $state(false)
  onMount(() => {
    stir()
    const before = document.activeElement
    root!.focus({ preventScroll: true })
    void (async () => {
      // Its picture is nearly always there already, from the card.
      for (const end = performance.now() + 80; !shaped && performance.now() < end; ) await new Promise((r) => setTimeout(r, 8))
      await tick()
      come = true
      if (still() || !box) return
      const from = card()?.getBoundingClientRect(), css = getComputedStyle(document.documentElement)
      if (!inSight(from)) { box.animate([{ opacity: 0, scale: 0.94 }, {}], { duration: 200, easing: css.getPropertyValue('--settle') }); return }
      const { x, y, k } = between(box.getBoundingClientRect(), from!)
      box.animate([{ transform: `translate(${x}px, ${y}px) scale(${k})` }, { transform: 'none' }], { duration: 300, easing: css.getPropertyValue('--settle') })
    })()
    return () => {
      clearTimeout(rest); cancelAnimationFrame(tock)
      // The keyboard goes on from where it was, or from the clip that was last looked at.
      const to = card() ?? (before?.isConnected ? before as HTMLElement : null)
      setTimeout(() => { if (!library.open) to?.focus({ preventScroll: true }) })
    }
  })
  function home(el: Element) {
    if (still()) return { duration: 0 }
    const to = library.trim ? undefined : card()?.getBoundingClientRect()
    if (!inSight(to)) return { duration: 120, easing: cubicOut, css: (t: number) => `opacity: ${t}; scale: ${0.97 + 0.03 * t}` }
    const { x, y, k } = between(el.getBoundingClientRect(), to!)
    return { duration: 190, easing: cubicOut, css: (t: number, u: number) => `opacity: ${Math.min(1, t * 5)}; scale: ${1 - (1 - k) * u}; translate: ${x * u}px ${y * u}px` }
  }
  const fade = (_: Element) => ({ duration: still() ? 0 : 170, css: (t: number) => `opacity: ${t}` })

  // A click beside it closes it. One that began on the picture and slipped off doesn't.
  let pressed = false
  const beside = (e: Event) => (e.target as Element).hasAttribute('data-beside')
  function keys(e: KeyboardEvent) {
    const on = e.target as HTMLElement
    if (e.defaultPrevented || e.ctrlKey || e.altKey || document.querySelector('dialog[open]') || document.querySelector(':popover-open')) return
    const k = letter(e), go: Record<string, () => void> = {
      ' ': toggle, ArrowLeft: () => seek(now - (e.shiftKey ? 5 : 1)), ArrowRight: () => seek(now + (e.shiftKey ? 5 : 1)), ']': jump, f: full, m: () => controls?.mute(), e: edit,
      PageUp: () => step(-1), PageDown: () => step(1), Delete: remove, Escape: () => (frame.film ? full() : shut()),
    }
    if (!go[k] || (e.key === ' ' && on.closest('button')) || (e.key.startsWith('Arrow') && on.matches('[type=range]:not(.seek)'))) return
    e.preventDefault()
    stir()
    if (!e.repeat || k.startsWith('Arrow')) go[k]()
  }
  const fail = (e: unknown) => say(String(e), true)
  const when = $derived(new Intl.DateTimeFormat(lang.region, { dateStyle: 'medium', timeStyle: 'short' }).format(clip.at))
  const facts = $derived([clip.game !== clip.name && clip.game, when, long ? clock(long) : '', about && about.info.height ? `${Math.min(about.info.width, about.info.height)}p` : '', about?.info.fps ? `${Math.round(about.info.fps)} fps` : '', size(clip.size)].filter(Boolean).join(' · '))
  const starred = $derived(library.starred(clip))
</script>

<svelte:window onkeydown={keys} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div class={['watch', { come }]} role="dialog" aria-modal="true" aria-label={clip.name} tabindex="-1" bind:this={root} {@attach overWindow} onpointerdown={(e) => (pressed = beside(e) && !e.button)} onclick={(e) => { if (pressed && beside(e)) shut() }}>
  <div class="scrim" data-beside out:fade></div>
  <header data-tauri-drag-region out:fade><button class="btn" title="Back to all clips (Esc)" onclick={shut}><ArrowLeft class="onwards" size={16} />All clips</button></header>
  <div class="room" data-beside>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class={['film', { calm: calm && playing }]} style:--r={ratio} bind:this={box} out:home onoutrostart={() => { root!.style.pointerEvents = 'none'; video?.pause() }} onpointermove={stir} onpointerdown={stir} onpointerleave={() => (calm = true)} onclick={toggle} ondblclick={full} {@attach context(choices)}>
      {#key file}
        {#if about}<img src={about.url} alt="" draggable="false" />{/if}
        {#if url && plays}
          <!-- svelte-ignore a11y_media_has_caption, a11y_autoplay -->
          <video bind:this={video} src={url} volume={settings.clipVolume} autoplay playsinline onloadedmetadata={begun} onplay={() => { playing = true; run() }} onpause={() => { playing = false; run() }} onseeked={run} onerror={() => (plays = false)}></video>
        {/if}
      {/key}
      {#if !plays}<p class="lg-thick">This PC can’t preview this kind of video here.<button class="btn" onclick={(e) => { e.stopPropagation(); api.openFile(clip.path).catch(fail) }}><ExternalLink size={16} />Open in another app</button></p>
      {:else}
        {#if !playing && url}<button class="start" aria-label="Play" onclick={(e) => { e.stopPropagation(); toggle() }}><Play size={32} fill="currentColor" /></button>{/if}
        <Controls bind:this={controls} {playing} {now} {long} {marks} {toggle} {seek} {full} />
      {/if}
    </div>
  </div>
  <div class="hop" data-beside out:fade><button class="btn icon" title="Previous clip (Page Up)" aria-label="Previous clip" disabled={first} onclick={() => step(-1)}><ArrowLeft class="onwards" size={19} /></button>
    <button class="btn icon" title="Next clip (Page Down)" aria-label="Next clip" disabled={last} onclick={() => step(1)}><ArrowRight class="onwards" size={19} /></button></div>
  <div class="under" data-beside out:fade>
    <Badge game={clip.game} size="2.6em" />
    <div class="about"><h2 class="clip">{clip.name}{#if clip.rest}<span class="soft">{clip.rest}</span>{/if}</h2><p class="soft num clip">{facts}</p></div>
    <button class="btn icon" title="Delete clip (Del)" aria-label="Delete clip" onclick={remove}><Trash2 size={17} /></button>
    <button class="btn icon" aria-pressed={starred} title={starred ? 'Remove from favourites' : 'Add to favourites'} aria-label="Favourite" onclick={() => library.star(clip)}><Star size={17} fill={starred ? 'currentColor' : 'none'} /></button>
    <button class="btn icon" title="Copy, to paste in a chat" aria-label="Copy" onclick={copy}><Copy size={17} /></button>
    <button class="btn pour big" title="Trim, mute and share (E)" onclick={edit}><Scissors size={18} />Edit clip</button>
  </div>
  <Toasts />
</div>

<style>
  .watch { position: fixed; z-index: 39; inset: 0; display: flex; flex-direction: column; outline: 0; }
  .scrim { position: absolute; inset: 0; background: color-mix(in oklch, var(--bg) 84%, transparent); backdrop-filter: blur(16px) saturate(1.3); animation: dim 0.2s ease-out; } @keyframes dim { from { opacity: 0; } }
  :global(:is([data-solid], [data-lite])) .scrim { backdrop-filter: none; background: color-mix(in oklch, var(--bg) 95%, transparent); }
  header { position: relative; flex: none; display: flex; align-items: center; height: var(--top); padding-inline: 1.4em var(--keys); animation: dim 0.2s ease-out; }
  /* The picture is as large as it can be in its own shape, with room on both sides to click beside it. */
  .room { position: relative; flex: 1; min-height: 0; margin-inline: 5em; container-type: size; display: grid; place-items: center; }
  .film { position: relative; container: film / inline-size; width: min(100cqw, 100cqh * var(--r)); aspect-ratio: var(--r); overflow: hidden; border-radius: calc(var(--round) * 1.1); background: #0b0c0e; box-shadow: 0 0 0 1px #0003, 0 18px 50px -8px #0009; visibility: hidden; } .come .film { visibility: visible; }
  .film:fullscreen { width: 100vw; height: 100vh; aspect-ratio: auto; border-radius: 0; box-shadow: none; }
  img, video { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; }
  .film > :global(.controls) { transition: opacity 0.18s, translate 0.25s var(--settle); animation: dim 0.25s 0.12s ease-out backwards; }
  .calm > :global(.controls:not(:hover, :has(:focus-visible))) { opacity: 0; translate: 0 6px; transition-duration: 0.35s; } .calm:fullscreen { cursor: none; }
  .start { position: absolute; z-index: 2; inset: 0; margin: auto; display: grid; place-items: center; width: 5em; height: 5em; padding: 0; padding-inline-start: 0.3em; border: 0; border-radius: 50%; background: var(--pour); color: var(--on-pour); box-shadow: var(--shine), 0 4px 22px #0008; transition: scale 0.22s var(--spring); animation: pop 0.22s var(--spring); } @keyframes pop { from { scale: 0.7; opacity: 0; } }
  .start:hover { scale: 1.06; } .start:active { scale: 0.93; transition-duration: 0.04s; }
  .film > p { position: absolute; inset: 0; margin: auto; width: fit-content; height: fit-content; max-width: 84%; display: grid; justify-items: center; gap: 0.9em; padding: 1.2em 1.5em; border-radius: calc(var(--round) + 0.5em); text-align: center; text-wrap: balance; }
  .under { position: relative; flex: none; display: flex; align-items: center; gap: 0.6em; padding: 1em 5em 1.3em; animation: up 0.24s 0.05s var(--settle) backwards; } @keyframes up { from { opacity: 0; translate: 0 10px; } }
  .about { flex: 1; min-width: 0; pointer-events: none; } h2 { font-size: 1.25em; } h2 span { margin-inline-start: 0.35em; font-weight: 400; } .about p { margin-top: 0.15em; }
  /* In the space beside it. They sit in the middle of the window's height, where the picture is. */
  .hop { position: absolute; inset-inline: 0; top: calc(50% - 1.4em); display: flex; justify-content: space-between; padding-inline: 1.1em; pointer-events: none; } .hop .btn { pointer-events: auto; width: 2.8em; min-height: 2.8em; } .hop .btn:disabled { visibility: hidden; }
  .watch > :global(.toasts) { bottom: 10.8em; }
  @media (width < 760px) { .about p, .under > :global(.badge) { display: none; } }
  @media (width < 760px) { .room { margin-inline: 1em; } .under { padding-inline: 1em; } .hop { top: auto; bottom: 1.35em; z-index: 1; justify-content: flex-start; gap: 0.4em; padding-inline: 1em; } .hop .btn { width: 2.4em; min-height: 2.4em; } }
  @media (width < 760px) { .about { margin-inline-start: 5.6em; } }
  @media (width < 620px) { .about { visibility: hidden; } }
</style>
