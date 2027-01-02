<script lang="ts">
  // What gives the curtain its weight. Every strip swings from the pole and bends as it goes: away from the mouse, apart when somebody walks through to another
  // page, against the way the window is dragged, and a little in the wind. Nothing here runs while the cloth hangs still. How it's drawn is in sakura.css.
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { onMount } from 'svelte'
  import { lite, still } from '../../lib/feel'
  import { ondone, onpage } from './moves.svelte'

  /** How many degrees a strip leans and how many pixels its middle is behind, and how fast both are changing. `wait` and `kick` are a push that's still on its way. */
  type Strip = { el: HTMLElement; at: number; lean: number; speed: number; bend: number; give: number; wait: number; kick: number }
  /** Where the petals go that come loose when a job is done: [across, up, down, seconds, which way they turn]. */
  const LOOSE = [[-118, 26, 30, 1.15, -1], [-74, 42, 18, 1.3, 1], [-34, 32, 48, 1.05, -1], [12, 50, 36, 1.35, 1], [46, 34, 16, 1.1, -1], [84, 46, 44, 1.25, 1], [132, 28, 26, 1.2, -1], [168, 38, 56, 1.35, 1]]
  let box: HTMLElement, nav: HTMLElement | null = null
  let strips: Strip[] = [], frame = 0, last = 0
  // The clock that everything else on the page moves by.
  const clock = () => Number(document.timeline.currentTime ?? 0)
  const quiet = () => still() || lite() || document.hidden
  const within = (v: number, most: number) => Math.max(-most, Math.min(most, v))

  /** Tools come and go, and the curtain can be scrolled, so this is asked again whenever something's about to move. */
  function find() {
    return (strips = [...(nav?.querySelectorAll<HTMLElement>('.tray button') ?? [])].map((el) => {
      const r = el.getBoundingClientRect(), at = r.x + r.width / 2, old = strips.find((s) => s.el === el)
      return old ? Object.assign(old, { at }) : { el, at, lean: 0, speed: 0, bend: 0, give: 0, wait: 0, kick: 0 }
    }))
  }
  function swing() {
    const now = clock(), step = Math.min(0.05, (now - last) / 1000)
    let moving = false
    last = now
    for (const s of strips) {
      if (s.wait > 0) { moving = true; s.wait -= step; if (s.wait <= 0) { s.speed += s.kick; s.kick = 0 } }
      if (!s.lean && !s.speed && !s.bend && !s.give) continue
      // Small fixed steps, so it behaves the same on any screen.
      for (let left = step; left > 0; left -= 0.004) {
        const t = Math.min(left, 0.004)
        s.speed += (-150 * s.lean - 4.8 * s.speed) * t; s.lean += s.speed * t
        s.give += (-620 * (s.bend + s.speed * 0.05) - 13 * s.give) * t; s.bend += s.give * t
      }
      s.lean = within(s.lean, 8)
      const rest = Math.abs(s.lean) < 0.05 && Math.abs(s.speed) < 0.9 && Math.abs(s.bend) < 0.09, here = s.el.classList.contains('here')
      if (rest) { s.lean = s.speed = s.bend = s.give = 0; s.el.style.removeProperty('--sway'); s.el.style.removeProperty('--bend'); if (here) nav?.style.removeProperty('--blown') }
      else { moving = true; s.el.style.setProperty('--sway', s.lean.toFixed(2)); s.el.style.setProperty('--bend', s.bend.toFixed(2)); if (here) nav?.style.setProperty('--blown', s.lean.toFixed(2)) }
    }
    frame = moving ? requestAnimationFrame(swing) : 0
    if (!moving) nav?.style.removeProperty('--blown')
  }
  function wake() { if (!frame) { last = clock(); frame = requestAnimationFrame(swing) } }
  const push = (s: Strip | undefined, speed: number) => { if (s) s.speed = within(s.speed + speed, 95) }

  // Somebody walks through: the strips on either side are pushed apart, one after another, and fall back.
  onpage(() => {
    const all = find(), here = all.find((s) => s.el.classList.contains('here'))
    if (!here) return
    nav!.parentElement!.style.setProperty('--door', `${Math.round(here.at)}px`)
    for (const s of all) {
      const far = (s.at - here.at) / (here.el.offsetWidth + 1), near = Math.abs(far)
      s.wait = 0.015 + near * 0.03; s.kick = s === here ? 30 : Math.sign(far) * 128 * Math.exp(-near / 1.7)
    }
    wake()
  })
  // A handful of petals come loose from the blossom on the curtain, and are gone again.
  ondone(() => {
    const here = nav?.querySelector('.tray .here')?.getBoundingClientRect(), from = box.getBoundingClientRect()
    if (!here) return
    const x = here.x + here.width / 2 - 6 - from.x, y = here.bottom - 8 - from.y
    LOOSE.forEach(([dx, up, down, seconds, turn], i) => box.children[i]?.animate([
      { opacity: 0, transform: `translate(${x}px, ${y}px) scale(0.3)` }, { opacity: 1, offset: 0.12 },
      { opacity: 1, offset: 0.45, easing: 'ease-in-out', transform: `translate(${x + dx * 0.55}px, ${y - up}px) rotate3d(0.4, 1, 0.2, ${turn * 200}deg) rotate(${turn * 90}deg)` },
      { opacity: 0, transform: `translate(${x + dx}px, ${y + down}px) rotate3d(0.4, 1, 0.2, ${turn * 400}deg) rotate(${turn * 170}deg)` },
    ], { duration: seconds * 1000, delay: i * 30, easing: 'cubic-bezier(0.2, 0.7, 0.4, 1)' }))
    push(find().find((s) => s.el.classList.contains('here')), 46); wake()
  })
  onMount(() => {
    nav = box.closest('nav')
    const near = (e: PointerEvent) => strips.findIndex((s) => s.el === (e.target as Element).closest?.('.tray button'))
    const brush = (e: PointerEvent) => {
      if (quiet()) return
      const i = near(e)
      if (i < 0) return void find()
      push(strips[i], within(e.movementX * 2.6, 46)); push(strips[i - 1], within(e.movementX * 0.8, 14)); push(strips[i + 1], within(e.movementX * 0.8, 14)); wake()
    }
    const press = (e: PointerEvent) => { const i = near(e); if (quiet() || i < 0) return; for (const n of [i - 1, i + 1]) if (strips[n]) push(strips[n], Math.sign(strips[n].at - strips[i].at) * 26); wake() }
    nav?.addEventListener('pointermove', brush); nav?.addEventListener('pointerdown', press)
    const breeze = setInterval(() => { if (quiet() || document.documentElement.hasAttribute('data-idle') || frame) return; for (const s of find()) { s.wait = 0.01 + (1 - s.at / innerWidth) * 0.9; s.kick = -11 } wake() }, 9000)
    let x = NaN
    const moved = getCurrentWindow().onMoved(({ payload }) => { const by = payload.x - x; x = payload.x; if (!by || quiet()) return; for (const s of strips.length ? strips : find()) push(s, within(-by * 1.2, 34)); wake() })
    return () => { cancelAnimationFrame(frame); clearInterval(breeze); nav?.removeEventListener('pointermove', brush); nav?.removeEventListener('pointerdown', press); nav?.parentElement?.style.removeProperty('--door'); moved.then((off) => off()).catch(() => {}) }
  })
</script>

<div bind:this={box}>{#each LOOSE as _}<b></b>{/each}</div>

<style>
  b { position: absolute; left: 0; top: 0; width: 13px; height: 13px; opacity: 0; background: linear-gradient(color-mix(in oklch, var(--pour), #fff 66%), color-mix(in oklch, var(--pour), #fff 30%)); mask: var(--petal) center / contain no-repeat; }
</style>
