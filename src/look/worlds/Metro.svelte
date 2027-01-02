<script lang="ts">
  // The station behind the page: its wall, and the line painted along it in the colour of the tool's own line. While files are being worked on, a train goes
  // from one end of it to the other, and when they're done a whole one passes through. Drawn by scripts/worlds/metro.mjs, in the colours of metro.css.
  import { onMount, untrack } from 'svelte'
  import { app, queue } from '../../lib/app.svelte'
  import { ink, type Art } from './ink'
  import { ondone, onpage } from './moves.svelte'
  import drawn from './metro.json'

  const root = document.documentElement
  onMount(() => ink(drawn.art as unknown as Art, { tile: '--tile', joint: '--joint', gleam: '--gleam', shade: '--shade', edge: '--edge', surface: '--surface', pour: '--pour', onpour: '--on-pour', signal: '--signal' }, () => '0px'))

  // ---- which line you're on. The page's sign, its cards and the train all take their colour from what this puts on the document.
  const LINES: Record<string, string> = { clips: 'main', record: 'main', video: 'two', sound: 'two', photo: 'two', pdf: 'two', rename: 'three', history: 'three', settings: 'depot' }
  let line = $state('one'), before = $state('one'), wash = $state<HTMLElement>()
  $effect.pre(() => {
    const at = app.view
    untrack(() => {
      // Tools in an order of somebody's own have no groups, so they're all on one line.
      const own = LINES[at] ?? 'one', now = own !== 'main' && own !== 'depot' && document.querySelector('nav') && !document.querySelector('nav .head') ? 'one' : own
      if (now !== line) { before = line; line = now }
      root.dataset.metroLine = now; root.dataset.metroStop = at
    })
  })
  onMount(() => () => { delete root.dataset.metroLine; delete root.dataset.metroStop })

  // ---- where the line runs: along the bottom of the page's header, however tall that is
  let y = $state<number | null>(null)
  const title = () => [...document.querySelectorAll<HTMLElement>('main section > header')].find((h) => h.offsetParent)
  $effect(() => {
    void app.view
    let head: HTMLElement | undefined
    const watch = new ResizeObserver(() => place()), main = document.querySelector('main')
    function place() {
      if (!head?.isConnected) { watch.disconnect(); head = title(); if (head) watch.observe(head) }
      y = head ? Math.round(head.getBoundingClientRect().bottom) : null
    }
    // An editor brings a header of its own when a file is opened in it.
    const swap = new MutationObserver(() => { if (!head?.isConnected) place() })
    place()
    if (main) swap.observe(main, { childList: true, subtree: true })
    return () => { watch.disconnect(); swap.disconnect() }
  })

  // ---- the name on the sign changes the way a departure board does: each letter's flap falls, and the next one is behind it
  let was = '', held: Animation | undefined
  const name = () => title()?.querySelector('h1'), split = (s: string) => [...new Intl.Segmenter(undefined, { granularity: 'grapheme' }).segment(s)]
  onMount(() => { was = name()?.textContent ?? '' })
  function flap() {
    held?.cancel()
    const h = name(), text = [...(h?.childNodes ?? [])].find((n) => n instanceof Text && n.data.trim()) as Text | undefined, next = text?.data ?? '', old = was
    was = next
    if (!h || !text || next === old) return
    const own = getComputedStyle(h), range = document.createRange(), letters = split(next), past = split(old)
    const places = letters.map(({ segment, index }) => { range.setStart(text, index); range.setEnd(text, index + segment.length); return range.getBoundingClientRect() })
    // A name that takes two lines just changes.
    if (letters.length > 40 || places.some((p) => Math.abs(p.top - places[0].top) > 4)) return
    const board = document.createElement('div'), each = 130, wait = Math.min(15, 190 / letters.length), all = each + wait * letters.length
    board.className = 'metro-board'
    board.ariaHidden = 'true'
    board.style.font = own.font
    board.style.color = own.color
    const half = (letter: string, p: DOMRect, part: string) => { const i = document.createElement('i'); i.className = part; i.textContent = letter; i.style.cssText = `left:${p.left}px;top:${p.top}px;width:${p.width + 0.5}px;height:${p.height}px;line-height:${p.height}px`; return i }
    places.forEach((p, i) => {
      const to = letters[i].segment, from = past[i]?.segment ?? '', delay = i * wait, fall = half(from, p, 'up'), land = half(to, p, 'low')
      if (!to.trim() && !from.trim()) return
      board.append(half(to, p, 'up'), half(from, p, 'low'), land, fall)
      fall.animate({ transform: ['scaleY(1)', 'scaleY(0)'] }, { duration: each / 2, delay, easing: 'cubic-bezier(.5,0,1,.6)', fill: 'both' })
      land.animate({ transform: ['scaleY(0)', 'scaleY(1)'] }, { duration: each / 2, delay: delay + each / 2, easing: 'cubic-bezier(0,.5,.4,1)', fill: 'both' })
    })
    document.body.append(board)
    held = h.animate({ color: ['#0000', '#0000'] }, { duration: all })
    held.onfinish = held.oncancel = () => board.remove()
  }
  onpage(() => { flap(); wash?.animate({ transform: ['scaleX(0)', 'none'] }, { duration: 340, easing: 'cubic-bezier(.3,.1,.2,1)' }) })

  // ---- a train that runs through when something is done
  let passing = $state(0)
  ondone(() => { passing++ })
  const through = (el: SVGSVGElement) => { const run = el.animate({ transform: [`translateX(-1240px)`, `translateX(${innerWidth}px)`] }, { duration: 1400, easing: 'cubic-bezier(.25,.35,.55,.95)', fill: 'both' }); run.onfinish = () => (passing = 0); return () => run.cancel() }
  const PANES = [0, 1, 2, 3, 4, 5].map((i) => `M${50 + i * 54} 20h${i % 2 ? 18 : 38}v28h-${i % 2 ? 18 : 38}z${i % 2 ? `M${71 + i * 54} 20h18v28h-18z` : ''}`).join('')
  const COACHES = [
    { body: 'M42 6h366v74H12a8 8 0 0 1-8-8V44z', roof: 'M42 6h366v6H36z', end: 'M40 20h-6L12 44v4h28z' },
    { body: 'M4 6h404v74H4z', roof: 'M4 6h404v6H4z', end: '' },
    { body: 'M4 6h366l38 38v28a8 8 0 0 1-8 8H4z', roof: 'M4 6h366l6 6H4z', end: 'M376 20h4l20 22v6h-24z' },
  ]
</script>

<div class="wall"></div><div class="light"></div><div class="sweep"></div>
{#if y !== null}
  <div class="line" style="top:{y}px">
    <i class="to-{before}"></i><i class="to-{line}" bind:this={wash}></i>
    {#if queue.overall !== null}<div class="run"><b></b><b class="end"></b><svg class="metro-car" viewBox="0 0 80 36" style="--p:{queue.overall}">{@html drawn.car}</svg></div>{/if}
  </div>
{/if}
{#if passing}{#key passing}
  <svg class="passing" viewBox="0 0 1236 92" {@attach through}>
    {#each COACHES as c, n}<g transform="translate({n * 412} 0)"><path class="body" d={c.body} /><path class="roof" d={c.roof} /><path class="skirt" d="M6 70h400v10H6z" /><path class="stripe" d="M4 56h404v5H4z" /><path class="lit" d={PANES + c.end} /><path class="wheels" d={`M40 80h72v8H40zM300 80h72v8h-72z${n ? 'M-5 16H5v58H-5z' : ''}`} /></g>{/each}
  </svg>
{/key}{/if}

<style>
  .wall, .light { position: absolute; inset: 0; } .wall { background: var(--i-tiles) 0 0 / 512px 256px; } .light { background: var(--daylight); }
  :global([data-tone='slate']) .wall { background: var(--i-concrete) 0 0 / 720px 464px; } :global([data-tone='oled']) .wall { background: var(--i-tunnel) 0 0 / 440px 300px; }
  /* Now and then a train goes by on the other side, and the light from its windows slides along the wall. */
  .sweep {
    --a: var(--passing); --b: color-mix(in srgb, var(--passing) 45%, #0000); position: absolute; inset-block: 0; left: 0; width: 1240px; transform: translateX(-1400px); animation: metro-opposite 48s 6s linear infinite;
    background: linear-gradient(100deg, #0000 8%, var(--b) 10% 15%, #0000 17% 21%, var(--b) 23% 28%, #0000 30% 34%, var(--a) 36% 41%, #0000 43% 47%, var(--a) 49% 54%, #0000 56% 60%, var(--a) 62% 67%, #0000 69% 73%, var(--b) 75% 80%, #0000 82%);
  }
  @keyframes -global-metro-opposite { from { transform: translateX(-1400px); } 10%, to { transform: translateX(calc(100vw + 100px)); } }
  :global(:is([data-lite], [data-still])) .sweep { display: none; } :global([data-idle]) .sweep { animation-play-state: paused; }
  .line { position: absolute; inset-inline: 0; height: 6px; margin-top: -3px; }
  i, b { position: absolute; display: block; } i { inset: 0; background: var(--c); transform-origin: 0 0; } :global(:dir(rtl)) i { transform-origin: 100% 0; }
  .to-main { --c: var(--l4); } .to-one { --c: var(--l1); } .to-two { --c: var(--l2); } .to-three { --c: var(--l3); } .to-depot { --c: var(--l0); }
  .run { position: absolute; inset-block: 0; inset-inline: calc(var(--beside, 17.5em) + 2.2em) 1.9em; container-type: inline-size; container-name: metro-run; }
  b { width: 14px; height: 14px; top: -4px; inset-inline-start: 0; border: 3px solid var(--ink); border-radius: 50%; background: var(--surface); } .end { inset-inline: auto 0; }
  .metro-car { position: absolute; top: -6px; inset-inline-start: -13px; width: 40px; height: 18px; translate: calc(var(--way) * (100cqi - 14px) * var(--p)) 0; transition: translate 0.5s var(--ease); --hull: var(--tile); }
  .body { fill: var(--route-fill); } .roof { fill: #fff; opacity: 0.28; } .skirt { opacity: 0.28; } .stripe { fill: #fff; opacity: 0.9; } .lit { fill: var(--lamp); } .wheels { fill: #11151a; }
  .passing { position: absolute; left: 0; bottom: 5.2em; width: 1236px; height: 92px; }
</style>
