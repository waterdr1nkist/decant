<script lang="ts">
  // Edit video and Edit audio are this same page. One has a picture where the other has a big set of bars.
  import { open as choose } from '@tauri-apps/plugin-dialog'
  import { onDestroy, onMount, untrack } from 'svelte'
  import { local, t } from '../lang/index.svelte'
  import { mb, toGet } from '../lib/addon'
  import { addons } from '../lib/addons.svelte'
  import { api, precise } from '../lib/api'
  import { app, Job, queue, say, unsay } from '../lib/app.svelte'
  import Ask from '../lib/Ask.svelte'
  import CropBox from '../lib/CropBox.svelte'
  import Drop from '../lib/Drop.svelte'
  import Page from '../lib/Page.svelte'
  import Row from '../lib/Row.svelte'
  import Rows from '../lib/Rows.svelte'
  import SaveTo from '../lib/SaveTo.svelte'
  import { compressWith, discord, settings } from '../lib/settings.svelte'
  import Discord from '../lib/Discord.svelte'
  import TimeBox from '../lib/TimeBox.svelte'
  import { ArrowRight, Captions, FolderOpen, LoaderCircle, Music, Pause, Play, Plus, Redo2, Save, Scissors, SquareSplitHorizontal, Trash2, Undo2, ZoomIn, ZoomOut } from '../look/icons'
  import Bars from './Bars.svelte'
  import { boxFor, ratioOf, SHAPES, type Shape } from '../lib/crop'
  import { gap, type Edit } from './edit.svelte'
  import { Player } from './player.svelte'
  import { projects } from './projects.svelte'
  import type { Keep } from './source.svelte'
  import Grade from './Grade.svelte'
  import { pace, SPEEDS } from './cuts'
  import { FILMS, high, LOOKS } from './style'
  import Way from '../lib/Way.svelte'
  import Timeline from './Timeline.svelte'
  import Unfinished from './Unfinished.svelte'
  import { cleanOf } from './voice'
  import Voiceover from './Voiceover.svelte'
  import Voices from './Voices.svelte'
  import { letter } from '../lib/keynames'
  let { edit }: { edit: Edit } = $props()

  // svelte-ignore state_referenced_locally
  const video = edit.kind === 'video'
  const o = $derived(settings.sound)
  const jobs = $derived(queue.of(edit.kind))
  let drop = $state<Drop>()
  let line = $state<Timeline>()
  let screen = $state<HTMLElement>()
  let stage = $state({ w: 0, h: 0 })
  let voices = $state(false)
  // svelte-ignore state_referenced_locally
  const player = new Player(edit, () => screen)
  onMount(() => { screen?.append(...player.picture.slots.map((s) => s.el)) })
  onDestroy(() => player.end())

  const here = $derived(edit.here)
  /** The picture's size on screen, fitted inside the stage. */
  const fit = $derived.by(() => {
    const i = here?.source?.info
    if (!i?.width) return { w: 0, h: 0 }
    const k = Math.min(stage.w / i.width, stage.h / i.height)
    return { w: Math.round(i.width * k), h: Math.round(i.height * k) }
  })
  const pick = $derived(edit.pick)
  const track = $derived(edit.tracks.find((x) => (pick?.lane ? x.lane?.id === pick.lane.id : x.key === edit.row)) ?? edit.tracks[0])

  // Everything a track needs to be seen and heard is fetched as soon as it's on the timeline.
  $effect(() => { for (const x of edit.tracks) for (const p of x.pieces) p.source?.want(p.track, p.keep) })
  $effect(() => { if (edit.even) edit.measure() })
  // A clip that's added to a clean track, or one without vocals, gets the same done to it.
  $effect(() => { if (edit.behind.length && !edit.busy) untrack(() => void edit.catchUp()) })
  // While it's paused, whatever changes shows at once.
  $effect(() => {
    void edit.now; void edit.tracks; void edit.length
    for (const x of edit.tracks) for (const p of x.pieces) void p.source?.urls
    for (const c of edit.clips) { void edit.source(c.path)?.plays; void edit.source(c.path)?.url }
    if (!edit.playing) player.sync(false)
  })
  // Still pictures, for videos the window can't play.
  let still = $state('')
  $effect(() => {
    const h = here
    if (!video || !h?.source || h.source.plays) return
    const at = Math.min(h.clip.start + (edit.now - h.at) * pace(h.clip), h.source.info.duration - 0.1), path = h.clip.path
    const wait = setTimeout(() => api.videoFrame(path, Math.max(0, at)).then((b) => { URL.revokeObjectURL(still); still = URL.createObjectURL(new Blob([b], { type: 'image/jpeg' })) }, () => {}), edit.playing ? 0 : 90)
    return () => clearTimeout(wait)
  })
  onDestroy(() => URL.revokeObjectURL(still))

  // ---------------------------------------------------------------- files coming in

  /** Which half of the page files are being held over. */
  let half = $state<'join' | 'track'>('join')
  let zones = $state<HTMLElement>()
  $effect(() => {
    if (!app.dragging || !zones) return
    const r = zones.getBoundingClientRect()
    half = app.pointer.x > r.left + r.width / 2 ? 'track' : 'join'
  })
  $effect(() => {
    if (!app.incoming.length) return
    const paths = app.incoming, how = edit.empty ? 'join' : half
    app.incoming = []
    half = 'join'
    add(paths, how)
  })
  async function add(paths: string[], how: 'join' | 'track') {
    const slow = setTimeout(() => say(video ? 'Opening video' : 'Opening audio'), 500)
    try {
      const project = paths.find((p) => /\.decant$/i.test(p))
      if (project) return await projects.open(project)
      const files = await api.inspect(paths)
      const good = files.filter((f) => f.kind === 'audio' || f.kind === 'video')
      if (good.length < files.length || !files.length) say('Only audio and video files can be edited here.', true)
      await edit.add(good, how)
    } finally { clearTimeout(slow); unsay('Opening video'); unsay('Opening audio') }
  }
  const SOUNDS = $derived([...new Set([...(app.about?.sounds ?? ['mp3']), ...(app.about?.videos ?? ['mp4'])])])
  async function addSound() {
    const picked = await choose({ multiple: true, filters: [{ name: t('Supported files'), extensions: SOUNDS }] })
    if (picked) add([picked].flat(), 'track')
  }

  let narrator = $state<Voiceover>()
  function narrate() {
    if (video && edit.empty) return say('Add a video first. Then you can drop sounds onto it.', true)
    player.pause()
    void narrator!.open()
  }

  /** What opening a project has to ask first. */
  let asks = $state<Ask>()
  const q = $derived(projects.question)
  $effect(() => { const now = q; if (now && asks) void asks.ask().then(now.answer) })
  async function openProject() { player.pause(); await projects.browse() }

  // ---------------------------------------------------------------- making it

  function make() {
    player.pause()
    if (edit.behind.length && edit.busy) return say('The clip you added is still being worked on. Export it in a moment.')
    const small = video && settings.fitDiscord
    if (edit.untouched && !small) return say(video ? 'Nothing to export yet. Cut, crop or add something first.' : 'Nothing to export yet. Cut, fade or add something first.')
    const first = edit.source(edit.clips[0].path).name.replace(/\.[^.]+$/, ''), more = edit.clips.length - 1
    const job = new Job(edit.kind, more ? `${first} (+${more})` : first, { duration: edit.length, badge: small ? 'Discord' : undefined })
    job.target = video ? 'mp4' : o.target
    queue.add(job)
    edit.made = { mark: edit.mark(), job }
    queue.start(job, edit.work(small ? compressWith(discord(), settings.compress.gpu) : null), video ? settings.videoDir : settings.soundDir)
  }
  function setShape(s: Shape) {
    const c = pick?.clip ?? here?.clip
    if (!c) return
    const i = edit.source(c.path).info
    edit.do(() => { c.shape = s; c.crop = boxFor(s, i.width, i.height, c.crop) })
  }
  /** What the crop is for: the chosen clip, or the one in view when nothing is chosen. A sound has none. */
  const clip = $derived(pick ? pick.clip : here?.clip)

  function keys(e: KeyboardEvent) {
    if (e.ctrlKey && !e.altKey && letter(e).toLowerCase() === 's' && !edit.empty && !document.querySelector('dialog[open]')) { e.preventDefault(); void projects.save(edit, e.shiftKey); return }
    if ((edit.empty && !edit.canUndo) || e.altKey || (e.target as Element).closest('input:not([type=checkbox], [type=range]), textarea, dialog')) return
    const key = letter(e).toLowerCase(), on = !(e.target as Element).closest('select')
    if (e.ctrlKey) {
      if (key === 'z') { e.preventDefault(); if (e.shiftKey) edit.redo(); else edit.undo() }
      if (key === 'y') { e.preventDefault(); edit.redo() }
      return
    }
    if (key === ' ' && on && !(e.target as Element).closest('button, [type=checkbox]')) { e.preventDefault(); player.toggle() }
    if (!on || (e.target as Element).closest('[type=range]')) return
    const p = pick?.piece
    const did = {
      s: () => edit.split(), c: () => (edit.cutting = !edit.cutting), escape: () => (edit.cutting = false), delete: () => edit.remove(), backspace: () => edit.remove(),
      arrowleft: () => (edit.now = Math.max(0, edit.now - (e.shiftKey ? 1 : 1 / 30))), arrowright: () => (edit.now = Math.min(edit.length, edit.now + (e.shiftKey ? 1 : 1 / 30))),
      ']': () => edit.toMark(), home: () => (edit.now = 0), end: () => (edit.now = edit.length), '+': () => line?.closer(1.4), '=': () => line?.closer(1.4), '-': () => line?.closer(0.7),
      // The marker becomes the start or the end of whatever is chosen.
      i: () => { if (p) { const at = pick.extra ? pick.extra.at : edit.starts[edit.clips.indexOf(pick.clip!)]; edit.do(() => edit.trim(p, 'start', p.start + (edit.now - at) * pace(p))); if (pick.clip) edit.now = at } },
      o: () => { if (p) { const at = pick.extra ? pick.extra.at : edit.starts[edit.clips.indexOf(pick.clip!)]; edit.do(() => edit.trim(p, 'end', p.start + (edit.now - at) * pace(p))) } },
    }[key]
    if (did) { e.preventDefault(); did() }
  }
  const said = $derived(edit.captions && edit.heard ? edit.lines.find((l, i) => edit.now >= l.from && edit.now < Math.min(l.to + 0.35, edit.lines[i + 1]?.from ?? Infinity)) : undefined)
  const style = $derived(edit.style)
  const letters = $derived(here?.source ? Math.min(fit.h * 0.058, fit.w * 0.07) * style.size * LOOKS[style.look].times : 0)
  const KEEPS: [string, string][] = [['all', 'Everything'], ['music', 'Remove vocals'], ['voice', 'Only vocals']]
  let offer = $state<Ask>()
  const learned = $derived(addons.has('vocals-ai'))
  /** The question is asked because the basic method has just failed. */
  let stuck = $state(false)
  async function wanted(): Promise<'ai' | 'basic' | ''> {
    await addons.refresh()
    return learned ? 'ai' : (({ ok: 'ai', basic: 'basic' } as const)[await offer!.ask()] ?? '')
  }
  /** Separates a track, or puts it back. Asks before downloading the model. */
  async function vocals(what: string, how = settings.vocals) {
    const on = track
    if (!on) return
    if (what === 'all') return edit.keep(on, 'all')
    stuck = false
    if (how !== 'basic') how = await wanted()
    if (!how) return
    settings.vocals = how
    if (await edit.keep(on, `${what}${how === 'ai' ? ' ai' : ''}` as Keep) === 'mono') {
      // The basic method compares left with right, so there's nothing it can do here. The model can.
      stuck = true
      await addons.refresh()
      const had = learned
      if (await wanted() !== 'ai') return
      if (had) say('This audio is mono, so Decant used the AI model.')
      else settings.vocals = 'ai'
      await edit.keep(on, `${what} ai` as Keep)
    }
  }
  /** What the question below is about, and whether the basic way has just failed. */
  let need = $state<{ id: 'voice-denoise' | 'silero-vad'; stuck: boolean }>({ id: 'voice-denoise', stuck: false })
  let needs = $state<Ask>()
  const size = $derived.by(() => { const a = addons.of(need.id); return a ? mb(toGet(a, addons.all).size) : '' })
  /** The AI way if it's here or they'd like it, the basic one if not, and nothing if they'd rather not. */
  async function way(id: 'voice-denoise' | 'silero-vad', stuck = false): Promise<'ai' | 'basic' | ''> {
    await addons.refresh()
    if (addons.has(id)) return 'ai'
    need = { id, stuck }
    return ({ ok: 'ai', basic: 'basic' } as const)[await needs!.ask()] ?? ''
  }
  // ---------------------------------------------------------------- its colours, its speed and its size

  let better = $state<Way>()
  /** Runs what a select chose, then shows what it came to. */
  const settle = async (el: HTMLSelectElement, run: () => unknown, now: () => unknown) => { await run(); el.value = String(now() ?? '') }
  async function smoothen(c: NonNullable<typeof clip>, smooth: boolean) {
    if (!smooth) return edit.rate(c, pace(c))
    const how = await better!.way('slowmo-ai')
    if (how) edit.rate(c, pace(c), how === 'ai')
  }
  async function setLut(v: string) {
    if (v !== 'file') return edit.set('lut', v || undefined)
    const file = await choose({ filters: [{ name: 'LUT', extensions: ['cube'] }] })
    if (typeof file !== 'string') return
    // What can't be read says why, and nothing changes.
    await api.colourTable(file).then(() => edit.set('lut', file), (e) => say(String(e), true))
  }
  async function setDouble(on: boolean) { const how = on && (await better!.way('slowmo-ai')); if (how !== '') edit.set('double', how || undefined) }
  async function setLarger(times: number) { const how = times && (edit.finish.enlarge?.how ?? (await better!.way('upscaler'))); if (how !== '') edit.set('enlarge', how ? { times: times as 2 | 4, how } : undefined) }
  const last = (path: string) => path.split(/[\\/]/).pop() ?? path
  /** Frames are drawn by the AI, which takes its time. */
  const slow = $derived(video && (edit.finish.double === 'ai' || edit.finish.enlarge?.how === 'ai' || edit.clips.some((c) => c.smooth)))

  /** Where the strength is being dragged to. */
  let strength = $state<number | null>(null)
  const clean = $derived(cleanOf(track?.row.clean))
  async function cleanVoice(on: boolean, how: '' | 'ai' | 'basic' = settings.cleaner, strength = settings.cleanStrength) {
    const which = track
    if (!which) return
    if (!on) return edit.clean(which, undefined)
    if (how !== 'basic') how = await way('voice-denoise')
    if (!how) return
    Object.assign(settings, { cleaner: how, cleanStrength: strength })
    await edit.clean(which, `${how} ${strength}`)
    await addons.refresh()
  }
  async function cutDeadAir() {
    player.pause()
    let how: 'ai' | 'basic' | '' = await (settings.speechFinder === 'basic' ? addons.refresh().then(() => (addons.has('silero-vad') ? 'ai' : 'basic')) : way('silero-vad'))
    if (!how) return
    settings.speechFinder = how === 'basic' ? 'basic' : ''
    let n = await edit.cutDeadAir(how === 'ai')
    if (n === 0 && how === 'basic') {
      // It only hears how loud things are, so anything in the background fills every pause.
      how = await way('silero-vad', true)
      if (how !== 'ai') return
      settings.speechFinder = ''
      n = await edit.cutDeadAir(true)
    }
    await addons.refresh()
    if (n === null) return
    if (n === 'silent') say('No speech was found, so nothing was cut.')
    else if (n) say(n === 1 ? '1 pause cut out.' : `${n} pauses cut out.`, false, { label: 'Undo', go: () => edit.undo() })
    else say('There’s no dead air to cut.')
  }
</script>

<svelte:window onkeydown={keys} />

<Page wide title={video ? 'Edit video' : 'Edit audio'}>
  {#snippet actions()}
    {#if !edit.empty || edit.canUndo}
      <button class="btn bare icon" aria-label="Undo" title="Undo (Ctrl+Z)" disabled={!edit.canUndo} onclick={() => edit.undo()}><Undo2 size={18} /></button>
      <button class="btn bare icon" aria-label="Redo" title="Redo (Ctrl+Y)" disabled={!edit.canRedo} onclick={() => edit.redo()}><Redo2 size={18} /></button>
    {/if}
    <button class="btn bare icon" aria-label="Open project" title="Open project" onclick={openProject}><FolderOpen size={18} /></button>
    {#if !edit.empty}<button class="btn bare icon" aria-label="Save project" title="Save project (Ctrl+S)" onclick={() => projects.save(edit)}><Save size={18} /></button>{/if}
    {#if !edit.empty || edit.canUndo}<button class="btn" onclick={() => drop?.browse()}><Plus size={17} /><span>{video ? 'Add clips' : 'Add files'}</span></button>{/if}
  {/snippet}

  <div class={['desk', { hide: edit.empty }]}>
    <div class={['view', { video, wordy: voices }]}>
      <div class="stage" bind:clientWidth={stage.w} bind:clientHeight={stage.h}>
        {#if video}
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
          <div class="picture" style="width:{fit.w}px;height:{fit.h}px" onclick={() => player.toggle()}>
            <div class={['screen', { blank: here?.source && !here.source.plays }]} bind:this={screen}></div>
            {#if here?.source && !here.source.plays && still}<img src={still} alt="" draggable="false" />{/if}
            {#if edit.finish.lut}<Grade {player} lut={edit.finish.lut} still={here?.source && !here.source.plays ? still : ''} now={edit.playing || edit.now} />{/if}
            {#if here?.clip.crop && !edit.playing}<CropBox bind:area={here.clip.crop} w={fit.w} h={fit.h} ratio={ratioOf(here.clip.shape)} begin={() => edit.hold()} end={() => edit.release()} />
            {:else if here?.clip.crop}{const a = $derived(here.clip.crop)}<i class="cropped" style="left:{a.x * 100}%;top:{a.y * 100}%;width:{a.w * 100}%;height:{a.h * 100}%"></i>{/if}
            {#if said}
              {#key `${said.from} ${style.look}`}<p class="said {style.look} {style.place}" style="font-size:{letters}px;top:{high(style.place, fit.h > fit.w)}%;--lit:{style.colour || LOOKS[style.look].colour};--long:{Math.max(0.1, said.to + 0.35 - said.from)}s">{#each said.words as w, i}<span class={{ lit: edit.now >= w.from, on: edit.now >= w.from && edit.now < Math.max(w.to, w.from + 0.12) }}>{w.text}</span>{said.words[i + 1] ? gap(w.text, said.words[i + 1].text) : ''}{/each}</p>{/key}
            {/if}
          </div>
        {:else}
          <div class="spectrum"><Bars {player} playing={edit.playing} mirrored /></div>
          {#if said || (edit.heard && edit.lines.length)}<p class="lyric">{edit.lines.findLast((l) => l.from <= edit.now)?.words.map((w) => w.text).join(' ') ?? ''}</p>{/if}
        {/if}
      </div>
      {#if voices}<Voices {edit} close={() => (voices = false)} />{/if}
    </div>

    <div class="tools">
      <button class="btn pour icon play" aria-label={edit.playing ? 'Pause' : 'Play'} title="Play (Space)" onclick={() => player.toggle()}>{#if edit.playing}<Pause size={18} />{:else}<Play size={18} />{/if}</button>
      <span class="num at">{precise(edit.now)}<small class="soft">{` / ${precise(edit.length)}`}</small></span>
      {#if video}<div class="mini"><Bars {player} playing={edit.playing} /></div>{/if}
      <div class="knobs">
        <button class="btn" title="Split at playhead (S)" onclick={() => edit.split()}><SquareSplitHorizontal size={16} /><span>Split</span></button>
        <button class="btn" title="Click the timeline to split it there. Drag across it to cut a part out. (C)" aria-pressed={edit.cutting} onclick={() => (edit.cutting = !edit.cutting)}><Scissors size={16} /><span>Cut tool</span></button>
        <button class="btn icon" aria-label="Remove" title="Remove what’s selected (Delete)" disabled={edit.chosen === null} onclick={() => edit.remove()}><Trash2 size={16} /></button>
      </div>
      {#if edit.marks.length}<div class="knobs">
        <button class="btn" title="Jump to next marker (])" onclick={() => { player.pause(); edit.toMark() }}><ArrowRight size={16} /><span>Next marker</span></button>
        <button class="btn" title="Keeps 10 seconds on both sides of the nearest marker" aria-label="Trim around marker (±10 s)" onclick={() => { player.pause(); edit.trimAround() }}><Scissors size={16} /><span>Trim around marker (±10 s)</span></button>
      </div>{/if}
      <div class="knobs rest">
        <button class="btn bare icon" aria-label="Zoom out" title="Zoom out (−)" onclick={() => line?.closer(0.7)}><ZoomOut size={17} /></button>
        <button class="btn bare icon" aria-label="Zoom in" title="Zoom in (+ or Ctrl+scroll)" onclick={() => line?.closer(1.4)}><ZoomIn size={17} /></button>
      </div>
    </div>

    <Timeline bind:this={line} {edit} {player} {addSound} {narrate} />
    {#if edit.cutting}<p class="tip soft">Click to split. Drag to cut a part out. Press Esc when you’re done.</p>{/if}

    <div class="panel card">
      {#if pick}
        {const p = $derived(pick.piece)}
        {const at = $derived(pick.extra ? pick.extra.at : edit.starts[edit.clips.indexOf(pick.clip!)])}
        <div class="knobs">
          <b class="clip what" title={pick.source.name}>{pick.source.name}</b>
          <TimeBox label="Start" value={p.start} title="Start at current position (I)" set={(v) => { edit.do(() => edit.trim(p, 'start', v)); edit.now = at }} />
          <TimeBox label="End" value={p.end} title="End at current position (O)" set={(v) => edit.do(() => edit.trim(p, 'end', v))} />
          {#if pick.source.info.tracks.length}<label>Volume<input type="range" min="-24" max="18" step="1" value={p.gain} onpointerdown={() => edit.hold()} oninput={(e) => (p.gain = +e.currentTarget.value)} onchange={() => edit.release()} style="--at:{((p.gain + 24) / 42) * 100}%" /><span class="num soft db">{p.gain > 0 ? '+' : ''}{p.gain} dB</span></label>{/if}
        </div>
      {/if}
      {#if video && clip}<label class="crop">Crop<select value={clip.shape} onchange={(e) => setShape(e.currentTarget.value as Shape)}>{#each Object.entries(SHAPES) as [k, name]}<option value={k}>{t(name)}</option>{/each}</select></label>
        <label title="How fast this clip goes by. Its sound keeps its pitch.">Speed<select value={pace(clip)} onchange={(e) => edit.rate(clip, +e.currentTarget.value, !!clip.smooth)}>{#each SPEEDS as s}<option value={s}>{s === 1 ? t('Normal') : `${local(String(s))}×`}</option>{/each}</select></label>
        {#if pace(clip) < 1}<label title="Draws new frames between the ones there are, so slow motion doesn’t stutter. Shows in the exported video.">Smooth<input class="switch" type="checkbox" role="switch" checked={!!clip.smooth} onchange={async (e) => { const el = e.currentTarget; await smoothen(clip, el.checked); el.checked = !!clip.smooth }} /></label>{/if}{/if}
      {#if edit.tracks.length > 1}<i class="turn"></i>{/if}
      {#if track}
        {const r = $derived(track.row)}
        <div class="knobs">
          {#if edit.tracks.length > 1}<b class="clip what" title={track.name}><Music size={15} />{t(track.name)}</b>
            <label>Track volume<input type="range" min="-24" max="18" step="1" value={r.gain} onpointerdown={() => edit.hold()} oninput={(e) => edit.tune(track!, { gain: +e.currentTarget.value })} onchange={() => edit.release()} style="--at:{((r.gain + 24) / 42) * 100}%" /><span class="num soft db">{r.gain > 0 ? '+' : ''}{r.gain} dB</span></label>{/if}
          {const [what, how] = $derived(r.keep.split(' '))}
          <label title="Separates voices from music, on this PC.">Vocals<select value={what} disabled={!!edit.busy} onchange={async (e) => { const el = e.currentTarget; await vocals(el.value); el.value = track?.row.keep.split(' ')[0] ?? 'all' }}>{#each KEEPS as [k, name]}<option value={k}>{t(name)}</option>{/each}</select></label>
          <label title="The AI model tells voices and instruments apart far better. The basic method needs no download.">Method<select value={what === 'all' ? settings.vocals || 'ai' : how ?? 'basic'} disabled={!!edit.busy} onchange={async (e) => {
            const el = e.currentTarget, way = el.value as 'ai' | 'basic'
            if (what === 'all') { settings.vocals = way; return }
            await vocals(what, way); el.value = track?.row.keep.split(' ')[1] ?? 'basic'
          }}><option value="ai">AI model</option><option value="basic">Basic</option></select></label>
          <label title="Takes hiss, fans and other background noise out from behind a voice, on this PC.">Clean voice<input class="switch" type="checkbox" role="switch" checked={!!clean} disabled={!!edit.busy} onchange={async (e) => { const el = e.currentTarget; await cleanVoice(el.checked); el.checked = !!cleanOf(track?.row.clean) }} /></label>
          {#if clean}
            <label>Strength<input type="range" min="10" max="100" step="5" value={clean.strength} disabled={!!edit.busy} oninput={(e) => (strength = +e.currentTarget.value)} onchange={async (e) => { const el = e.currentTarget; await cleanVoice(true, clean.how, +el.value); strength = null; el.value = String(cleanOf(track?.row.clean)?.strength ?? settings.cleanStrength) }} style="--at:{(((strength ?? clean.strength) - 10) / 90) * 100}%" /><span class="num soft db">{strength ?? clean.strength}%</span></label>
            <label title="The AI model keeps the voice and takes out nearly everything else. The basic method turns down steady noise and needs no download.">Method<select value={clean.how} disabled={!!edit.busy} onchange={async (e) => { const el = e.currentTarget; settings.cleaner = el.value as 'ai' | 'basic'; await cleanVoice(true, settings.cleaner, clean.strength); el.value = cleanOf(track?.row.clean)?.how ?? 'basic' }}><option value="ai">AI model</option><option value="basic">Basic</option></select></label>
          {/if}
          {#if track.lane}<label title="Turns this track down whenever something is heard on the others.">Lower under voices<input class="switch" type="checkbox" role="switch" checked={track.lane.duck} onchange={(e) => { const on = e.currentTarget.checked; edit.do(() => edit.tune(track!, { duck: on })) }} /></label>
            <button class="btn" onclick={() => edit.drop(track!.lane!)}><Trash2 size={15} />Remove track</button>{/if}
        </div>
      {/if}
    </div>
    <div class="panel card">
      <label title="Brings quiet and loud parts to the same loudness, and keeps peaks from distorting.">Auto volume<input class="switch" type="checkbox" role="switch" bind:checked={edit.even} /></label>
      <button class="btn" aria-pressed={voices} onclick={() => (voices = !voices)}><Captions size={17} />{video ? 'Voices & captions' : 'Find voices'}</button>
      <button class="btn" title="Cuts out every part longer than 0.8 seconds in which nobody speaks" disabled={!!edit.busy || !edit.clips.some((c) => edit.source(c.path)?.info.tracks.length)} onclick={cutDeadAir}><Scissors size={16} />Cut dead air</button>
      {#if video}
        {const f = $derived(edit.finish)}
        <label title="Gives the whole video other colours.">Colour<select value={f.lut ?? ''} onchange={(e) => settle(e.currentTarget, () => setLut(e.currentTarget.value), () => edit.finish.lut)}>
          <option value="">Original</option>{#each Object.entries(FILMS) as [k, name]}<option value={k}>{t(name)}</option>{/each}
          {#if f.lut && !FILMS[f.lut]}<option value={f.lut}>{last(f.lut)}</option>{/if}<option value="file">Import .cube file…</option></select></label>
        <label title="Twice as many frames a second make movement look smoother.">Frame rate<select value={f.double ? '2' : ''} onchange={(e) => settle(e.currentTarget, () => setDouble(e.currentTarget.value === '2'), () => (edit.finish.double ? '2' : ''))}><option value="">Original</option><option value="2">2× fps</option></select></label>
        <label title="Makes the exported video larger, up to 4K.">Upscale<select value={f.enlarge?.times ?? ''} onchange={(e) => settle(e.currentTarget, () => setLarger(+e.currentTarget.value), () => edit.finish.enlarge?.times)}><option value="">Off</option><option value={2}>2×</option><option value={4}>4×</option></select></label>
        {#if f.enlarge}<label title="The AI model draws fine detail. The basic method only stretches the picture, and needs no download.">Method<select value={f.enlarge.how} onchange={(e) => settle(e.currentTarget, async () => { const how = e.currentTarget.value === 'ai' ? await better!.way('upscaler') : 'basic'; if (how) edit.set('enlarge', { times: f.enlarge!.times, how }) }, () => edit.finish.enlarge?.how)}><option value="ai">AI model</option><option value="basic">Basic</option></select></label>{/if}
        {#if edit.plain && !settings.fitDiscord && !edit.untouched}<label title="Saves in seconds with no quality loss. The video may start up to a few seconds earlier than the point you chose.">Trim without re-encoding<input class="switch" type="checkbox" role="switch" bind:checked={settings.fastTrim} /></label>{/if}
      {:else}
        <label>Fade in<select bind:value={o.fadeIn}>{#each [0, 0.5, 1, 2, 3, 5, 10] as n}<option value={n}>{n ? `${n} s` : 'None'}</option>{/each}</select></label>
        <label>Fade out<select bind:value={o.fadeOut}>{#each [0, 0.5, 1, 2, 3, 5, 10] as n}<option value={n}>{n ? `${n} s` : 'None'}</option>{/each}</select></label>
        <label>Format<select bind:value={o.target}>{#each [['mp3', 'MP3'], ['m4a', 'M4A'], ['wav', 'WAV'], ['flac', 'FLAC'], ['ogg', 'OGG'], ['opus', 'Opus']] as [v, name]}<option value={v}>{name}</option>{/each}</select></label>
      {/if}
      {#if edit.busy && !['Transcribing', 'Translating'].includes(edit.busy.text)}<span class="busy"><LoaderCircle size={17} class="spin" />{t(edit.busy.note || edit.busy.text)}{#if edit.busy.progress !== null}<b class="num">{Math.round(edit.busy.progress * 100)}%</b>{/if}<button class="link" onclick={() => edit.stop()}>Cancel</button></span>{/if}
      <button class="link clear" onclick={() => { player.pause(); edit.clear() }}>Clear all</button>
      {#if slow}<p class="tip soft wide">AI draws every frame one by one, so exporting can take many times longer than the video lasts. It works on up to 2 minutes of each clip, and shows once it’s exported.</p>{/if}
    </div>
  </div>

  {#if jobs.length}
    <Rows {jobs}>
      {#snippet row(job)}
        <Row {job} label={job.target} retry={() => queue.again(job)} />
      {/snippet}
    </Rows>
  {/if}
  <div class={['empty', { hide: !edit.empty }]}>
    {#if video}<Drop bind:this={drop} set="video" title="Drop a video to edit" hint="Cut parts out, join clips, add music and captions. The original is kept." button="Choose videos" extensions={app.about?.videos ?? ['mp4']} />
    {:else}<Drop bind:this={drop} set="sound" title="Drop audio to edit" hint="Cut, fade, join and mix several files. Drop a video to use its audio." button="Choose files" extensions={SOUNDS} />{/if}
    {#if edit.empty}<Unfinished {edit} />{/if}
  </div>
  {#snippet foot()}
    {#if video}<SaveTo bind:dir={settings.videoDir} />{:else}<SaveTo bind:dir={settings.soundDir} />{/if}
    {#if video}
      <Discord />
    {/if}
    <button class="btn pour big" disabled={edit.empty} onclick={make}>{video ? 'Export video' : 'Export audio'}</button>
  {/snippet}
</Page>

{#if app.dragging && !edit.empty}
  <div class="zones" bind:this={zones}>
    <div class={{ on: half === 'join' }}><Plus size={26} /><b>{video ? 'Join at the end' : 'Join at the end'}</b><small>{video ? 'Plays after the last clip' : 'Plays after the last file'}</small></div>
    <div class={{ on: half === 'track' }}><Music size={26} /><b>Add on its own track</b><small>Plays at the same time</small></div>
  </div>
{/if}

<Ask bind:this={asks} title={q?.about === 'lost' ? `Can’t find ${q.name}` : 'Replace the current edit?'} ok={q?.about === 'lost' ? 'Locate file…' : 'Replace'} danger={q?.about === 'replace'}>
  {#if q?.about === 'lost'}<p>It may have been moved or renamed since this project was saved.</p>{:else}<p>It hasn’t been saved. To keep it, cancel and save it as a project first.</p>{/if}
  {#snippet extra(close)}{#if q?.about === 'lost'}<button type="button" class="btn" onclick={() => close('without')}>Open without it</button>{/if}{/snippet}
</Ask>

<Way bind:this={better} />
<Voiceover bind:this={narrator} {edit} />

<Ask bind:this={needs} title={need.id === 'voice-denoise' ? 'Use AI to clean voices?' : 'Use AI to find speech?'} ok="Download">
  {#if need.id === 'voice-denoise'}<p>The AI model takes out nearly everything behind a voice: fans, traffic, keyboards. The basic method only turns down steady noise.</p>
  {:else if need.stuck}<p>The basic method found nothing quiet enough to cut. The AI model can tell speech from music, games and noise.</p>
  {:else}<p>The AI model tells speech from music, games and noise. The basic method goes by how loud it is, so it only works in a quiet recording.</p>{/if}
  <p class="soft">It’s a one-time {size} download. Your files stay on this PC.</p>
  {#snippet extra(close)}{#if !need.stuck}<button type="button" class="btn" onclick={() => close('basic')}>Use basic method</button>{/if}{/snippet}
</Ask>

<Ask bind:this={offer} title="Use AI to separate vocals?" ok="Download">
  {#if stuck}<p>This audio is mono, so the basic method can't separate its vocals. The AI model can.</p>
  {:else}<p>The AI model tells voices and instruments apart far better than the basic method, and works on mono audio too.</p>{/if}
  <p class="soft">It’s a one-time 59 MB download. Your files stay on this PC.</p>
  {#snippet extra(close)}{#if !stuck}<button type="button" class="btn" onclick={() => close('basic')}>Use basic method</button>{/if}{/snippet}
</Ask>

<style>
  .desk { display: flex; flex-direction: column; gap: 0.6em; flex: 1 0 auto; min-height: 100%; } .hide { display: none !important; }
  .view { flex: 1 1 0; min-height: 10em; display: flex; gap: 0.6em; } .view.wordy { min-height: min(24em, 62vh); } .view:not(.video) { min-height: 9em; }
  .stage { flex: 1; min-width: 0; position: relative; display: grid; place-items: center; overflow: hidden; border-radius: calc(var(--round) * 1.3); background: #0b0d0c; }
  .view:not(.video) .stage { background: var(--surface); border: 1px solid var(--line); }
  .picture { position: relative; overflow: clip; }
  .screen { position: absolute; inset: 0; } .screen.blank { visibility: hidden; }
  .screen :global(video) { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; }
  .picture > img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; }
  .cropped { position: absolute; box-shadow: 0 0 0 200vmax #0b0d0c; pointer-events: none; }
  /* Looks as the finished video will: see script() in edit.rs. */
  .said { position: absolute; left: 50%; translate: -50% -100%; width: max-content; max-width: 90%; margin: 0; text-align: center; white-space: pre-wrap; text-wrap: balance; pointer-events: none; color: #fff; line-height: 1.22; font-family: 'Segoe UI Variable Display', 'Segoe UI', var(--cjk), sans-serif; font-weight: 600;
    text-shadow: 0 0 0.16em #000c, 0 0.05em 0.14em #000b; animation: say 0.15s ease-out; }
  @keyframes say { from { opacity: 0; transform: translateY(30%); } }
  .said.middle { translate: -50% -50%; } .said.top { translate: -50% 0; }
  .plain span { opacity: 0.47; transition: opacity 0.11s, color 0.11s; } .plain .lit { opacity: 1; color: var(--lit); }
  .minimal { font-weight: 400; text-shadow: 0 0 0.12em #0009, 0 0.03em 0.1em #0009; animation: dim 0.16s ease-out; } .minimal span { opacity: 0; transition: opacity 0.18s; } .minimal .lit { opacity: 1; color: var(--lit); }
  /* The edge goes round the letters, half of it under them. */
  .pop, .cinema { text-shadow: none; paint-order: stroke fill; -webkit-text-stroke: 0.22em #000; }
  .pop { font-family: 'Segoe UI Black', 'Segoe UI', var(--cjk), sans-serif; font-weight: 900; } .pop span { display: inline-block; transition: color 0.07s, scale 0.09s; } .pop .on { color: var(--lit); scale: 1.1; }
  .cinema { -webkit-text-stroke-width: 0.14em; animation: dim 0.26s ease-out, drift var(--long) linear both; } .cinema span { transition: color 0.2s; } .cinema .lit { color: var(--lit); }
  .box { font-weight: 700; text-shadow: none; padding: 0.14em 0.36em 0.2em; background: #000000e1; } .box span { transition: color 0.06s; } .box .on { color: var(--lit); }
  @keyframes dim { from { opacity: 0; } } @keyframes drift { from { letter-spacing: 0.02em; } to { letter-spacing: 0.05em; } }
  .spectrum { position: absolute; inset: 1.4em 1.6em; }
  .lyric { position: absolute; inset: auto 1em 0.9em; text-align: center; font: 600 1.15em/1.3 var(--display); text-shadow: 0 0 8px var(--surface), 0 0 3px var(--surface); pointer-events: none; }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5em 1em; }
  .play { border-radius: 50%; width: 2.7em; min-height: 2.7em; }
  .at { min-width: 9.4em; font: 600 1.15em/1 var(--display); } .at small { font: 500 0.8em/1 var(--ui); }
  .mini { width: 9.5em; height: 2em; flex: 0 1 auto; min-width: 4em; }
  .knobs { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5em 0.9em; min-width: 0; } .tools .knobs { gap: 0.4em; } .rest { margin-inline-start: auto; }
  .tip { font-size: 0.92em; } .wide { flex-basis: 100%; }
  /* Close enough together that a clip's controls share one row in a window of the usual size. */
  .panel { display: flex; flex-wrap: wrap; align-items: center; gap: 0.7em 1.05em; padding: 0.75em 1em 0.9em; border-radius: calc(var(--round) * 1.3); background: var(--surface); border: 1px solid var(--line); }
  .panel label { display: flex; align-items: center; gap: 0.55em; font-weight: 500; } .panel input[type='range'] { width: 6em; } .panel .knobs { column-gap: 0.75em; } .db { min-width: 3.4em; font-weight: 400; }
  .what { display: flex; align-items: center; gap: 0.4em; max-width: 13em; font-weight: 650; }
  .busy { display: flex; align-items: center; gap: 0.5em; } .busy :global(.spin) { animation: turn 1s linear infinite; } @keyframes turn { to { rotate: 360deg; } }
  .turn { flex-basis: 100%; height: 0; margin-top: -0.7em; }
  .clear { margin-inline-start: auto; color: var(--soft); }
  .empty { flex: 1; display: flex; flex-direction: column; gap: 0.9em; min-height: 0; }
  .zones { position: absolute; z-index: 22; inset-block: calc(var(--top) + 0.4em) 1.6em; inset-inline: 1.2em 1.9em; display: grid; grid-template-columns: 1fr 1fr; gap: 0.8em; pointer-events: none; animation: say 0.15s ease-out; }
  .zones div { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 0.35em; text-align: center; border-radius: calc(var(--round) * 1.6); border: 2px dashed color-mix(in oklch, var(--pour) 70%, var(--ink)); background: color-mix(in oklch, var(--bg) 88%, transparent); transition: background 0.15s, scale 0.2s var(--spring), color 0.1s; }
  .zones .on { background: var(--pour); color: var(--on-pour); border-style: solid; border-color: transparent; scale: 1.01; } .zones b { font: 600 1.35em/1.2 var(--display); }
  @container page (width < 58em) { .mini { display: none; } }
  @container page (width < 48em) { .view { flex-direction: column; } .view :global(aside) { width: auto; max-height: 15em; } .tools .knobs .btn span { display: none; } }
</style>
