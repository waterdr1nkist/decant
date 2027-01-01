<script lang="ts">
  // Everything in the edit, laid out in time. Clips on top, then their sound, then sounds that were added.
  import { precise } from '../lib/api'
  import { Plus, Scissors, Volume2, VolumeX } from '../look/icons'
  import { still } from '../lib/feel'
  import { sound } from '../look/sound'
  import type { Clip, Edit, Extra, Track } from './edit.svelte'
  import Film from './Film.svelte'
  import type { Player } from './player.svelte'
  import Wave from './Wave.svelte'
  import { settings } from '../lib/settings.svelte'
  let { edit, player, addSound }: { edit: Edit; player: Player; addSound: () => void } = $props()

  /** Room at both ends, so the handles and the marker never touch the edge. */
  const PAD = 14
  let scroller = $state<HTMLElement>()
  let sheet = $state<HTMLElement>()
  let wide = $state(600)
  let at = $state(0)
  let zoom = $state(1)
  let held = $state<Held | null>(null)
  /** While something is being dragged the scale stands still, or it would run away from the pointer. */
  let frozen = $state(0)
  const span = $derived(Math.max(0.5, held ? Math.max(frozen, edit.reach) : edit.reach))
  const fit = $derived(Math.max(40, wide - PAD * 2) / span)
  const most = $derived(Math.max(1, 260 / fit))
  const scale = $derived(fit * Math.min(zoom, most))
  const view = $derived<[number, number]>([at - PAD, at - PAD + wide])
  const px = (t: number) => t * scale
  const time = (e: { clientX: number }) => Math.max(0, (e.clientX - sheet!.getBoundingClientRect().left - PAD) / scale)
  const STEPS = [0.1, 0.2, 0.5, 1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 1800, 3600]
  const step = $derived(STEPS.find((s) => s * scale > 64) ?? 7200)
  const marks = $derived.by(() => { const out: number[] = []; for (let n = Math.max(0, Math.floor(view[0] / scale / step)); n * step * scale < Math.min(view[1], px(span) + 1); n++) out.push(n * step); return out })
  const stamp = (s: number) => { const m = Math.floor(s / 60), r = s - m * 60; return `${m}:${step < 1 ? r.toFixed(1).padStart(4, '0') : String(Math.round(r)).padStart(2, '0')}` }

  /** Whether there's room for a time before the end of the sheet. Its tick is drawn either way. */
  const roomy = (m: number) => PAD + px(m) + 9 + stamp(m).length * 7 <= Math.max(wide, px(span) + PAD * 2)

  type Held = { what: 'scrub' | 'clip' | 'extra' | 'start' | 'end' | 'cut'; id: number; x: number; moved: boolean; from: number; origin: number; dx: number }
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
  /** To a nearby cut, edge or the marker, so things line up without trying. */
  function snap(t: number, skip = -1, marker = true) {
    const spots = [0, ...(marker ? [edit.now] : []), ...edit.starts, edit.main, ...edit.lanes.flatMap((l) => l.items.filter((i) => i.id !== skip).flatMap((i) => [i.at, i.at + i.end - i.start]))]
    const near = spots.reduce((a, s) => (Math.abs(s - t) < Math.abs(a - t) ? s : a), Infinity)
    return Math.abs(near - t) * scale < 7 ? near : t
  }
  function down(e: PointerEvent) {
    if (e.button || !sheet) return
    const el = e.target as Element, id = Number(el.closest<HTMLElement>('[data-id]')?.dataset.id ?? -1), side = el.closest<HTMLElement>('[data-side]')?.dataset.side as 'start' | 'end' | undefined
    const t = time(e), piece = all.find((p) => p.id === id)
    frozen = edit.reach
    sheet.setPointerCapture(e.pointerId)
    const begin = (what: Held['what'], origin = 0) => (held = { what, id, x: e.clientX, moved: false, from: t, origin, dx: 0 })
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
    const t = time(e)
    if (edit.cutting && !held) { line = Math.min(snap(t), edit.reach); over = Number((e.target as Element).closest<HTMLElement>('[data-id]')?.dataset.id ?? -1) }
    if (!held) return
    // Dragging past an edge brings more of the timeline in.
    const r = scroller!.getBoundingClientRect()
    if (e.clientX > r.right - 18) scroller!.scrollLeft += 10; else if (e.clientX < r.left + 18) scroller!.scrollLeft -= 10
    const dx = e.clientX - held.x, piece = all.find((p) => p.id === held!.id)
    held.dx = dx
    if (held.what === 'scrub') { edit.now = Math.min(snap(t, -1, false), edit.length); return }
    if (held.what === 'cut') { line = Math.min(snap(t), edit.reach); return }
    if (!piece) return
    if (held.what === 'start' || held.what === 'end') {
      const was = held.origin, i = edit.clips.findIndex((c) => c.id === piece.id), place = i < 0 ? (piece as Extra).at : edit.starts[i]
      let to = was + dx / scale
      if (held.what === 'end') to = piece.start + snap(place + to - piece.start, piece.id) - place
      edit.trim(piece, held.what, to)
      held.moved = true
      // Shows the frame the cut lands on.
      if (i >= 0) edit.now = held.what === 'start' ? edit.starts[i] : Math.max(0, edit.starts[i] + piece.end - piece.start - 0.04)
      return
    }
    if (!held.moved) { if (Math.abs(dx) < 5) return; held.moved = true; edit.hold() }
    if ('at' in piece) {
      const to = held.origin + dx / scale, long = piece.end - piece.start
      // Either end may catch on something.
      const a = snap(to, piece.id), b = snap(to + long, piece.id) - long
      edit.slide(piece, a !== to ? a : b)
      return
    }
    const i = edit.clips.findIndex((c) => c.id === piece.id)
    const mid = held.origin + dx / scale + (piece.end - piece.start) / 2
    let to = i
    while (to > 0 && mid < edit.starts[to - 1] + (edit.clips[to - 1].end - edit.clips[to - 1].start) / 2) to--
    while (to < edit.clips.length - 1 && mid > edit.starts[to + 1] + (edit.clips[to + 1].end - edit.clips[to + 1].start) / 2) to++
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
  const nudge = (e: KeyboardEvent, p: Clip | Extra, side: 'start' | 'end') => {
    const by = { ArrowLeft: -0.1, ArrowRight: 0.1, PageDown: -1, PageUp: 1 }[e.key]
    if (!by) return
    e.preventDefault()
    e.stopPropagation()
    edit.do(() => edit.trim(p, side, p[side] + by))
  }
  /** While the front of a clip is dragged, its far end stays where it is. It closes up when let go. */
  const shift = (i: number) => (held?.what === 'start' && i >= 0 && edit.clips[i]?.id !== undefined && i >= edit.clips.findIndex((c) => c.id === held!.id) && edit.clips.some((c) => c.id === held!.id) ? edit.clips.find((c) => c.id === held!.id)!.start - held.origin : 0)
  const drag = (id: number, i: number) => (held?.what === 'clip' && held.moved && held.id === id ? held.origin + held.dx / scale - edit.starts[i] : 0)
  const place = (i: number, id: number) => px(edit.starts[i] + shift(i) + drag(id, i))
  const seen = (left: number): [number, number] => [view[0] - left, view[1] - left]
  const glides = $derived(!still() && held?.what !== 'start' && held?.what !== 'end')
  const meter = (t: Track) => Math.max(0, Math.min(1, ((player.heard[t.key] ?? -60) + 48) / 48))
  const name = (path: string) => edit.source(path)?.name ?? ''
</script>

<div class={['time', edit.kind, { glides, cutting: edit.cutting, busy: !!held }]}>
  <div class="heads">
    <div class="ruler"></div>
    {#if edit.kind === 'video'}<div class="head film"><span class="clip">Video</span></div>{/if}
    {#if edit.heard}<div class="head voices"><span class="clip">{edit.kind === 'video' ? 'Captions' : 'Voices'}</span></div>{/if}
    {#each edit.tracks as track (track.key)}
      <div class={['head sound', { on: edit.row === track.key, mute: track.row.mute }]}>
        <button class="name clip" title={track.name} aria-pressed={edit.row === track.key} onclick={() => (edit.row = track.key)}>{track.name}</button>
        <button class="btn bare icon" aria-label={track.row.mute ? 'Unmute' : 'Mute'} title={track.row.mute ? 'Unmute' : 'Mute'} aria-pressed={track.row.mute} onclick={() => edit.do(() => edit.tune(track, { mute: !track.row.mute }))}>{#if track.row.mute}<VolumeX size={16} />{:else}<Volume2 size={16} />{/if}</button>
        <i class="meter" style="--up:{meter(track)}"></i>
      </div>
    {/each}
    <button class="more link" onclick={addSound}><Plus size={14} /><span>Add audio track</span></button>
  </div>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="scroller" bind:this={scroller} bind:clientWidth={wide} onscroll={(e) => (at = e.currentTarget.scrollLeft)} onwheel={wheel}>
    <div class="sheet" bind:this={sheet} style="width:{px(span) + PAD * 2}px" onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up} onpointerleave={() => { if (!held) line = null }} role="group" aria-label="Timeline">
      <div class="ruler num">{#each marks as m (m)}<span style="left:{PAD + px(m)}px">{roomy(m) ? stamp(m) : ''}</span>{/each}</div>
      {#if edit.kind === 'video'}
        <div class="lane film">
          {#each edit.clips as c, i (c.id)}
            {const s = $derived(edit.source(c.path))}
            <div class={['piece', { chosen: edit.chosen === c.id, lifted: held?.what === 'clip' && held.moved && held.id === c.id, aimed: edit.cutting && line !== null && !edit.lanes.some((l) => l.items.some((x) => x.id === over)) }]} data-id={c.id} style="left:{PAD + place(i, c.id)}px;width:{px(c.end - c.start)}px" title={name(c.path)}>
              {#if s}<Film strip={s.strip} duration={s.info.duration} start={c.start} end={c.end} {scale} view={seen(place(i, c.id))} />{/if}
              {#if px(c.end - c.start) > 70}<b class="clip">{name(c.path)}</b>{/if}
            </div>
          {/each}
        </div>
      {/if}
      {#if edit.heard}
        <div class="lane voices">
          {#each edit.lines as l, i (i)}<button class={['said clip', { now: edit.now >= l.from && edit.now < l.to }]} style="left:{PAD + px(l.from)}px;width:{Math.max(3, px(l.to - l.from) - 2)}px" title={l.words.map((w) => w.text).join(' ')} onpointerdown={(e) => { if (!edit.cutting) { e.stopPropagation(); edit.now = l.from } }}>{#if px(l.to - l.from) > 26}{l.words.map((w) => w.text).join(' ')}{/if}</button>{/each}
        </div>
      {/if}
      {#each edit.tracks as track (track.key)}
        <div class={['lane sound', { mute: track.row.mute, extra: track.lane }]} data-row={track.key}>
          {#each track.pieces as p (p.key)}
            {const id = $derived(Number(p.key.split(' ')[0]))}
            {const i = $derived(track.lane ? -1 : edit.clips.findIndex((c) => c.id === id))}
            {const left = $derived(track.lane ? px(p.at) : place(i, id))}
            <div class={['piece', { chosen: edit.chosen === id, lifted: held?.what === 'clip' && held.moved && held.id === id, aimed: edit.cutting && line !== null && (track.lane ? over === id : !edit.lanes.some((l) => l.items.some((x) => x.id === over))) }]} data-id={id} style="left:{PAD + left}px;width:{px(p.end - p.start)}px" title={p.source.name}>
              <Wave wave={p.source.waves[`${p.track} ${p.keep}`]} duration={p.source.info.duration} start={p.start} end={p.end} gain={p.gain} {scale} view={seen(left)}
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
        <div class={['frame', { extra: lane >= 0, strip: edit.kind === 'video' }]} data-id={p.id} style="left:{PAD + left}px;width:{px(p.end - p.start)}px;{lane >= 0 ? `top:calc(var(--rule) + var(--gap2)${edit.kind === 'video' ? ' + var(--strip) + var(--gap2)' : ''}${edit.heard ? ' + var(--said) + var(--gap2)' : ''} + ${lane} * (var(--row) + var(--gap2)))` : `--n:${edit.tracks.length - edit.lanes.length}`}">
          {#each ['start', 'end'] as const as side}
            <div class="grip {side}" data-side={side} role="slider" tabindex="0" aria-label={side === 'start' ? 'Start' : 'End'} aria-valuemin={0} aria-valuemax={edit.pick.source.info.duration} aria-valuenow={p[side]} aria-valuetext={precise(p[side])} onkeydown={(e) => nudge(e, p, side)}></div>
          {/each}
        </div>
      {/if}
      {#if gone}<div class="gone" style="left:{PAD + px(gone.from)}px;width:{px(gone.to - gone.from)}px"><b class="num">−{precise(gone.to - gone.from)}</b></div>{/if}
      <div class="now" style="transform:translateX({PAD + px(edit.now)}px)"></div>
      {#if edit.cutting && line !== null}<div class="cutter" style="transform:translateX({PAD + px(line)}px)"><b class="num"><Scissors size={12} />{precise(line)}</b></div>{/if}
    </div>
  </div>
</div>

<style>
  .time { --strip: 3.9em; --row: 3.3em; --said: 1.9em; --rule: 1.9em; --gap2: 5px; flex: none; display: grid; grid-template-columns: 9.5em minmax(0, 1fr); border-radius: calc(var(--round) * 1.3); background: var(--sunk); overflow: clip; container-type: inline-size; }
  .time.sound { --row: clamp(3.3em, 12vh, 6em); }
  .heads, .sheet { display: flex; flex-direction: column; gap: var(--gap2); padding-bottom: 10px; }
  .heads { border-right: 1px solid var(--line); background: color-mix(in oklch, var(--surface) 55%, var(--sunk)); }
  .ruler { height: var(--rule); flex: none; position: relative; }
  .sheet .ruler { overflow: clip; cursor: ew-resize; color: var(--soft); font-size: 0.82em; height: calc(var(--rule) / 0.82); }
  .ruler span { position: absolute; bottom: 0.25em; min-height: 1.1em; padding-left: 5px; border-left: 1px solid var(--line); line-height: 1.1; }
  .scroller { overflow: auto hidden; min-width: 0; }
  .sheet { position: relative; min-width: 100%; touch-action: none; }
  .film { height: var(--strip); } .sound { height: var(--row); } .voices { height: var(--said); }
  .time.sound { height: auto; }
  .lane { position: relative; flex: none; }
  .head { flex: none; display: flex; align-items: center; gap: 2px; padding: 0 4px 0 12px; position: relative; font-weight: 500; }
  .head .name { flex: 1; border: 0; background: none; text-align: left; padding: 0.3em 0; font-weight: inherit; }
  .head.on .name { font-weight: 650; } .head.on::before { content: ''; position: absolute; left: 0; inset-block: 18%; width: 3px; border-radius: 3px; background: var(--pour); }
  .head .icon { width: 2em; min-height: 2em; } .head.mute .name { color: var(--soft); }
  .meter { position: absolute; left: 12px; right: 10px; bottom: 5px; height: 4px; border-radius: 4px; background: linear-gradient(to right, var(--calm) 55%, var(--warm) 82%, var(--hot) 97%); clip-path: inset(0 calc(100% - 100% * var(--up)) 0 0 round 4px); }
  .more { display: flex; align-items: center; gap: 0.35em; align-self: start; margin: 2px 8px 0 10px; font-size: 0.92em; white-space: nowrap; }
  .piece { position: absolute; inset-block: 0; border-radius: calc(var(--round) * 0.6); overflow: clip; background: color-mix(in oklch, var(--pour) 13%, var(--surface)); box-shadow: inset 0 0 0 1px var(--line); }
  .extra .piece { background: color-mix(in oklch, oklch(0.7 0.1 var(--h2)) 20%, var(--surface)); }
  .glides .piece:not(.lifted) { transition: left 0.2s var(--settle), width 0.2s var(--settle); }
  :global([data-sizing]) .piece.piece { transition: none; }
  .piece.lifted { z-index: 4; box-shadow: 0 6px 18px #0006, 0 0 0 2px var(--pour); opacity: 0.94; }
  .film .piece { background: #15181a; }
  .film b { position: absolute; left: 6px; top: 5px; max-width: calc(100% - 12px); padding: 0.1em 0.5em; border-radius: 5px; background: #000a; color: #fff; font-weight: 500; font-size: 0.8em; pointer-events: none; }
  .mute .piece { opacity: 0.4; filter: saturate(0); }
  .said { position: absolute; inset-block: 1px; border: 0; border-radius: 6px; padding: 0 5px; text-align: left; font-size: 0.82em; background: color-mix(in oklch, var(--ink) 10%, var(--surface)); transition: background 0.15s; }
  .said.now { background: var(--pour); color: var(--on-pour); }
  /* A clip's handles are on its picture. Without one they span its own sound, never sounds that were added. */
  .frame { position: absolute; top: calc(var(--rule) + var(--gap2)); height: calc(var(--n, 1) * (var(--row) + var(--gap2)) - var(--gap2)); pointer-events: none; }
  .frame.strip { height: var(--strip); } .frame.extra { height: var(--row); }
  .sound .piece.chosen { box-shadow: inset 0 0 0 1.5px var(--pour); }
  .frame::before { content: ''; position: absolute; inset: 0; border-radius: calc(var(--round) * 0.6); box-shadow: inset 0 0 0 2px var(--pour); }
  .grip { position: absolute; inset-block: 0; width: 11px; background: var(--pour); cursor: ew-resize; pointer-events: auto; display: grid; place-items: center; touch-action: none; }
  .grip::after { content: ''; width: 2px; height: min(40%, 22px); border-radius: 2px; background: var(--on-pour); opacity: 0.75; }
  .grip::before { content: ''; position: absolute; inset: 0 -5px; }
  .grip.start { left: -9px; border-radius: 6px 0 0 6px; } .grip.end { right: -9px; border-radius: 0 6px 6px 0; }
  .glides .frame { transition: left 0.2s var(--settle), width 0.2s var(--settle); } .busy .frame { transition: none; } :global([data-sizing]) .frame.frame { transition: none; }
  .now { position: absolute; z-index: 6; left: -1px; top: 0.35em; bottom: 0; width: 2px; background: var(--ink); pointer-events: none; }
  .now::before { content: ''; position: absolute; left: -5px; top: 0; width: 12px; height: 12px; border-radius: 4px 4px 6px 6px; background: var(--ink); clip-path: polygon(0 0, 100% 0, 100% 55%, 50% 100%, 0 55%); }
  /* The cutting tool: a dotted line down through every track, with the moment it would cut at. */
  .cutting .sheet { cursor: none; } .cutting .ruler { cursor: ew-resize; }
  .cutting .frame { opacity: 0; }
  .cutter { position: absolute; z-index: 7; left: -1px; top: 0; bottom: 0; width: 2px; pointer-events: none; background: repeating-linear-gradient(var(--cutline) 0 5px, transparent 5px 9px); filter: drop-shadow(0 0 1px var(--bg)); --cutline: var(--hot); }
  .cutter b { position: absolute; left: 50%; top: 1px; translate: -50% 0; display: flex; align-items: center; gap: 4px; padding: 0.12em 0.55em; border-radius: 99px; background: var(--hot); color: #fff; font-size: 0.82em; font-weight: 600; white-space: nowrap; }
  .aimed { box-shadow: inset 0 0 0 1.5px color-mix(in oklch, var(--hot) 75%, transparent); }
  .gone { position: absolute; z-index: 5; top: calc(var(--rule) + 2px); bottom: 8px; border-radius: 6px; pointer-events: none; display: grid; place-items: center;
    background: repeating-linear-gradient(-45deg, color-mix(in oklch, var(--hot) 46%, transparent) 0 7px, color-mix(in oklch, var(--hot) 28%, transparent) 7px 14px); box-shadow: inset 0 0 0 1.5px var(--hot); }
  .gone b { padding: 0.15em 0.6em; border-radius: 99px; background: var(--hot); color: #fff; font-weight: 600; }
  @container (width < 560px) { .more span { display: none; } }
  @container page (width < 46em) { .time { grid-template-columns: 6.2em minmax(0, 1fr); } .head { padding-left: 9px; } .meter { left: 9px; } .more span { display: none; } }
</style>
