<script lang="ts">
  // What's behind E-Ink: the foot of the page, with its number and how far through the book it is, and the way such a screen changes.
  // It can't fade. Specks fill in over a few steps, and what was there before is seen faintly for a moment longer.
  import '@fontsource-variable/literata/index.css'
  import '@fontsource-variable/literata/wght-italic.css'
  import { onMount } from 'svelte'
  import { app } from '../../lib/app.svelte'
  import { lite, still } from '../../lib/feel'
  import { CAPTURE, settings } from '../../lib/settings.svelte'
  import art from './eink.json'
  import { ondone, onpage } from './moves.svelte'

  /** The tools in their order, and Settings as the last page. The number is also the one that Ctrl takes you there with. */
  const shown = $derived<string[]>([...CAPTURE, ...settings.order.filter((t) => !CAPTURE.includes(t))].filter((t) => !settings.hidden.includes(t)))
  const last = $derived(Math.max(1, shown.length)), at = $derived(shown.includes(app.view) ? shown.indexOf(app.view) : last)

  // ---- dots
  const root = document.documentElement, N = 64
  const order = Uint8Array.from(atob(art.order), (c) => c.charCodeAt(0))
  const canvas = document.createElement('canvas'), g = canvas.getContext('2d', { willReadFrequently: true })!
  const picture = (w: number, h: number, colour: string, on: (x: number, y: number) => boolean) => {
    canvas.width = w; canvas.height = h; g.fillStyle = colour; g.fillRect(0, 0, w, h)
    const p = g.getImageData(0, 0, w, h)
    for (let i = 0; i < w * h; i++) if (!on(i % w, (i / w) | 0)) p.data[i * 4 + 3] = 0
    g.putImageData(p, 0, 0)
    return `url(${canvas.toDataURL()})`
  }
  /** A square of specks that `much` of are this colour. */
  const specks = (colour: string, much: number) => picture(N, N, colour, (x, y) => order[y * N + x] < much * 256)
  /** A thin line round something that lies on the page, and its shadow: every other speck. */
  const frame = (colour: string) => picture(70, 70, colour, (x, y) => (x < 64 && y < 64 ? !x || !y || x === 63 || y === 63 : x > 5 && y > 5 && (x + y) % 2 === 0))

  onMount(() => {
    const sheet = new CSSStyleSheet(), main = document.querySelector('main')!
    let now = ''
    function draw() {
      const is = getComputedStyle(root), [ink, bg] = ['--ink', '--bg'].map((v) => is.getPropertyValue(v).trim() || '#000'), k = devicePixelRatio, key = [ink, bg, k].join()
      if (key === now) return
      now = key
      // A speck is a whole number of the screen's own pixels, so it's sharp at any scaling.
      sheet.replaceSync(`:root[data-look='eink'][data-look]{--eink-dot:${Math.max(1, Math.round(k)) / k}px;${[10, 25, 50, 75].map((n) => `--eink-ink-${n}:${specks(ink, n / 100)};`).join('')}${[20, 40, 60, 80].map((n) => `--eink-bg-${n}:${specks(bg, n / 100)};`).join('')}--eink-flip:${specks('#fff', 0.5)};--eink-frame:${frame(ink)}}`)
    }
    draw()
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet]
    const colours = new MutationObserver(draw)
    colours.observe(root, { attributes: true, attributeFilter: ['style', 'data-tone', 'data-mode', 'data-look', 'data-more'] })
    addEventListener('resize', draw)
    // The tools' names are never squeezed. If they don't all fit, the bar shows icons. That's measured again once the typeface is there, which is wider than the one that stands in for it.
    const nav = document.querySelector<HTMLElement>('.frame > nav')!
    function fit() {
      nav.removeAttribute('data-words')
      const files = nav.querySelector('.files'), groups = files ? [...files.querySelectorAll('.group')].map((g) => g.getBoundingClientRect()) : []
      const none = groups.length > 0 && Math.max(...groups.map((g) => g.right)) - Math.min(...groups.map((g) => g.left)) > files!.getBoundingClientRect().width + 1
      if (none) nav.dataset.words = 'none'
      for (const b of nav.querySelectorAll<HTMLElement>('.tray button')) {
        if (none && !b.title) { b.title = b.querySelector('span')?.textContent ?? ''; b.dataset.named = '' } else if (!none && b.dataset.named === '') { b.removeAttribute('title'); delete b.dataset.named }
      }
    }
    const room = new ResizeObserver(fit), names = new MutationObserver(fit)
    room.observe(nav); names.observe(nav, { childList: true, characterData: true, subtree: true })
    void document.fonts.ready.then(fit)
    // The page that was there is put behind the new one, for the moment it takes to clear.
    const pages = new MutationObserver((list) => {
      const old = list.flatMap((m) => [...m.removedNodes]).find((n): n is HTMLElement => n instanceof HTMLElement && n.tagName === 'SECTION')
      if (!old || still() || lite() || document.hidden || old.querySelector('video, iframe') || old.querySelectorAll('*').length > 900) return
      const r = main.getBoundingClientRect()
      ghost!.style.cssText = `left:${r.left}px;top:${r.top}px;width:${r.width}px;height:${r.height}px`
      ghost!.replaceChildren(old)
      ghost!.getAnimations().forEach((a) => a.cancel())
      ghost!.animate([{ opacity: 0.11 }, { opacity: 0.11, offset: 0.55 }, { opacity: 0.05, offset: 0.55 }, { opacity: 0.05 }], 640).onfinish = () => ghost?.replaceChildren()
    })
    pages.observe(main, { childList: true })
    const turned = (e: AnimationEvent) => { if (e.target === main && e.pseudoElement) delete main.dataset.turn }
    main.addEventListener('animationend', turned)
    return () => { clearTimeout(stampAt); room.disconnect(); names.disconnect(); nav.removeAttribute('data-words'); colours.disconnect(); pages.disconnect(); removeEventListener('resize', draw); main.removeEventListener('animationend', turned); delete main.dataset.turn; document.adoptedStyleSheets = document.adoptedStyleSheets.filter((s) => s !== sheet) }
  })

  // ---- turning a page
  let ghost = $state<HTMLElement>(), turns = 0
  onpage(() => {
    if (still()) return
    // Every eighth page the whole screen is wiped, as readers do to get rid of what's left of the pages before. The other times two names take turns, so that it starts anew.
    const main = document.querySelector('main')!
    main.dataset.turn = ++turns % 8 ? (turns % 2 ? 'odd' : 'even') : 'wipe'
  })

  // ---- a job that's done is stamped, beside the title
  let stamp = $state<{ x: number; y: number; n: number } | null>(null)
  let stampAt: ReturnType<typeof setTimeout>
  ondone(() => {
    clearTimeout(stampAt)
    stampAt = setTimeout(() => {
      if (!document.querySelector('main section .jar.done')) return
      const h = document.querySelector('main section > header h1')?.getBoundingClientRect(), more = document.querySelector('main section > header > div')?.getBoundingClientRect()
      if (!h || still()) return
      const rtl = getComputedStyle(root).direction === 'rtl', x = rtl ? h.left - 66 : h.right + 18
      if (more?.width && (rtl ? x < more.right : x + 52 > more.left)) return
      stamp = { x, y: h.top + h.height / 2 - 25, n: (stamp?.n ?? 0) + 1 }
    }, 60)
  })
</script>

<div class="ghost" bind:this={ghost} inert></div>
{#if stamp}{#key stamp.n}<svg class="stamp" onanimationend={() => (stamp = null)} style="left:{stamp.x}px;top:{stamp.y}px" viewBox="0 0 50 50" width="50" height="50"><circle cx="25" cy="25" r="22" stroke-width="2.600" /><circle cx="25" cy="25" r="17.500" stroke-width="1" /><path d="M15.500 25.500l6.500 7 13-15.500" stroke-width="4.600" /></svg>{/key}{/if}
<div class="foot">
  <span class="num">{at + 1}</span>
  <div class="line" style="--at:{at / last}"><i></i>{#each Array(last + 1) as _, n}<b class={{ past: n <= at, now: n === at }} style="inset-inline-start:{(n / last) * 100}%"></b>{/each}</div>
  <span class="num">{last + 1}</span>
</div>

<style>
  .ghost { position: absolute; opacity: 0; overflow: clip; container: page / inline-size; }
  .foot { position: absolute; inset: auto 1.9em 0; height: var(--foot); overflow: clip; display: flex; align-items: center; gap: 1.1em; font-size: 0.9em; color: var(--soft); }
  .foot span:first-child { color: var(--ink); font-weight: 600; } .foot span { min-width: 1.3em; text-align: center; font-variant-numeric: lining-nums tabular-nums; }
  .line { position: relative; flex: 1; height: 9px; background: linear-gradient(var(--edge), var(--edge)) 0 4px / 100% 1px no-repeat; }
  .line i { position: absolute; inset: 3px auto auto 0; inset-inline-start: 0; width: calc(var(--at) * 100%); height: 3px; background: var(--ink); transition: width 0.26s steps(4, end); }
  .line b { position: absolute; top: 1px; width: 1px; height: 7px; margin-inline-start: -0.5px; background: var(--edge); }
  .line b.past { background: var(--ink); } .line b.now { top: 0; width: 9px; height: 9px; margin-inline-start: -4.5px; border-radius: 50%; background: var(--ink); box-shadow: 0 0 0 2px var(--bg); }
  /* Ink from a rubber stamp is never quite even, so some of it is missing. */
  .stamp { position: absolute; fill: none; stroke: var(--ink); stroke-linecap: square; rotate: -11deg; mask: linear-gradient(#000, #000), var(--eink-bg-20) 0 0 / calc(64 * var(--eink-dot)); mask-composite: exclude; image-rendering: pixelated; animation: press 1.5s step-end both; }
  @keyframes press { 0% { opacity: 0.35; scale: 1.3; } 7% { opacity: 1; scale: 1; } 82% { opacity: 0.35; } 92% { opacity: 0.12; } 100% { opacity: 0; } }
  @media (height < 620px) { .foot { display: none; } }
</style>
