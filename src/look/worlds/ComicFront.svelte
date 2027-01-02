<script lang="ts">
  // In front of a page in Comic, for a moment: three drawings of speed as a page slams in, and a star with three lines flying out of it when a file is ready.
  import { boom } from './comic.json'
  import { ondone, onpage } from './moves.svelte'

  let fast = $state<HTMLElement>(), bang = $state<HTMLElement>()
  // Each drawing is there for two frames of a film, and then it's gone. Nothing fades.
  onpage((back) => fast && [...fast.children].forEach((e, i) => { const turn = back ? 'scaleY(-1)' : 'none'; e.animate([{ opacity: 1, transform: turn }, { opacity: 1, transform: turn }], { delay: i * 58, duration: 58 }) }))
  ondone(() => {
    // At the file that's ready if it can be seen, and otherwise in the corner of the page.
    const main = document.querySelector('main')!.getBoundingClientRect(), row = [...document.querySelectorAll('main .row.done .jar')].map((e) => e.getBoundingClientRect()).find((r) => r.top > main.top + 30 && r.bottom < main.bottom - 30 && r.width)
    bang!.style.left = `${row ? row.left + row.width / 2 : main.right - 64}px`; bang!.style.top = `${row ? row.top + row.height / 2 : main.bottom - 64}px`
    const [star, ...lines] = bang!.querySelectorAll('.star, .line'), seen = { opacity: 1 }
    star.animate([{ ...seen, transform: 'scale(.2) rotate(-30deg)' }, { ...seen, transform: 'scale(1.18) rotate(4deg)', offset: 0.22 }, { ...seen, transform: 'scale(.96) rotate(0deg)', offset: 0.34 }, { ...seen, transform: 'scale(1) rotate(0deg)', offset: 0.72 }, { ...seen, transform: 'scale(0) rotate(18deg)' }], { duration: 760, easing: 'cubic-bezier(.3,.7,.3,1)' })
    lines.forEach((e, i) => { const a = [-52, 8, 64][i]; e.animate([24, 44, 72].map((far, k) => ({ opacity: k === 2 ? 0 : 1, transform: `rotate(${a}deg) translateX(${far}px) scaleX(${[0.3, 1, 0.5][k]})` })), { delay: 90 + i * 30, duration: 420, easing: 'cubic-bezier(.1,.7,.3,1)' }) })
  })
</script>

<div class="fast" bind:this={fast}><i></i><i></i><i></i></div>
<div class="bang" bind:this={bang}><svg class="star" viewBox="0 0 80 80"><path class="slip" d={boom.star} /><path class="line-art" d={boom.star} /><path class="fill" d={boom.hole} /></svg>{#each [0, 1, 2] as i (i)}<svg class="line" viewBox="0 0 30 8"><path d="M0 4L24 .600Q30 4 24 7.400z" /></svg>{/each}</div>

<style>
  .fast { position: fixed; z-index: -1; inset-block: 14px 17px; inset-inline: calc(var(--spine) + 5px) 19px; overflow: clip; pointer-events: none; } .fast i { position: absolute; inset: 0; opacity: 0; border: 1px solid #0000; border-image: var(--i-speed0) 1 fill / 1px / 0 stretch; }
  .fast i:nth-child(2) { border-image-source: var(--i-speed1); } .fast i:nth-child(3) { border-image-source: var(--i-speed2); }
  .bang { position: fixed; z-index: 60; width: 0; height: 0; pointer-events: none; } .bang svg { position: absolute; opacity: 0; overflow: visible; } .star { left: -37px; top: -37px; width: 74px; height: 74px; } .star .slip { fill: var(--co-spot); transform: translate(3px, 3px); } .line-art { fill: var(--co-ink); } .fill { fill: var(--pour); }
  .line { left: 0; top: -4px; width: 30px; height: 8px; transform-origin: 0 50%; fill: var(--co-ink); }
</style>
