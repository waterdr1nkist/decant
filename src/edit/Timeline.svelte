<script lang="ts">
  // Everything in the edit, laid out in time. Clips on top, then their sound, then sounds that were added.
  import { tick } from 'svelte'
  import { local } from '../lang/index.svelte'
  import { api, precise } from '../lib/api'
  import { ArrowLeft, ArrowRight, FolderOpen, MicVocal, Plus, Scissors, SquareSplitHorizontal, Trash2, Volume2, VolumeX } from '../look/icons'
  import { context, type Choice } from '../lib/ContextMenu.svelte'
  import { still } from '../lib/feel'
  import { sound } from '../look/sound'
  import type { Clip, Edit, Extra, Track } from './edit.svelte'
  import Film from './Film.svelte'
  import { pace, span as lasts } from './cuts'
  import { snapTo } from './pace'
  import type { Player } from './player.svelte'
  import Wave from './Wave.svelte'
  import { settings } from '../lib/settings.svelte'
  let { edit, player, addSound, narrate }: { edit: Edit; player: Player; addSound: () => void; narrate: () => void } = $props()

  /** Room at both ends, so the handles and the marker never touch the edge. */
  const PAD = 14
  let scroller = $state<HTMLElement>()
  let sheet = $state<HTMLElement>()
  let heads = $state<HTMLElement>()
  let wide = $state(600)
  let at = $state(0)
  /** How far down it's been scrolled, once there are too many tracks to show. */
  let low = $state(0)
  let zoom = $state(1)
  let held = $state<Held | null>(null)
  const span = $derived(Math.max(0.5, held?.reach ?? 0, edit.reach))
  const fit = $derived(Math.max(40, wide - PAD * 2) / span)
  const most = $derived(Math.max(1, 260 / fit))
  /** While something is being dragged this stands still, or it would run away from the pointer. */
  const scale = $derived(held?.scale ?? fit * Math.min(zoom, most))
  const view = $derived<[number, number]>([at - PAD, at - PAD + wide])
  const px = (t: number) => t * scale
  const time = (e: { clientX: number }) => Math.max(0, (e.clientX - sheet!.getBoundingClientRect().left - PAD) / scale)
  const STEPS = [0.1, 0.2, 0.5, 1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 1800, 3600]
  const step = $derived(STEPS.find((s) => s * scale > 64) ?? 7200)
  const marks = $derived.by(() => { const out: number[] = []; for (let n = Math.max(0, Math.floor(view[0] / scale / step)); n * step * scale < Math.min(view[1], px(span) + 1); n++) out.push(n * step); return out })
  const stamp = (s: number) => { const m = Math.floor(s / 60), r = s - m * 60; return `${m}:${step < 1 ? r.toFixed(1).padStart(4, '0') : String(Math.round(r)).padStart(2, '0')}` }

  /** Whether there's room for a time before the end of the sheet. Its tick is drawn either way. */
  const roomy = (m: number) => PAD + px(m) + 9 + stamp(m).length * 7 <= Math.max(wide, px(span) + PAD * 2)

  type Held = { what: 'scrub' | 'clip' | 'extra' | 'start' | 'end' | 'cut'; id: number; x: number; moved: boolean; from: number; origin: number; dx: number
    /** How things were when it was picked up: how far along the timeline was scrolled, how long and how large it was, and what there is to line up with. */
    left: number; reach: number; scale: number; spots: number[] }
  /** Where the cutting line is. */
  let line = $state<number | null>(null)
  let over = $state<number | null>(null)
  const gone = $derived(held?.what === 'cut' && line !== null && Math.abs(line - held.from) * scale > 5 ? { from: Math.min(held.from, line), to: Math.max(held.from, line) } : null)

  export function closer(k: number, x = PAD + px(edit.now) - at) {
    const t = (at + x - PAD) / scale
    zoom = Math.min(most, Math.max(1, zoom * k))
    // What was under the pointer stays there.
    requestAnimationFrame(() => { if (scroller) scroller.scrollLeft = PAD + t * scale - x })
  }
  export const reset = () => (zoom = 1)
  // Keeps the marker in sight while it plays.
  $effect(() => {
    const x = PAD + px(edit.now)
    if (edit.playing && !held && scroller && (x > at + wide - 24 || x < at)) scroller.scrollLeft = x - 40
  })

  const all = $derived<(Clip | Extra)[]>([...edit.clips, ...edit.lanes.flatMap((l) => l.items)])
  /** Every cut, edge and the marker, for things to line up with. What's being dragged doesn't line up with itself. */
  const spots = (skip = -1, marker = true) => [0, ...(marker ? [edit.now] : []), ...edit.starts, edit.main, ...edit.lanes.flatMap((l) => l.items.filter((i) => i.id !== skip).flatMap((i) => [i.at, i.at + i.end - i.start]))]
  const snap = (t: number) => snapTo(t, held?.spots ?? spots(), 7 / scale)
  function down(e: PointerEvent) {
    if (e.button || !sheet) return
    const el = e.target as Element, id = Number(el.closest<HTMLElement>('[data-id]')?.dataset.id ?? -1), side = el.closest<HTMLElement>('[data-side]')?.dataset.side as 'start' | 'end' | undefined
    const t = time(e), piece = all.find((p) => p.id === id)
    sheet.setPointerCapture(e.pointerId)
    const begin = (what: Held['what'], origin = 0) => (held = { what, id, x: e.clientX, moved: false, from: t, origin, dx: 0, left: scroller!.scrollLeft, reach: edit.reach, scale, spots: spots(what === 'cut' ? -1 : id, what !== 'scrub') })
    if (edit.cutting && !el.closest('.ruler')) { player.pause(); line = snap(t); begin('cut'); held!.from = line; return }
    const row = el.closest<HTMLElement>('[data-row]')?.dataset.row
    if (row) edit.row = row
    if (!piece || el.closest('.ruler')) { begin('scrub'); edit.now = Math.min(t, edit.length); return }
    edit.chosen = id
    if (side) { player.pause(); edit.hold(); begin(side, piece[side]); return }
    if ('at' in piece) begin('extra', piece.at)
    else begin('clip', edit.starts[edit.clips.findIndex((c) => c.id === id)])
  }
  function move(e: PointerEvent) {
    if (!sheet) return
    if (edit.cutting && !held) {
      const t = time(e)
      line = Math.min(snap(t), edit.reach); over = Number((e.target as Element).closest<HTMLElement>('[data-id]')?.dataset.id ?? -1)
    }
    if (!held) return
    // Dragging past an edge brings more of the timeline in.
    const r = scroller!.getBoundingClientRect()
    if (e.clientX > r.right - 18) scroller!.scrollLeft += 10; else if (e.clientX < r.left + 18) scroller!.scrollLeft -= 10
    const t = time(e), dx = e.clientX - held.x + scroller!.scrollLeft - held.left, piece = all.find((p) => p.id === held!.id)
    held.dx = dx
    if (held.what === 'scrub') { edit.now = Math.min(snap(t), edit.length); return }
    if (held.what === 'cut') { line = Math.min(snap(t), edit.reach); return }
    if (!piece) return
    if (held.what === 'start' || held.what === 'end') {
      const was = held.origin, i = edit.clips.findIndex((c) => c.id === piece.id), place = i < 0 ? (piece as Extra).at : edit.starts[i], k = pace(piece)
      let to = was + (dx / scale) * k
      if (held.what === 'end') to = piece.start + (snap(place + (to - piece.start) / k) - place) * k
      // Where the front is on screen. A clip only closes up once it's let go, and a sound has been moving along with its front.
      else { const was = i < 0 ? place - piece.start + held.origin : place; to = held.origin + (snap(was + (to - held.origin) / k) - was) * k }
      edit.trim(piece, held.what, to)
      held.moved = true
      // Shows the frame the cut lands on.
      if (i >= 0) edit.now = held.what === 'start' ? edit.starts[i] : Math.max(0, edit.starts[i] + lasts(piece) - 0.04)
      return
    }
    if (!held.moved) { if (Math.abs(dx) < 5) return; held.moved = true; edit.hold() }
    if ('at' in piece) {
      const to = held.origin + dx / scale, long = piece.end - piece.start
      // Either end may catch on something.
      const a = snap(to), b = snap(to + long) - long
      edit.slide(piece, a !== to ? a : b)
      return
    }
    const i = edit.clips.findIndex((c) => c.id === piece.id)
    const mid = held.origin + dx / scale + lasts(piece) / 2
    let to = i
    while (to > 0 && mid < edit.starts[to - 1] + lasts(edit.clips[to - 1]) / 2) to--
    while (to < edit.clips.length - 1 && mid > edit.starts[to + 1] + lasts(edit.clips[to + 1]) / 2) to++
    if (to !== i) { edit.move(piece.id, to); sound('select') }
  }
  function up(e: PointerEvent) {
    const h = held
    if (!h) return
    if (h.what === 'cut' && line !== null) {
      const id = edit.lanes.some((l) => l.items.some((i) => i.id === h.id)) ? h.id : null
      if (gone) edit.cutOut(gone.from, gone.to, id); else edit.split(line, id)
      sound('press')
    } else if ((h.what === 'clip' || h.what === 'extra') && !h.moved) edit.now = Math.min(h.from, edit.length)
    if (h.what === 'start' || h.what === 'end' || ((h.what === 'clip' || h.what === 'extra') && h.moved)) edit.release()
    held = null
    if (edit.cutting) move(e)
  }
  function wheel(e: WheelEvent) {
    if (!e.ctrlKey) return
    e.preventDefault()
    closer(e.deltaY < 0 ? 1.25 : 0.8, e.clientX - scroller!.getBoundingClientRect().left)
  }
  // ---- by keyboard. Tab stops at what's chosen, and the arrow keys go on from there.
  const rows = $derived<(Clip | Extra)[][]>([edit.clips, ...edit.lanes.map((l) => l.items.toSorted((a, b) => a.at - b.at))].filter((r) => r.length))
  const from = (p: Clip | Extra) => ('at' in p ? p.at : edit.starts[edit.clips.findIndex((c) => c.id === p.id)])
  const stop = $derived(edit.pick?.piece.id ?? edit.clips[0]?.id)
  async function focus() { await tick(); sheet?.querySelector<HTMLElement>(`[role=option][data-id="${edit.chosen}"]`)?.focus() }
  function steer(e: KeyboardEvent, p: Clip | Extra) {
    if (e.target !== e.currentTarget || e.ctrlKey || e.shiftKey) return
    const r = rows.findIndex((r) => r.some((x) => x.id === p.id)), row = rows[r], i = row.findIndex((x) => x.id === p.id)
    const by = { ArrowLeft: -1, ArrowRight: 1 }[e.key], over = { ArrowUp: -1, ArrowDown: 1 }[e.key]
    if (e.altKey && by) {
      if (!('at' in p)) { if (row[i + by]) { edit.do(() => edit.move(p.id, i + by)); sound('select') } } else edit.do(() => edit.slide(edit.lanes.flatMap((l) => l.items).find((x) => x.id === p.id)!, p.at + by / 10))
    } else if (e.altKey) return
    else if (by) edit.chosen = (row[i + by] ?? p).id
    // The one in the next row that's nearest in time.
    else if (over) { const to = rows[r + over]; if (to) edit.chosen = to.reduce((a, b) => (Math.abs(from(b) - from(p)) < Math.abs(from(a) - from(p)) ? b : a)).id }
    else if (e.key === 'Enter') edit.now = Math.min(from(p), edit.length)
    else if (e.key === 'Delete' || e.key === 'Backspace') edit.remove(p.id)
    else return
    e.preventDefault()
    e.stopPropagation()
    void focus()
  }
  /** What can be done with the piece that was clicked. It's chosen first, so what the menu is about is plain to see. */
  function choices(on: Element): Choice[] {
    const id = Number(on.closest<HTMLElement>('[data-id]')?.dataset.id ?? -1), p = all.find((x) => x.id === id)
    if (!p || held) return []
    edit.chosen = id
    const i = edit.clips.findIndex((c) => c.id === id), here = from(p), long = lasts(p), mark = edit.marks.find((m) => m.clip === id)
    return [
      { label: 'Split at playhead', icon: SquareSplitHorizontal, hint: 'S', off: edit.now <= here + 0.05 || edit.now >= here + long - 0.05, go: () => edit.split(edit.now, i < 0 ? id : null) },
      ...(mark ? [{ label: 'Trim around marker (±10 s)', icon: Scissors, go: () => edit.trimAround(edit.marks.filter((m) => m.clip === id).reduce((a, b) => (Math.abs(b.at - edit.now) < Math.abs(a.at - edit.now) ? b : a))) }] : []),
      ...(edit.clips.length > 1 && i >= 0 ? [null, { label: 'Move earlier', icon: ArrowLeft, hint: 'Alt+←', off: i === 0, go: () => edit.do(() => edit.move(id, i - 1)) }, { label: 'Move later', icon: ArrowRight, hint: 'Alt+→', off: i === edit.clips.length - 1, go: () => edit.do(() => edit.move(id, i + 1)) }] : []),
      null, { label: 'Show original in folder', icon: FolderOpen, go: () => api.reveal(p.path) },
      { label: 'Remove', icon: Trash2, hint: 'Del', go: () => edit.remove(id) },
    ]
  }
  /** A click chooses a piece without moving the keyboard there, so the arrow keys still go frame by frame. */
  function press(e: MouseEvent) { if ((e.target as Element).closest('[role=option]') && !(e.target as Element).closest('.grip')) { e.preventDefault(); (document.activeElement as HTMLElement | null)?.blur() } }
  /** The names beside the tracks scroll with them, whichever of the two is scrolled. */
  let set = 0
  function scrolled() { at = scroller!.scrollLeft; low = scroller!.scrollTop; if (heads) { heads.scrollTop = low; set = heads.scrollTop } }
  const follow = () => { if (heads!.scrollTop !== set) scroller!.scrollTop = heads!.scrollTop }

  const own = $derived(edit.tracks.length - edit.lanes.length)
  const laneOf = (id: number | undefined) => edit.tracks.findIndex((t) => t.lane?.items.some((i) => i.id === id))
  const nudge = (e: KeyboardEvent, p: Clip | Extra, side: 'start' | 'end') => {
    const by = { ArrowLeft: -0.1, ArrowRight: 0.1, PageDown: -1, PageUp: 1 }[e.key]
    if (!by) return
    e.preventDefault()
    e.stopPropagation()
    edit.do(() => edit.trim(p, side, p[side] + by))
  }
  /** While the front of a clip is dragged, its far end stays where it is. It closes up when let go. */
  const shift = (i: number) => (held?.what === 'start' && i >= 0 && edit.clips[i]?.id !== undefined && i >= edit.clips.findIndex((c) => c.id === held!.id) && edit.clips.some((c) => c.id === held!.id) ? slipped(edit.clips.find((c) => c.id === held!.id)!, held.origin) : 0)
  const slipped = (c: Clip, from: number) => (c.start - from) / pace(c)
  const drag = (id: number, i: number) => (held?.what === 'clip' && held.moved && held.id === id ? held.origin + held.dx / scale - edit.starts[i] : 0)
  const place = (i: number, id: number) => px(edit.starts[i] + shift(i) + drag(id, i))
  const seen = (left: number): [number, number] => [view[0] - left, view[1] - left]
  const glides = $derived(!still() && !['start', 'end', 'extra'].includes(held?.what ?? ''))
  const meter = (t: Track) => Math.max(0, Math.min(1, ((player.heard[t.key] ?? -60) + 48) / 48))
  const name = (path: string) => edit.source(path)?.name ?? ''
</script>

<div class={['time', edit.kind, { glides, cutting: edit.cutting, busy: !!held, tall: edit.tracks.length > 4, filmed: edit.kind === 'video', heard: edit.heard }]}>
  <div class="heads" bind:this={heads} onscroll={follow}>
    <div class="ruler"></div>
    {#if edit.kind === 'video'}<div class="lane-head film"><span class="clip">Video</span></div>{/if}
    {#if edit.heard}<div class="lane-head voices"><span class="clip">{edit.kind === 'video' ? 'Captions' : 'Voices'}</span></div>{/if}
    {#each edit.tracks as track (track.key)}
      <div class={['lane-head sound', { on: edit.row === track.key, mute: track.row.mute }]}>
        <button class="name clip" title={track.name} aria-pressed={edit.row === track.key} onclick={() => (edit.row = track.key)}>{track.name}</button>
        <button class="btn bare icon" aria-label={track.row.mute ? 'Unmute' : 'Mute'} title={track.row.mute ? 'Unmute' : 'Mute'} aria-pressed={track.row.mute} onclick={() => edit.do(() => edit.tune(track, { mute: !track.row.mute }))}>{#if track.row.mute}<VolumeX size={16} />{:else}<Volume2 size={16} />{/if}</button>
        <i class="meter" style="--up:{meter(track)}"></i>
      </div>
    {/each}
    <button class="more link" title="Add audio track" onclick={addSound}><Plus size={14} /><span class="clip">Add audio track</span></button>
    <button class="more link" title="Generate voiceover" disabled={!!edit.busy} onclick={narrate}><MicVocal size={14} /><span class="clip">Generate voiceover</span></button>
  </div>
  <!-- svelte-ignore a11y_no_static_element_interactions, a11y_no_noninteractive_element_interactions -->
  <div class="scroller" dir="ltr" bind:this={scroller} bind:clientWidth={wide} onscroll={scrolled} onwheel={wheel}>
    <div class="sheet" bind:this={sheet} style="width:{px(span) + PAD * 2}px;--low:{low}px" onmousedown={press} onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up} onpointerleave={() => { if (!held) line = null }} role="group" aria-label="Timeline" {@attach context(choices)}>
      <div class="ruler num">{#each marks as m (m)}<span style="left:{PAD + px(m)}px">{roomy(m) ? stamp(m) : ''}</span>{/each}
        {#each edit.marks as m (`${m.clip} ${m.inFile}`)}<button class={['pin', { auto: m.auto }]} style="left:{PAD + px(m.at)}px" title={m.auto ? `Loud moment at ${precise(m.at)}` : `Marked at ${precise(m.at)}`} aria-label={m.auto ? `Loud moment at ${precise(m.at)}` : `Marked at ${precise(m.at)}`} onpointerdown={(e) => { if (!edit.cutting && !e.button) e.stopPropagation() }} onclick={() => { player.pause(); edit.now = m.at }}></button>{/each}</div>
      {#if edit.kind === 'video'}
        <div class="lane film" role="listbox" aria-label="Clips" aria-orientation="horizontal">
          {#each edit.clips as c, i (c.id)}
            {const s = $derived(edit.source(c.path))}
            <div role="option" aria-selected={edit.chosen === c.id} aria-label="{name(c.path)}, {i + 1} / {edit.clips.length}" tabindex={stop === c.id ? 0 : -1} onkeydown={(e) => steer(e, c)} onfocus={() => (edit.chosen = c.id)}
              class={['piece', { chosen: edit.chosen === c.id, lifted: held?.what === 'clip' && held.moved && held.id === c.id, aimed: edit.cutting && line !== null && !edit.lanes.some((l) => l.items.some((x) => x.id === over)) }]} data-id={c.id} style="left:{PAD + place(i, c.id)}px;width:{px(lasts(c))}px" title={name(c.path)}>
              {#if s}<Film strip={s.strip} duration={s.info.duration} start={c.start} end={c.end} scale={scale / pace(c)} view={seen(place(i, c.id))} />{/if}
              {#if px(lasts(c)) > 70}<b class="clip">{c.speed ? `${local(String(c.speed))}× · ` : ''}{name(c.path)}</b>{/if}
            </div>
          {/each}
        </div>
      {/if}
      {#if edit.heard}
        <div class="lane voices">
          {#each edit.lines as l, i (i)}<button class={['said clip', { now: edit.now >= l.from && edit.now < l.to }]} style="left:{PAD + px(l.from)}px;width:{Math.max(3, px(l.to - l.from) - 2)}px" title={l.words.map((w) => w.text).join(' ')} onpointerdown={(e) => { if (!edit.cutting) { e.stopPropagation(); edit.now = l.from } }}>{#if px(l.to - l.from) > 26}{l.words.map((w) => w.text).join(' ')}{/if}</button>{/each}
        </div>
      {/if}
      {#each edit.tracks as track, n (track.key)}
        <!-- A clip's sound goes with its picture, so the keyboard stops at it once. Without a picture that's here. -->
        {const stops = $derived(!!track.lane || (edit.kind === 'sound' && n === 0))}
        <div class={['lane sound', { mute: track.row.mute, extra: track.lane }]} data-row={track.key} role={stops ? 'listbox' : undefined} aria-label={stops ? (track.lane ? track.name : 'Clips') : undefined} aria-orientation={stops ? 'horizontal' : undefined}>
          {#each track.pieces as p, k (p.key)}
            {const id = $derived(Number(p.key.split(' ')[0]))}
            {const i = $derived(track.lane ? -1 : edit.clips.findIndex((c) => c.id === id))}
            {const left = $derived(track.lane ? px(p.at) : place(i, id))}
            {const piece = $derived(stops ? all.find((x) => x.id === id) : undefined)}
            <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
            <div role={piece ? 'option' : undefined} aria-selected={piece ? edit.chosen === id : undefined} aria-label={piece ? `${p.source.name}, ${k + 1} / ${track.pieces.length}` : undefined} tabindex={piece ? (stop === id ? 0 : -1) : undefined} onkeydown={piece && ((e) => steer(e, piece))} onfocus={piece && (() => (edit.chosen = id))}
              class={['piece', { chosen: edit.chosen === id, lifted: held?.what === 'clip' && held.moved && held.id === id, aimed: edit.cutting && line !== null && (track.lane ? over === id : !edit.lanes.some((l) => l.items.some((x) => x.id === over))) }]} data-id={id} style="left:{PAD + left}px;width:{px(lasts(p))}px" title={p.source.name}>
              <Wave wave={p.source.waves[`${p.track} ${p.keep}`]} duration={p.source.info.duration} start={p.start} end={p.end} gain={p.gain} scale={scale / p.speed} view={seen(left)}
                fadeIn={edit.kind === 'sound' && p.at < 0.01 ? settings.sound.fadeIn : 0} fadeOut={edit.kind === 'sound' && p.at + p.end - p.start > edit.length - 0.01 ? settings.sound.fadeOut : 0} />
            </div>
          {/each}
        </div>
      {/each}
      <!-- Handles sit above every lane: trimming a clip trims its sound too. -->
      {#if edit.pick && !edit.cutting}
        {const p = $derived(edit.pick.piece)}
        {const i = $derived(edit.pick.clip ? edit.clips.indexOf(edit.pick.clip) : -1)}
        {const left = $derived(edit.pick.extra ? px(edit.pick.extra.at) : place(i, p.id))}
        {const lane = $derived(edit.pick.lane ? edit.tracks.findIndex((t) => t.lane?.id === edit.pick!.lane!.id) : -1)}
        <div class={['piece-ring', { extra: lane >= 0, strip: edit.kind === 'video' }]} data-id={p.id} style="left:{PAD + left}px;width:{px(lasts(p))}px;--n:{lane >= 0 ? lane : own}">
          {#each ['start', 'end'] as const as side}
            <div class="grip {side}" data-side={side} role="slider" tabindex="0" aria-label={side === 'start' ? 'Start' : 'End'} aria-valuemin={0} aria-valuemax={edit.pick.source.info.duration} aria-valuenow={p[side]} aria-valuetext={precise(p[side])} onkeydown={(e) => nudge(e, p, side)}></div>
          {/each}
        </div>
      {/if}
      <!-- Only over what would be cut: one sound, or the clips with what belongs to them. Sounds that were added stay where they are. -->
      {#if gone}{const lane = $derived(laneOf(held?.id))}<div class={['gone', { extra: lane >= 0 }]} style="left:{PAD + px(gone.from)}px;width:{px(gone.to - gone.from)}px;--n:{lane >= 0 ? lane : own}"><b class="num">−{precise(gone.to - gone.from)}</b></div>{/if}
      <div class="now" style="transform:translateX({PAD + px(edit.now)}px)"></div>
      {#if edit.cutting && line !== null}<div class="cutter" style="transform:translateX({PAD + px(line)}px)"><b class="num"><Scissors size={12} />{precise(line)}</b></div>{/if}
    </div>
  </div>
</div>

<style>
  .time { --strip: 3.9em; --row: 3.3em; --said: 1.9em; --rule: 1.9em; --gap2: 5px; flex: none; display: grid; grid-template-columns: 10.6em minmax(0, 1fr); border-radius: calc(var(--round) * 1.3); background: var(--sunk); overflow: clip; container-type: inline-size; }
  .time.sound { --row: clamp(3.3em, 12vh, 6em); }
  /* Where the sound tracks start. */
  .time { --above: calc(var(--rule) + var(--gap2)); } .time.filmed { --above: calc(var(--rule) + var(--strip) + 2 * var(--gap2)); } .time.heard { --above: calc(var(--rule) + var(--said) + 2 * var(--gap2)); } .time.filmed.heard { --above: calc(var(--rule) + var(--strip) + var(--said) + 3 * var(--gap2)); }
  .heads, .sheet { display: flex; flex-direction: column; gap: var(--gap2); padding-bottom: 10px; }
  .heads { border-inline-end: 1px solid var(--line); background: color-mix(in oklch, var(--surface) 55%, var(--sunk)); }
  .ruler { height: var(--rule); flex: none; position: sticky; top: 0; z-index: 5; background: var(--sunk); } .heads .ruler { background: inherit; }
  .sheet .ruler { overflow: clip; cursor: ew-resize; color: var(--soft); font-size: 0.82em; height: calc(var(--rule) / 0.82); }
  .ruler span { position: absolute; bottom: 0.25em; min-height: 1.1em; padding-left: 5px; border-left: 1px solid var(--line); line-height: 1.1; }
  /* Moments marked while recording hang from the top of the ruler. What was only loud is smaller and hollow. */
  .pin { position: absolute; top: 0; z-index: 1; width: 16px; height: 17px; padding: 0; translate: -50% 0; border: 0; background: none; } .pin::before { content: ''; position: absolute; inset: 0 3px 4px; background: var(--pour); clip-path: polygon(0 0, 100% 0, 100% 100%, 50% 70%, 0 100%); transition: translate 0.2s var(--spring); }
  .pin.auto::before { inset: 0 4px 9px; background: color-mix(in oklch, var(--ink) 62%, var(--bg)); clip-path: polygon(0 0, 100% 0, 50% 100%); } .pin:hover::before { translate: 0 1.5px; } .pin:focus-visible { outline: 2px solid var(--focus); outline-offset: -2px; }
  .scroller { overflow: auto hidden; min-width: 0; } .heads { scrollbar-width: none; }
  /* Past four tracks it scrolls, so the picture above keeps its place. Half a row shows there's more. */
  .tall :is(.heads, .scroller) { overflow-y: auto; max-height: min(60vh, calc(var(--rule) + var(--strip) + var(--said) + 4.5 * (var(--row) + var(--gap2)))); } .tall .sheet { padding-bottom: 3em; }
  .sheet { position: relative; min-width: 100%; touch-action: none; }
  .film { height: var(--strip); } .sound { height: var(--row); } .voices { height: var(--said); }
  .time.sound { height: auto; }
  .lane { position: relative; flex: none; }
  .lane-head { flex: none; display: flex; align-items: center; gap: 2px; padding-block: 0; padding-inline: 12px 4px; position: relative; font-weight: 500; }
  .lane-head .name { flex: 1; border: 0; background: none; text-align: start; padding: 0.3em 0; font-weight: inherit; }
  .lane-head.on .name { font-weight: 650; } .lane-head.on::before { content: ''; position: absolute; inset-inline-start: 0; inset-block: 18%; width: 3px; border-radius: 3px; background: var(--pour); }
  .lane-head .icon { width: 2em; min-height: 2em; } .lane-head.mute .name { color: var(--soft); }
  .meter { position: absolute; inset-inline-start: 12px; inset-inline-end: 10px; bottom: 5px; height: 4px; border-radius: 4px; background: linear-gradient(to right, var(--calm) 55%, var(--warm) 82%, var(--hot) 97%); clip-path: inset(0 calc(100% - 100% * var(--up)) 0 0 round 4px); }
  .more { display: flex; align-items: center; gap: 0.35em; align-self: start; margin-block: 2px 0; margin-inline: 10px 4px; max-width: calc(100% - 14px); font-size: 0.92em; white-space: nowrap; } .more :global(svg) { flex: none; }
  .piece { position: absolute; inset-block: 0; border-radius: calc(var(--round) * 0.6); overflow: clip; background: color-mix(in oklch, var(--pour) 13%, var(--surface)); box-shadow: inset 0 0 0 1px var(--line); }
  .extra .piece { background: color-mix(in oklch, oklch(0.7 0.1 var(--h2)) 20%, var(--surface)); }
  .glides .piece:not(.lifted) { transition: left 0.2s var(--settle), width 0.2s var(--settle); }
  :global([data-sizing]) .piece.piece { transition: none; }
  .piece.lifted { z-index: 4; box-shadow: 0 6px 18px #0006, 0 0 0 2px var(--pour); opacity: 0.94; }
  .film .piece { background: #15181a; }
  .film b { position: absolute; left: 6px; top: 5px; max-width: calc(100% - 12px); padding: 0.1em 0.5em; border-radius: 5px; background: #000a; color: #fff; font-weight: 500; font-size: 0.8em; pointer-events: none; }
  .piece:focus-visible { outline: 2px solid var(--focus); outline-offset: -5px; }
  .mute .piece { opacity: 0.4; filter: saturate(0); }
  .said { position: absolute; inset-block: 1px; border: 0; border-radius: 6px; padding: 0 5px; text-align: start; font-size: 0.82em; background: color-mix(in oklch, var(--ink) 10%, var(--surface)); transition: background 0.15s; }
  .said.now { background: var(--pour); color: var(--on-pour); }
  /* A clip's handles are on its picture. Without one they span its own sound, never sounds that were added. */
  .piece-ring { position: absolute; top: calc(var(--rule) + var(--gap2)); height: calc(var(--n, 1) * (var(--row) + var(--gap2)) - var(--gap2)); pointer-events: none; }
  .piece-ring.strip { height: var(--strip); } 
  .sound .piece.chosen { box-shadow: inset 0 0 0 1.5px var(--pour); }
  .piece-ring::before { content: ''; position: absolute; inset: 0; border-radius: calc(var(--round) * 0.6); box-shadow: inset 0 0 0 2px var(--pour); }
  .grip { position: absolute; inset-block: 0; width: 11px; background: var(--pour); cursor: ew-resize; pointer-events: auto; display: grid; place-items: center; touch-action: none; }
  .grip::after { content: ''; width: 2px; height: min(40%, 22px); border-radius: 2px; background: var(--on-pour); opacity: 0.75; }
  .grip::before { content: ''; position: absolute; inset: 0 -5px; }
  .grip.start { left: -9px; border-radius: 6px 0 0 6px; } .grip.end { right: -9px; border-radius: 0 6px 6px 0; }
  .glides .piece-ring { transition: left 0.2s var(--settle), width 0.2s var(--settle); } .busy .piece-ring { transition: none; } :global([data-sizing]) .piece-ring.piece-ring { transition: none; }
  .now { position: absolute; z-index: 6; left: -1px; top: calc(0.35em + var(--low)); bottom: 0; width: 2px; background: var(--ink); pointer-events: none; }
  .now::before { content: ''; position: absolute; left: -5px; top: 0; width: 12px; height: 12px; border-radius: 4px 4px 6px 6px; background: var(--ink); clip-path: polygon(0 0, 100% 0, 100% 55%, 50% 100%, 0 55%); }
  /* The cutting tool: a dotted line down through every track, with the moment it would cut at. */
  .cutting .sheet { cursor: none; } .cutting .ruler { cursor: ew-resize; }
  .cutting .piece-ring { opacity: 0; }
  .cutter { position: absolute; z-index: 7; left: -1px; top: var(--low); bottom: 0; width: 2px; pointer-events: none; background: repeating-linear-gradient(var(--cutline) 0 5px, transparent 5px 9px); filter: drop-shadow(0 0 1px var(--bg)); --cutline: var(--hot); }
  .cutter b { position: absolute; left: 50%; top: 1px; translate: -50% 0; display: flex; align-items: center; gap: 4px; padding: 0.12em 0.55em; border-radius: 99px; background: var(--hot); color: #fff; font-size: 0.82em; font-weight: 600; white-space: nowrap; }
  .aimed { box-shadow: inset 0 0 0 1.5px color-mix(in oklch, var(--hot) 75%, transparent); }
  .gone { position: absolute; z-index: 4; --top: calc(var(--rule) + var(--gap2)); top: var(--top); height: calc(var(--above) + var(--n) * (var(--row) + var(--gap2)) - var(--gap2) - var(--top)); border-radius: 6px; pointer-events: none; display: grid; place-items: center;
    background: repeating-linear-gradient(-45deg, color-mix(in oklch, var(--hot) 46%, transparent) 0 7px, color-mix(in oklch, var(--hot) 28%, transparent) 7px 14px); box-shadow: inset 0 0 0 1.5px var(--hot); }
  .piece-ring.extra, .gone.extra { top: calc(var(--above) + var(--n) * (var(--row) + var(--gap2))); height: var(--row); }
  .gone b { padding: 0.15em 0.6em; border-radius: 99px; background: var(--hot); color: #fff; font-weight: 600; }
  @container (width < 560px) { .more span { display: none; } }
  @container page (width < 46em) { .time { grid-template-columns: 6.2em minmax(0, 1fr); } .lane-head { padding-inline-start: 9px; } .meter { inset-inline-start: 9px; } .more span { display: none; } }
</style>
