<script lang="ts">
  import { settings } from './settings.svelte'
  // Decant opening: a full window of coloured glass, the mark fills, and then the glass draws in to become the sidebar. The page underneath is ready all along,
  // so any click or key takes it away at once, without the drawing in.
  import { onMount } from 'svelte'
  import Logo from './Logo.svelte'
  let { done }: { done: () => void } = $props()
  let sheet: HTMLDivElement, mark: HTMLDivElement
  let level = $state(-0.1)
  let named = $state(false)
  onMount(() => {
    const later = [setTimeout(() => (level = 0.5), 90), setTimeout(() => (named = true), 260), setTimeout(leave, 1020)]
    let left = false, over = false
    const end = () => { if (!over) { over = true; done() } }
    async function leave() {
      if (left) return
      left = true
      level = 0.5; named = true
      later.forEach(clearTimeout)
      const nav = document.querySelector('nav'), to = nav?.querySelector('.brand .logo')?.getBoundingClientRect()
      if (!nav || !to || !to.width || !to.height) return end()
      const box = nav.getBoundingClientRect(), from = mark.getBoundingClientRect(), round = getComputedStyle(nav).borderTopLeftRadius
      if (!from.width || !from.height) return end()
      // The slim sidebar shows the mark alone, so the letters go on the way there.
      if (to.width < from.width * (to.height / from.height) * 0.6) named = false
      const o = { duration: 420, easing: 'cubic-bezier(0.3, 0.9, 0.25, 1)', fill: 'forwards' } as const
      sheet.animate({ clipPath: ['inset(0 0 0 0 round 0px)', `inset(${box.top}px ${innerWidth - box.right}px ${innerHeight - box.bottom}px ${box.left}px round ${round})`] }, o)
      await mark.animate({ transform: ['none', `translate(${to.left - from.left}px, ${to.top - from.top}px) scale(${to.height / from.height})`] }, o).finished
      await sheet.animate({ opacity: [1, 0] }, { duration: 90, fill: 'forwards' }).finished
      end()
    }
    const go = () => { left = true; end() }
    addEventListener('pointerdown', go); addEventListener('keydown', go)
    return () => { later.forEach(clearTimeout); removeEventListener('pointerdown', go); removeEventListener('keydown', go) }
  })
</script>

<div class="splash" bind:this={sheet} aria-hidden="true">
  <div class={['mark', { named }]} bind:this={mark}><Logo {level} working height={settings.look === 'pixel' ? '81px' : '84px'} /></div>
</div>

<style>
  .splash {
    position: fixed; z-index: 90; inset: 0; display: grid; place-items: center; will-change: clip-path;
    background: radial-gradient(22em 15em at 10% -5%, var(--lit), transparent 75%), radial-gradient(46em 30em at 50% 118%, oklch(from var(--lit) calc(l - 0.03) c h), transparent 75%), var(--glass);
  }
  :global([data-tone='oled']) .splash { background: #000; }
  .mark { transform-origin: 0 0; will-change: transform; animation: in 0.36s cubic-bezier(0.2, 0.9, 0.3, 1) both; }
  @keyframes in { from { opacity: 0; scale: 0.9; } }
  .mark :global(.letters) { clip-path: inset(-20% 100% -20% 0); translate: -26px 0; opacity: 0; transition: clip-path 0.5s cubic-bezier(0.2, 0.8, 0.25, 1), translate 0.5s cubic-bezier(0.2, 0.8, 0.25, 1), opacity 0.25s; }
  .named :global(.letters) { clip-path: inset(-20% -5% -20% 0); translate: 0 0; opacity: 1; }
  .mark :global(.liquid) { transition-duration: 0.85s; }
</style>
