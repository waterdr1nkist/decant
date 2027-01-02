<script lang="ts">
  // One clip, large, with what people do to clips most: cut off the ends, mute a track, send it.
  import Badge from './Badge.svelte'
  import Controls from './Controls.svelte'
  import { onDestroy, untrack } from 'svelte'
  import { ArrowRight, Copy, ExternalLink, FolderOpen, History, Maximize, Minimize2, Pause, Play, RotateCcw, Save, Scissors, Smartphone, Star, Trash2, Volume2, VolumeX } from '../look/icons'
  import { t, lang, local } from '../lang/index.svelte'
  import { api, clock, precise, size } from '../lib/api'
  import { Job, queue, say, show } from '../lib/app.svelte'
  import { library, type Clip } from '../lib/clips.svelte'
  import Discord from '../lib/Discord.svelte'
  import { fill, frame } from '../lib/frame.svelte'
  import { lens } from '../lib/glass'
  import { near } from '../lib/near.svelte'
  import { context, type Choice } from '../lib/ContextMenu.svelte'
  import Seg from '../lib/Seg.svelte'
  import Way from '../lib/Way.svelte'
  import { around, highlight, nearest, next } from './marks'
  import { compressWith, discord, settings } from '../lib/settings.svelte'
  import Film from '../edit/Film.svelte'
  import { holds, open, type Source } from '../edit/source.svelte'
  import Wave from '../edit/Wave.svelte'
  import { letter } from '../lib/keynames'
  let { clip, step, remove, copy }: { clip: Clip; step: (by: number) => void; remove: () => void; copy: () => void } = $props()

  let src = $state.raw<Source | null>(null)
  let trouble = $state('')
  let video = $state<HTMLVideoElement>()
  let voices = $state<Record<number, HTMLAudioElement>>({})
  let playing = $state(false)
  let now = $state(0), start = $state(0), end = $state(0)
  let off = $state.raw<number[]>([])
  let wide = $state(0)
  let bar = $state<HTMLElement>(), stage = $state<HTMLElement>()
  let controls = $state<Controls>()
  const long = $derived(src?.info.duration ?? 0)
  const scale = $derived(long ? wide / long : 0)
  const name = untrack(() => clip.name)
  onDestroy(holds(() => (src ? [src] : [])))
  open(untrack(() => clip.path), name, true).then((s) => {
    if (!s.video) { trouble = 'This file has no picture.'; return }
    src = s
    end = s.info.duration
    // On from where it was being watched, unless that was the end.
    if (library.at < end - 0.5) now = library.at
    library.at = 0
    s.tracks.forEach((a) => s.see(a.index, 'all'))
  }, (e) => (trouble = String(e)))

  // The window only plays a file's first track. That's everything together, or the only one, until something is muted. Then each plays by itself.
  const mixed = $derived(!!src && src.tracks.length < src.info.tracks.length)
  const apart = $derived(!!src && src.tracks.length > 1 && (!mixed || off.length > 0))
  // Each track is only copied out of the file once it's needed, which for most clips is never. What's muted is silent at once, and the rest joins in when it's ready.
  $effect(() => { if (apart) src!.tracks.forEach((a) => src!.hear(a.index, 'all')) })
  const quiet = $derived(apart || (src?.tracks.length === 1 && off.length === 1))
  const call = (n: string, i: number) => n || (src!.tracks.length > 1 ? `Track ${i + 1}` : 'Sound')
  const mute = (track: number) => { off = off.includes(track) ? off.filter((n) => n !== track) : [...off, track] }

  let tock = 0
  function tick() {
    if (!video) return
    if (!video.seeking) now = video.currentTime
    if (playing && now >= end - 0.01) { pause(); now = end }
    for (const v of Object.values(voices)) {
      if (!v) continue
      v.volume = settings.clipVolume
      if (!playing || !apart || video.seeking || video.readyState < 3) { v.pause(); continue }
      const gap = v.currentTime - video.currentTime
      if (Math.abs(gap) > 0.2) v.currentTime = video.currentTime
      // Too small to hear, and it keeps sound and picture together.
      v.playbackRate = Math.abs(gap) < 0.015 ? 1 : 1 - Math.max(-0.05, Math.min(0.05, gap))
      if (v.paused) v.play().catch(() => {})
    }
    if (playing) tock = requestAnimationFrame(tick)
  }
  function play() {
    if (!video || !src?.plays) return
    if (now >= end - 0.05 || now < start - 0.05) seek(start)
    playing = true
    video.play().catch(() => (playing = false))
    cancelAnimationFrame(tock)
    tock = requestAnimationFrame(tick)
  }
  function pause() { playing = false; video?.pause(); for (const v of Object.values(voices)) v?.pause() }
  const toggle = () => (playing ? pause() : play())
  function seek(to: number) {
    now = Math.max(0, Math.min(long, to))
    if (!video) return
    video.currentTime = Math.min(now, long - 0.02)
    for (const v of Object.values(voices)) if (v) v.currentTime = now
  }
  onDestroy(() => cancelAnimationFrame(tock))
  const full = () => fill(stage!).catch(() => {})

  const LEAST = 0.3
  const setStart = (to: number) => { start = Math.max(0, Math.min(end - LEAST, to)); if (start < 0.05) start = 0 }
  const setEnd = (to: number) => { end = Math.min(long, Math.max(start + LEAST, to)); if (end > long - 0.05) end = long }
  // ---- moments that were marked while recording
  const marks = $derived(clip.marks.filter((m) => !long || m.at <= long))
  function jump() { const m = next(marks, now); if (m) { pause(); seek(m.at) } }
  /** Ten seconds on both sides of the marker that's nearest. */
  function trimTo(at = nearest(marks, now)?.at) { if (at === undefined || !long) return; pause(); [start, end] = around(at, 0, long); seek(at) }
  const pinned = (at: number) => (): Choice[] => [{ label: 'Go to marker', icon: ArrowRight, go: () => { pause(); seek(at) } }, { label: 'Trim around marker (±10 s)', icon: Scissors, go: () => trimTo(at) }]
  let held = $state<'start' | 'end' | 'now' | null>(null)
  function grab(e: PointerEvent, what: typeof held) {
    if (e.button || !long) return
    e.stopPropagation()
    pause()
    held = what
    bar!.setPointerCapture(e.pointerId)
    move(e)
  }
  function move(e: PointerEvent) {
    if (!held) return
    const at = ((e.clientX - bar!.getBoundingClientRect().left) / wide) * long
    if (held === 'start') setStart(at); else if (held === 'end') setEnd(at)
    seek(held === 'start' ? start : held === 'end' ? end : at)
  }
  function nudge(e: KeyboardEvent, set: (to: number) => void, was: number) {
    const by = ({ ArrowLeft: -0.1, ArrowRight: 0.1 } as Record<string, number>)[e.key]
    if (!by) return
    e.preventDefault(); e.stopPropagation()
    pause()
    set(was + by * (e.shiftKey ? 10 : 1))
    seek(set === setStart ? start : end)
  }
  function keys(e: KeyboardEvent) {
    const on = e.target as HTMLElement
    if (e.ctrlKey || e.altKey || document.querySelector('dialog[open]') || on.closest('input:not([type=checkbox], [type=range]), select, textarea')) return
    const go: Record<string, () => void> = {
      ' ': toggle, ArrowLeft: () => seek(now - (e.shiftKey ? 5 : 1)), ArrowRight: () => seek(now + (e.shiftKey ? 5 : 1)), i: () => setStart(now), o: () => setEnd(now), ']': jump, f: full, m: () => controls?.mute(),
      PageUp: () => step(-1), PageDown: () => step(1), Delete: remove, Escape: () => { if (frame.film) full(); else library.open = null },
    }
    const act = go[letter(e)]
    // Space on a button presses that button, and arrows on a slider move it.
    if (!act || (e.key === ' ' && on.closest('button, [type=checkbox]')) || (e.key.startsWith('Arrow') && on.matches('[type=range]:not(.seek)'))) return
    e.preventDefault()
    act()
  }

  let job = $state<Job | null>(null)
  const cut = $derived(start > 0.02 || end < long - 0.02)
  const changed = $derived(cut || off.length > 0)
  function save() {
    if (!src) return
    if (!changed && !settings.fitDiscord) { say('Nothing to save yet. Trim the clip or mute a track first.'); return }
    job = new Job('clips', clip.name, { path: clip.path, kind: 'video', duration: end - start, badge: settings.fitDiscord ? 'Discord' : undefined })
    queue.add(job)
    queue.start(job, {
      kind: 'clip', cut: { src: clip.path, start, end, tracks: off.length ? src.tracks.map((a) => a.index).filter((n) => !off.includes(n)) : null, gpu: settings.compress.gpu, fast: false },
      fit: settings.fitDiscord ? compressWith(discord(), settings.compress.gpu) : null,
    }, null)
  }
  // ---- the best moment again, slowly
  let better = $state<Way>()
  let slowing = $state(false)
  let slower = $state<'0.5' | '0.25'>('0.5')
  const best = $derived(highlight(cut ? [start, end] : null, nearest(marks, now)?.at ?? now, long))
  async function slowMo() {
    if (!src || !best) return
    pause()
    const how = await better!.way('slowmo-ai'), speed = +slower, [from, to] = best
    if (!how) return
    slowing = false
    job = new Job('clips', clip.name, { path: clip.path, kind: 'video', duration: (to - from) / speed, badge: settings.fitDiscord ? 'Discord' : undefined })
    queue.add(job)
    queue.start(job, {
      kind: 'clip', cut: { src: clip.path, start: from, end: to, tracks: off.length ? src.tracks.map((a) => a.index).filter((n) => !off.includes(n)) : null, gpu: settings.compress.gpu, fast: false, slow: { speed, how } },
      fit: settings.fitDiscord ? compressWith(discord(), settings.compress.gpu) : null,
    }, null)
  }
  const fail = (e: unknown) => say(String(e), true)
  const date = $derived(new Intl.DateTimeFormat(lang.region, { dateStyle: 'full', timeStyle: 'short' }).format(clip.at))
  const facts = $derived(src ? [clock(long), size(clip.size), `${src.info.width} × ${src.info.height}`, src.info.fps ? `${Math.round(src.info.fps)} fps` : ''].filter(Boolean).join(' · ') : size(clip.size))
  const blur = (e: KeyboardEvent) => { if (e.key === 'Enter') (e.currentTarget as HTMLElement).blur() }
  const pct = (at: number) => `${long ? (at / long) * 100 : 0}%`
</script>

<svelte:window onkeydown={keys} />

<div class="view">
  <div class="top">
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class={['stage', { film: frame.film }]} bind:this={stage} ondblclick={full}>
      {#if src?.plays && src.url}
        <!-- svelte-ignore a11y_media_has_caption -->
        <video bind:this={video} src={src.url} muted={quiet} volume={settings.clipVolume} playsinline onclick={toggle} onseeked={tick} onloadeddata={tick} onloadedmetadata={() => { if (now) seek(now) }}
          onerror={() => (src!.plays = false)} onended={() => { pause(); now = end }}></video>
        {#if !playing}<button class="start" aria-label="Play" onclick={play}><Play size={30} fill="currentColor" /></button>{/if}
        {#if frame.film}<Controls bind:this={controls} {playing} {now} {long} {marks} {toggle} {seek} {full} />
        {:else}<button class="btn icon full" title="Full screen (F)" aria-label="Full screen" onclick={full}><Maximize size={17} /></button>{/if}
        {#each src.tracks as a (a.index)}
          {#if src.tracks.length > 1 && src.urls[`${a.index} all`]}<audio bind:this={voices[a.index]} src={src.urls[`${a.index} all`]} preload="auto" muted={!apart || off.includes(a.index)}></audio>{/if}
        {/each}
      {:else if trouble}<p>{t(trouble)}</p>
      {:else if src && !src.plays}<p>This PC can’t preview this kind of video here. Trimming and muting still work.</p>{/if}
    </div>
    <aside>
      <label>Name<input class="input" value={clip.name} spellcheck="false" onkeydown={blur} onchange={(e) => library.rename(clip, e.currentTarget.value).catch(fail)} /></label>
      <label>Game<span class="game"><Badge game={clip.game} size="2.1em" /><input class="input" value={clip.game} list="games" placeholder="Not recognised" spellcheck="false" onkeydown={blur} onchange={(e) => library.setGame(clip, e.currentTarget.value)} /></span></label>
      <datalist id="games">{#each library.games as [g] (g)}{#if g}<option value={g}></option>{/if}{/each}</datalist>
      <p class="soft num">{date}<br />{facts}</p>
      <div class="acts">
        <button class="btn" title="Copy, to paste in a chat" onclick={copy}><Copy size={16} />Copy</button>
        <button class="btn" aria-pressed={library.starred(clip)} onclick={() => library.star(clip)}><Star size={16} fill={library.starred(clip) ? 'currentColor' : 'none'} />Favourite</button>
        <button class="btn" onclick={() => { pause(); show('video', [clip.path]) }}><Scissors size={16} />Edit video</button>
        <button class="btn" onclick={() => { pause(); show('compress', [clip.path]) }}><Minimize2 size={16} />Compress</button>
        <button class="btn" title="To a phone or PC on the same Wi-Fi" onclick={() => { pause(); near.send([clip.path]) }}><Smartphone size={16} />Send to device…</button>
        <button class="btn" title="Show in folder" onclick={() => api.reveal(clip.path).catch(fail)}><FolderOpen size={16} />Show</button>
        <button class="btn" onclick={() => { pause(); api.openFile(clip.path).catch(fail) }}><ExternalLink size={16} />Open</button>
        <button class="btn" onclick={remove}><Trash2 size={16} />Delete</button>
        <button class="btn wide" title="Saves the best moment as a new clip in slow motion" aria-expanded={slowing} disabled={!src} onclick={() => (slowing = !slowing)}><History size={16} />Slow-mo highlight</button>
      </div>
      {#if slowing}<div class="slow">
        <Seg label="Speed" bind:value={slower} options={[['0.5', `${local('0.5')}×`], ['0.25', `${local('0.25')}×`]]} />
        {#if best}<p class="soft">{cut ? `From ${precise(best[0])} to ${precise(best[1])}, as trimmed.` : marks.length ? `From ${precise(best[0])} to ${precise(best[1])}, around the nearest marker.` : `From ${precise(best[0])} to ${precise(best[1])}, around the current position.`}</p>
        {:else}<p class="soft">A highlight can be up to 30 seconds. Trim the clip first.</p>{/if}
        <button class="btn pour" disabled={!best || job?.busy} onclick={slowMo}>Save in slow motion</button>
      </div>{/if}
    </aside>
  </div>

  <div class="line">
    <div class="clip-head">
      <button class="btn icon" aria-label={playing ? 'Pause' : 'Play'} title="{playing ? 'Pause' : 'Play'} (Space)" onclick={toggle}>{#if playing}<Pause size={17} fill="currentColor" />{:else}<Play size={17} fill="currentColor" />{/if}</button>
      <b class="num">{precise(now)}</b>
    </div>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class={['bar', { held }]} dir="ltr" bind:this={bar} bind:clientWidth={wide} onpointerdown={(e) => grab(e, 'now')} onpointermove={move} onpointerup={() => (held = null)} onpointercancel={() => (held = null)}>
      <div class="film">{#if src}<Film strip={src.strip} duration={long} start={0} end={long} {scale} view={[0, wide]} />{/if}</div>
      <div class="out" style="left:0;width:{pct(start)}"></div><div class="out" style="right:0;width:{pct(long - end)}"></div>
      <div class="keep" style="left:{pct(start)};right:{pct(long - end)}"></div>
      <div class="grip" style="left:{pct(start)}" role="slider" tabindex="0" aria-label="Start" title="Start (I)" aria-valuemin={0} aria-valuemax={long} aria-valuenow={start} aria-valuetext={precise(start)} onpointerdown={(e) => grab(e, 'start')} onkeydown={(e) => nudge(e, setStart, start)}></div>
      <div class="grip tail" style="left:{pct(end)}" role="slider" tabindex="0" aria-label="End" title="End (O)" aria-valuemin={0} aria-valuemax={long} aria-valuenow={end} aria-valuetext={precise(end)} onpointerdown={(e) => grab(e, 'end')} onkeydown={(e) => nudge(e, setEnd, end)}></div>
      {#if long}<div class="mark" style="left:{pct(now)}"></div>
        {#each marks as m (m.at)}<button class={['pin', { auto: m.auto }]} style="left:{pct(m.at)}" title={m.auto ? `Loud moment at ${precise(m.at)}` : `Marked at ${precise(m.at)}`} aria-label={m.auto ? `Loud moment at ${precise(m.at)}` : `Marked at ${precise(m.at)}`} onpointerdown={(e) => e.stopPropagation()} onclick={() => { pause(); seek(m.at) }} {@attach context(pinned(m.at))}></button>{/each}{/if}
    </div>
    {#if marks.length}<span></span><div class="spots">
      <button class="btn" title="Jump to next marker (])" onclick={jump}><ArrowRight size={15} />Next marker</button>
      <button class="btn" title="Keeps 10 seconds on both sides of the nearest marker" onclick={() => trimTo()}><Scissors size={15} />Trim around marker (±10 s)</button>
    </div>{/if}
    {#each src?.tracks ?? [] as a, i (a.index)}
      {const silent = $derived(off.includes(a.index))}
      <button class={['btn mute', { silent }]} aria-pressed={silent} title={silent ? 'Unmute this track' : 'Mute this track'} aria-label="Mute {call(a.name, i)}" onclick={() => mute(a.index)}>{#if silent}<VolumeX size={17} />{:else}<Volume2 size={17} />{/if}<span class="clip">{t(call(a.name, i))}</span></button>
      <div class={['sound', { silent }]} dir="ltr">
        <Wave wave={src!.waves[`${a.index} all`]} duration={long} start={0} end={long} gain={0} {scale} view={[0, wide]} />
        <div class="out" style="left:0;width:{pct(start)}"></div><div class="out" style="right:0;width:{pct(long - end)}"></div>
        <div class="mark" style="left:{pct(now)}"></div>
      </div>
    {:else}{#if src}<span></span><p class="soft">This clip has no sound.</p>{/if}{/each}
  </div>
</div>

<Way bind:this={better} />

<footer class="lg" {@attach lens}>
  <label class="loud" title="Volume"><Volume2 size={17} /><input type="range" min="0" max="1" step="0.02" aria-label="Volume" bind:value={settings.clipVolume} style:--at="{settings.clipVolume * 100}%" /></label>
  <span class="num len">{#if changed}<b>{precise(end - start)}</b> of {precise(long)}{/if}</span>
  {#if changed}<button class="btn bare" onclick={() => { off = []; start = 0; end = long }}><RotateCcw size={16} /><span>Reset</span></button>{/if}
  <Discord />
  <button class="btn pour big" disabled={!src || job?.busy} title="Saves a new video. The original isn’t changed." onclick={save}><Save size={17} />{job?.busy ? (job.progress ? `Saving ${Math.round(job.progress * 100)}%` : 'Saving') : 'Save as new clip'}</button>
</footer>

<style>
  .view { display: flex; flex-direction: column; gap: 1em; flex: 1; min-height: 0; }
  .top { display: grid; grid-template-columns: minmax(0, 1fr) 17.5em; gap: 1.3em; flex: 1; min-height: 15em; }
  .stage { position: relative; display: grid; place-items: center; min-height: 0; border-radius: var(--round); background: #0b0c0e; color: #e8e9ec; overflow: hidden; text-align: center; }
  .stage video { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; } .stage p { max-width: 36ch; text-wrap: balance; }
  .full { position: absolute; inset-inline-end: 0.7em; bottom: 0.7em; opacity: 0; transition: opacity 0.12s, translate 0.2s var(--spring), box-shadow 0.2s var(--spring); } .stage:hover .full, .full:focus-visible { opacity: 1; }
  .film { container: film / inline-size; }
  .start { position: absolute; display: grid; place-items: center; width: 4.6em; height: 4.6em; padding: 0 0 0 0.3em; border: 0; border-radius: 50%; background: var(--pour); color: var(--on-pour); box-shadow: var(--shine), 0 4px 18px #0008; transition: scale 0.22s var(--spring); }
  .start:hover { scale: 1.06; } .start:active { scale: 0.93; transition-duration: 0.04s; }
  aside { display: flex; flex-direction: column; gap: 0.75em; min-width: 0; overflow: auto; padding: 1px 1px 4px; }
  aside label { display: grid; gap: 0.25em; font-weight: 600; } aside .input { font-weight: 400; } .game { display: flex; align-items: center; gap: 0.55em; } .game .input { flex: 1; min-width: 0; } aside p { line-height: 1.6; }
  .acts { display: grid; grid-template-columns: 1fr 1fr; gap: 0.6em 0.5em; } .wide { grid-column: 1 / -1; } .acts .btn { justify-content: flex-start; padding: 0 0.7em; white-space: normal; text-align: start; line-height: 1.15; }
  .slow { display: grid; gap: 0.6em; padding: 0.8em; border-radius: var(--round); background: var(--sunk); animation: come 0.18s ease-out; } .slow p { line-height: 1.4; } @keyframes come { from { opacity: 0; translate: 0 -4px; } }
  .line { display: grid; grid-template-columns: 9.5em minmax(0, 1fr); gap: 0.55em 0.9em; align-items: center; flex: none; padding-inline-end: 8px; }
  .clip-head { display: flex; align-items: center; gap: 0.7em; }
  .bar { position: relative; height: 4.1em; touch-action: none; }
  .film { position: absolute; inset: 0; border-radius: calc(var(--round) * 0.6); overflow: hidden; }
  .out { position: absolute; top: 0; bottom: 0; background: color-mix(in oklch, var(--bg) 78%, transparent); pointer-events: none; }
  .keep { position: absolute; inset: 0; border: 3px solid var(--pour); border-width: 3px 0; pointer-events: none; }
  /* The part that can be grabbed is wider than what's drawn. */
  .grip { position: absolute; top: 0; bottom: 0; width: 24px; translate: -18px 0; cursor: ew-resize; } .grip.tail { translate: -6px 0; }
  .grip::before { content: ''; position: absolute; inset: 0 6px; border-radius: 5px 0 0 5px; background: linear-gradient(var(--on-pour) 0 0) center / 2px 38% no-repeat var(--pour); } .tail::before { border-radius: 0 5px 5px 0; }
  .grip:focus-visible { outline: 0; } .grip:focus-visible::before { outline: 2px solid var(--focus); outline-offset: 2px; }
  .mark { position: absolute; top: -4px; bottom: -4px; width: 2px; margin-left: -1px; background: var(--ink); box-shadow: 0 0 0 1px var(--bg); pointer-events: none; } .sound .mark { top: 0; bottom: 0; }
  /* A flag hanging from the top edge. What was only loud is smaller and hollow. */
  .pin { position: absolute; z-index: 2; top: -7px; width: 20px; height: 24px; padding: 0; translate: -50% 0; border: 0; background: none; }
  .pin::before { content: ''; position: absolute; inset: 0 4px 8px; background: var(--pour); clip-path: polygon(0 0, 100% 0, 100% 100%, 50% 70%, 0 100%); transition: translate 0.2s var(--spring); } .pin::after { content: ''; position: absolute; left: calc(50% - 0.75px); top: 12px; width: 1.5px; height: calc(4.1em - 5px); background: color-mix(in oklch, var(--pour) 75%, transparent); pointer-events: none; }
  .pin.auto::before { inset: 0 6px 12px; background: color-mix(in oklch, var(--ink) 62%, var(--bg)); clip-path: polygon(0 0, 100% 0, 50% 100%); } .pin.auto::after { background: color-mix(in oklch, var(--ink) 35%, transparent); }
  .pin:hover::before { translate: 0 -2px; } .pin:active::before { translate: 0 1px; transition-duration: 0.04s; } .pin:focus-visible { outline: 2px solid var(--focus); outline-offset: -1px; border-radius: 4px; }
  .spots { display: flex; flex-wrap: wrap; gap: 0.6em 0.5em; padding-bottom: 3px; } .spots .btn { min-height: 2.1em; }
  .sound { position: relative; height: 2.6em; border-radius: calc(var(--round) * 0.6); background: var(--sunk); overflow: hidden; } .sound.silent :global(.wave) { opacity: 0.28; }
  .mute { justify-content: flex-start; min-width: 0; padding: 0 0.75em; }
  /* What's off shouldn't be the brightest thing in sight. */
  .btn.mute.silent[aria-pressed='true'], .btn.mute.silent[aria-pressed='true']:hover:not(:disabled) { background: var(--sunk) !important; box-shadow: none !important; border-color: var(--line); color: var(--soft); } .mute.silent span { text-decoration: line-through; }
  footer { --in: 0.55em; position: sticky; z-index: 5; bottom: var(--rise, 0px); flex: none; display: flex; align-items: center; gap: 0.9em; margin-inline: calc(-1 * var(--in)); padding-block: var(--in); padding-inline: 1.1em var(--in); border-radius: calc(var(--round) * 0.8 + var(--in)); }
  .loud { display: flex; align-items: center; gap: 0.6em; width: 9em; flex: none; } .len { flex: 1; white-space: nowrap; }
  @container page (width < 50em) { .top { grid-template-columns: 1fr; flex: none; } .stage { aspect-ratio: 16 / 9; } aside { overflow: visible; } .view { flex: none; } .acts { grid-template-columns: repeat(auto-fill, minmax(9.5em, 1fr)); } }
  @container page (width < 50em) { .loud { width: 6em; } .len { display: none; } footer { gap: 0.6em; } footer .bare span { display: none; } }
  @container page (width < 46em) { footer :global(.discord span) { display: none; } .line { grid-template-columns: 7.5em minmax(0, 1fr); } }
  @container page (width < 34em) { .loud { display: none; } }
</style>
