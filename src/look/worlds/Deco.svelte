<script lang="ts">
  // Art Deco, behind the page: a slab of marble, set in black lacquer and brass like the way into a lift.
  // The doors that part on every floor are drawn on the page itself, and opened from here, as is the fan behind its name when something's ready.
  import { onMount } from 'svelte'
  import drawn from './deco.json'
  import { ink, type Art } from './ink'
  import { ondone, onpage } from './moves.svelte'

  const COLOURS = { high: '--high', brass: '--brass', low: '--low', inlay: '--inlay', lacquer: '--lacquer', leaf: '--leaf', vein: '--vein', panel: '--panel', surface: '--surface' }
  onMount(() => ink(drawn.art as unknown as Art, COLOURS, () => '0px'))

  onpage(() => {
    const main = document.querySelector('main')
    // The left leaf is the right one mirrored, so the same way is outwards for both.
    for (const leaf of ['::before', '::after']) main?.animate({ transform: ['none', 'translateX(101%)'], opacity: [1, 1] }, { duration: 340, easing: 'cubic-bezier(0.45, 0.2, 0.15, 1)', pseudoElement: leaf })
  })

  const BLADES = 13
  let fan: HTMLElement
  ondone(() => [...fan.children].forEach((blade, i) => {
    const to = `rotate(${((i - (BLADES - 1) / 2) * 164) / BLADES}deg)`
    blade.animate([{ transform: 'rotate(0deg) scaleY(0.4)', opacity: 0, easing: 'cubic-bezier(0.2, 0.8, 0.2, 1)' }, { transform: to, opacity: 1, offset: 0.36 }, { transform: to, opacity: 1, offset: 0.6, easing: 'cubic-bezier(0.6, 0, 0.8, 0.3)' }, { transform: 'rotate(0deg) scaleY(0.4)', opacity: 0 }], { duration: 1300 })
  }))
</script>

<div class="marble"></div>
<div class="way"></div>
<div class="fan" bind:this={fan}>{#each { length: BLADES } as _, i}<i class={{ odd: i % 2 }}></i>{/each}</div>

<style>
  /* The veins keep clear of the page's name, and of the middle, where there's text on the bare stone. */
  .marble { position: absolute; inset: 0; background: radial-gradient(50% 50% at 50% 62%, var(--bg) 48%, #0000), linear-gradient(var(--bg) calc(var(--deco-bar) + 2em), #0000 calc(var(--deco-bar) + 16em)), var(--i-veins) 50% 0 / cover no-repeat; }
  /* As deep as the lintel is thick, so the stone looks set back. */
  .way { position: absolute; inset: var(--deco-bar) 0 0; border: 1px solid #0000; border-image: var(--f-portal); border-image-repeat: stretch; }
  .way::before { content: ''; position: absolute; inset: 0 12px 12px; background: linear-gradient(var(--depth), #0000 14px); }
  /* It comes up from the foot of the heading and is cut off by it, so none of it shows between the files below. Its light is at the tips: the middle is for the name. */
  .fan { position: absolute; top: calc(var(--deco-bar) + 9px); left: 20px; right: 20px; height: calc(3.9em - 9px); overflow: clip; }
  i { position: absolute; bottom: -6px; left: calc(50% - 23px); width: 46px; height: 400px; transform-origin: 50% 100%; opacity: 0; clip-path: polygon(50% 100%, 0 3%, 50% 0, 100% 3%); background: linear-gradient(to top, color-mix(in oklch, var(--pour) 16%, #0000), color-mix(in oklch, var(--pour) 80%, #0000) 92%); }
  i.odd { height: 350px; background: linear-gradient(to top, color-mix(in oklch, var(--brass) 16%, #0000), var(--brass) 92%); }
</style>
