<script lang="ts">
  // One page: its picture, and everything you can do to it with the pointer.
  import { untrack } from 'svelte'
  import type { Area, Item } from '../lib/api'
  import type { Editor, Movable } from './editor.svelte'
  import { letter } from '../lib/keynames'
  import { grown } from './pages'
  let { ed, index, width }: { ed: Editor; index: number; width: number } = $props()

  const page = $derived(ed.doc!.pages[index])
  const height = $derived((width * page.h) / page.w)
  const scale = $derived(width / page.w) // screen pixels per PDF point
  let el = $state<HTMLDivElement>()
  let near = $state(false)
  let src = $state('')
  /** The page key its picture was made for. */
  let seen = 0
  let items = $state.raw<Item[]>([])

  $effect(() => {
    const o = new IntersectionObserver(([e]) => (near = e.isIntersecting), { rootMargin: '800px' })
    o.observe(el!)
    return () => o.disconnect()
  })
  $effect(() => {
    if (!near) { src = ''; return } // hundreds of pages shouldn't all stay in memory
    const { key } = page
    // Rounded so small zoom changes reuse the same picture.
    const w = Math.min(4000, Math.ceil((width * devicePixelRatio) / 200) * 200)
    let live = true
    const picture = ed.picture(key, untrack(() => index), w)
    picture.made.then((u) => { if (live) { src = u; seen = key } }, () => {})
    ed.items(untrack(() => index)).then((i) => { if (live) items = i }, () => {})
    return () => { live = false; picture.done() }
  })

  const CORNERS = ['nw', 'ne', 'sw', 'se'] as const
  const movable = $derived(items.filter((i): i is Movable => 'ids' in i && i.area.w * i.area.h < 0.92))
  const chosen = $derived(ed.selection?.page === index ? ed.selection.item : null)
  let over = $state.raw<Movable | null>(null)
  let from = $state<[number, number] | null>(null)
  let to = $state<[number, number]>([0, 0])
  let stroke = $state<[number, number][]>([])
  /** What's being dragged: the whole thing, or one of its corners. */
  let grip = $state<'move' | (typeof CORNERS)[number] | null>(null)
  let typing = $state<{ area: Area; text: string; item: Extract<Item, { type: 'text' }> | null } | null>(null)
  let field = $state<{ id: number; area: Area; value: string } | null>(null)

  const at = (e: PointerEvent | MouseEvent): [number, number] => {
    const r = el!.getBoundingClientRect()
    return [Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)), Math.min(1, Math.max(0, (e.clientY - r.top) / r.height))]
  }
  const box = (a: [number, number], b: [number, number]): Area => ({ x: Math.min(a[0], b[0]), y: Math.min(a[1], b[1]), w: Math.abs(a[0] - b[0]), h: Math.abs(a[1] - b[1]) })
  const css = (a: Area) => `left:${a.x * 100}%;top:${a.y * 100}%;width:${a.w * 100}%;height:${a.h * 100}%`
  /** The smallest thing under the pointer, so a word on top of a picture wins. */
  function hit([x, y]: [number, number]) {
    const px = 4 / width, py = 4 / height
    return movable.filter(({ area: a }) => x > a.x - px && x < a.x + a.w + px && y > a.y - py && y < a.y + a.h + py)
      .sort((a, b) => a.area.w * a.area.h - b.area.w * b.area.h)[0] ?? null
  }

  function down(e: PointerEvent) {
    if (ed.closedText) { ed.closedText = false; return }
    if (e.button !== 0 || typing || field) return
    ed.current = index
    // Words read from a scan are selected the way text is anywhere else.
    if ((e.target as Element).closest('.scan')) { ed.selection = null; return }
    getSelection()?.removeAllRanges()
    const p = at(e)
    if (ed.mode === 'text') {
      ed.typing = true
      typing = { area: { x: p[0], y: p[1] - (ed.style.size * scale * 0.6) / height, w: 0, h: 0 }, text: '', item: null }
      e.preventDefault()
      return
    }
    if (ed.mode === 'select') {
      const onGrip = (e.target as Element).closest<HTMLElement>('.grip')?.dataset.corner as (typeof CORNERS)[number] | undefined
      const item = onGrip ? chosen : hit(p)
      ed.selection = item ? { page: index, item } : null
      if (!item) return
      if (item.type === 'text') Object.assign(ed.style, item.style)
      grip = onGrip ?? 'move'
    } else if (ed.mode === 'ink') ed.hold()
    el!.setPointerCapture(e.pointerId)
    from = to = p
    stroke = [p]
  }
  function moveTo(e: PointerEvent) {
    const p = at(e)
    if (!from) { over = ed.mode === 'select' ? hit(p) : null; return }
    to = p
    if (ed.mode === 'ink') stroke.push(p)
  }
  /** How the selection is being dragged: an offset and a scale. */
  const drag = $derived.by(() => {
    if (!from || !grip || !chosen) return { dx: 0, dy: 0, k: 1 }
    if (grip === 'move') return { dx: to[0] - from[0], dy: to[1] - from[1], k: 1 }
    // The corner across from it stays where it is.
    const { w, h } = chosen.area, left = grip.endsWith('w'), top = grip[0] === 'n'
    const k = grown([w * width, h * height], [(to[0] - from[0]) * width * (left ? -1 : 1), (to[1] - from[1]) * height * (top ? -1 : 1)])
    return { dx: left ? w * (1 - k) : 0, dy: top ? h * (1 - k) : 0, k }
  })
  function up() {
    if (!from) return
    const a = box(from, to), drawn = a.w * width > 4 || a.h * height > 4
    const { mode } = ed
    if (mode === 'select' && chosen && (Math.abs(drag.dx * width) > 2 || Math.abs(drag.dy * height) > 2 || Math.abs(drag.k - 1) > 0.01)) {
      const was = chosen, { dx, dy, k } = drag
      const goal = { x: was.area.x + dx, y: was.area.y + dy, w: was.area.w * k, h: was.area.h * k }
      // Moving doesn't reorder the page, so the selection can simply follow along.
      ed.edit({ op: 'place', page: index, ids: was.ids, dx, dy, scale: k }).then((ok) => { if (ok) ed.selection = { page: index, item: { ...was, area: goal } } })
    } else if (mode === 'ink') { if (stroke.length > 1) ed.draw(index, thin($state.snapshot(stroke))); else ed.rest() }
    else if (drawn && mode === 'highlight') ed.edit({ op: 'highlight', page: index, area: a, color: ed.marker })
    else if (drawn && mode === 'redact') ed.redactions.push({ page: index, area: a })
    else if (drawn && (mode === 'rect' || mode === 'ellipse' || mode === 'line')) ed.edit({ op: 'shape', page: index, shape: mode, from, to, color: ed.ink, width: ed.width, fill: ed.fill && mode !== 'line' })
    from = null
    grip = null
    over = null
    stroke = []
  }
  /** Drops points that are too close to matter. */
  const thin = (s: [number, number][]) => s.filter((p, i) => !i || i === s.length - 1 || Math.hypot((p[0] - s[i - 1][0]) * page.w, (p[1] - s[i - 1][1]) * page.h) > 0.4)
  /** How much wider or narrower a line of read text has to be to lie over its picture. */
  const pen = document.createElement('canvas').getContext('2d')!
  function fit(i: Extract<Item, { type: 'scan' }>) {
    pen.font = `${i.area.h * height * 0.8}px Arial`
    return (i.area.w * width) / (pen.measureText(i.text).width || 1)
  }

  function rewrite(e: MouseEvent) {
    if (ed.mode !== 'select') return
    const item = hit(at(e))
    if (item?.type === 'text') { ed.typing = true; typing = { area: item.area, text: item.text, item } }
  }
  function finish(keep: boolean) {
    const t = typing
    typing = null
    if (t) ed.typing = false
    if (!t || !keep || !t.text.trim()) return
    if (t.item) { const { style } = t.item; if (t.text !== t.item.text || (Object.keys(style) as (keyof typeof style)[]).some((k) => style[k] !== ed.style[k])) ed.edit({ op: 'setText', page: index, ids: t.item.ids, text: t.text, style: $state.snapshot(ed.style) }) }
    else ed.edit({ op: 'addText', page: index, x: t.area.x, y: t.area.y, text: t.text, style: $state.snapshot(ed.style) }).then((ok) => { if (ok) ed.mode = 'select' })
  }
  function fillIn(keep: boolean) {
    const f = field
    field = null
    const was = items.find((i) => i.type === 'field' && i.id === f?.id)
    if (f && keep && was?.type === 'field' && was.value !== f.value) ed.edit({ op: 'setField', page: index, id: f.id, value: f.value })
  }
  const focus = (n: HTMLElement) => { setTimeout(() => n.focus({ preventScroll: true })) }
  // Picking a font or colour takes the focus away; give it back to the text.
  let writing = $state<HTMLTextAreaElement>()
  $effect(() => { void Object.values(ed.style); writing?.focus({ preventScroll: true }) })
  /** Any click outside the text box and its styles closes it. */
  function outside(e: PointerEvent) {
    const on = e.target as Element
    if (!typing || on === writing || on.closest('.styles')) return
    ed.closedText = !!on.closest('.sheet')
    finish(true)
  }
</script>

<svelte:window onpointerdowncapture={outside} />

{#snippet line(points: [number, number][], color: string, thick: number)}
  <svg viewBox="0 0 {width} {height}"><polyline points={points.map((p) => `${p[0] * width},${p[1] * height}`).join(' ')} fill="none" stroke={color} stroke-width={thick * scale} stroke-linecap="round" stroke-linejoin="round" /></svg>
{/snippet}

<div class={['sheet', ed.mode, { grab: over || grip }]} bind:this={el} data-page={index} style="width:{width}px;height:{height}px" role="group" aria-label="Page {index + 1}"
  onpointerdown={down} onpointermove={moveTo} onpointerup={up} onpointercancel={up} onpointerleave={() => (over = null)} ondblclick={rewrite}>
  {#if src}<img {src} alt="" draggable="false" onload={() => ed.dried(seen)} />{/if}
  {#if ed.mode === 'select'}{#each items as i}{#if i.type === 'scan'}<div class="scan" style="{css(i.area)};width:max-content;font:{i.area.h * height * 0.8}px/{i.area.h * height}px Arial;scale:{fit(i)} 1">{`${i.text}\n`}</div>{/if}{/each}{/if}
  {#if over && over !== chosen && !from}<div class="hint" style={css(over.area)}></div>{/if}
  {#if chosen && !typing}
    <div class="chosen" style="{css({ x: chosen.area.x + drag.dx, y: chosen.area.y + drag.dy, w: chosen.area.w * drag.k, h: chosen.area.h * drag.k })}">{#each CORNERS as c}<i class="grip {c}" data-corner={c}></i>{/each}</div>
  {/if}
  {#if from && ed.mode !== 'select' && ed.mode !== 'ink'}
    {const a = $derived(box(from, to))}
    {#if ed.mode === 'line'}
      <svg viewBox="0 0 {width} {height}"><line x1={from[0] * width} y1={from[1] * height} x2={to[0] * width} y2={to[1] * height} stroke={ed.ink} stroke-width={ed.width * scale} /></svg>
    {:else}
      <div style="{css(a)};{ed.mode === 'highlight' ? `background:${ed.marker};mix-blend-mode:multiply` : ed.mode === 'redact' ? 'background:#000' : ed.fill ? `background:${ed.ink}` : `border:${ed.width * scale}px solid ${ed.ink}`};{ed.mode === 'ellipse' ? 'border-radius:50%' : ''}"></div>
    {/if}
  {/if}
  {#each ed.wet.filter((w) => w.key === page.key).flatMap((w) => w.lines.map((l) => ({ l, w }))) as { l, w }}{@render line(l, w.color, w.width)}{/each}
  {#if ed.mode === 'ink' && stroke.length > 1}{@render line(stroke, ed.ink, ed.width)}{/if}
  {#each ed.hits as h, n}{#if h.page === index}{#each h.areas as a}<div class={['found', { now: n === ed.hit }]} style={css(a)}></div>{/each}{/if}{/each}
  {#each ed.redactions.filter((r) => r.page === index) as r}
    <button class="redaction" style={css(r.area)} title="Click to remove this box" aria-label="Remove this redaction box" onpointerdown={(e) => e.stopPropagation()} onclick={() => (ed.redactions = ed.redactions.filter((x) => x !== r))}></button>
  {/each}
  {#if ed.mode === 'select'}
    {#each items as i}
      {#if i.type === 'field' && field?.id !== i.id}
        <button class="form" style={css(i.area)} aria-label={i.value || 'Empty form field'} onpointerdown={(e) => e.stopPropagation()} onclick={() => (field = { id: i.id, area: i.area, value: i.value })}></button>
      {:else if i.type === 'check'}
        <button class="form" style={css(i.area)} role="checkbox" aria-checked={i.checked} aria-label="Checkbox" onpointerdown={(e) => e.stopPropagation()} onclick={() => ed.edit({ op: 'setCheck', page: index, id: i.id })}></button>
      {:else if i.type === 'choice'}
        <select class="form pick" style={css(i.area)} aria-label="Choose an option" value={String(i.options.indexOf(i.value))} onpointerdown={(e) => e.stopPropagation()} onchange={(e) => ed.edit({ op: 'setChoice', page: index, id: i.id, index: Number(e.currentTarget.value) })}>
          {#each i.options as o, n}<option value={String(n)}>{o}</option>{/each}
        </select>
      {/if}
    {/each}
  {/if}
  {#if field}
    <textarea class="fill" style="{css(field.area)};font-size:{Math.min(field.area.h * height * 0.62, 13 * scale)}px" aria-label="Form value" bind:value={field.value} {@attach focus} onpointerdown={(e) => e.stopPropagation()} onblur={() => fillIn(true)}
      onkeydown={(e) => { if (e.ctrlKey && letter(e) === 's') { fillIn(true); return } e.stopPropagation(); if (e.key === 'Escape') fillIn(false); if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); fillIn(true) } }}></textarea>
  {/if}
  {#if typing}
    <textarea class="type" rows={Math.max(1, typing.text.split('\n').length)} spellcheck="false" aria-label="Text" bind:value={typing.text} bind:this={writing} {@attach focus} onpointerdown={(e) => e.stopPropagation()} ondblclick={(e) => e.stopPropagation()}
      style="left:{typing.area.x * 100}%;top:{typing.area.y * 100}%;min-width:{Math.max(typing.area.w * width + 12, 60)}px;font:{ed.style.italic ? 'italic' : 'normal'} {ed.style.bold ? 700 : 400} {ed.style.size * scale}px/1.25 '{ed.style.font}';color:{ed.style.color}"
      onkeydown={(e) => { if (e.ctrlKey && letter(e) === 's') { finish(true); return } e.stopPropagation(); if (e.key === 'Escape') finish(false); if (e.key === 'Enter' && (e.ctrlKey || (typing?.item && !e.shiftKey))) { e.preventDefault(); finish(true) } }}></textarea>
  {/if}
</div>

<style>
  .sheet { position: relative; background: #fff; box-shadow: 0 1px 3px #0003, 0 6px 22px #0002; flex: none; touch-action: none; }
  .sheet > :global(*) { position: absolute; }
  img, svg { inset: 0; width: 100%; height: 100%; pointer-events: none; }
  .text { cursor: text; } .highlight, .ink, .rect, .ellipse, .line, .redact { cursor: crosshair; } .grab { cursor: move; }
  .hint { outline: 1.5px dashed #2f7fe0; outline-offset: 2px; pointer-events: none; }
  .chosen { outline: 2px solid #1f6fd6; outline-offset: 3px; pointer-events: none; }
  .grip { position: absolute; width: 14px; height: 14px; border-radius: 50%; background: #fff; border: 3px solid #1f6fd6; cursor: nwse-resize; pointer-events: auto; }
  .ne, .sw { cursor: nesw-resize; } .nw, .ne { top: -10px; } .sw, .se { bottom: -10px; } .nw, .sw { left: -10px; } .ne, .se { right: -10px; }
  .scan { color: transparent; white-space: pre; transform-origin: 0 0; cursor: text; user-select: text; } .scan::selection { background: #2f7fe059; color: transparent; }
  .found { background: #ffd400; mix-blend-mode: multiply; opacity: 0.55; pointer-events: none; } .found.now { opacity: 1; outline: 2px solid #b36b00; }
  .redaction { background: #000; border: 0; padding: 0; opacity: 0.82; } .redaction:hover { opacity: 0.6; }
  .form { background: #2f7fe01f; border: 1px solid #2f7fe066; border-radius: 2px; padding: 0; min-height: 0; cursor: pointer; }
  .form:hover { background: #2f7fe038; }
  .pick { color: transparent; } .pick:hover { background: #2f7fe038; }
  .fill, .type { border: 0; outline: 2px solid #1f6fd6; background: #fff; color: #111; padding: 0 3px; margin: 0; resize: none; overflow: hidden; user-select: text; white-space: pre; z-index: 3; }
  .type { field-sizing: content; outline-offset: 2px; padding: 0; }
</style>
