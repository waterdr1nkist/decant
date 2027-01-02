<script lang="ts">
  // The bank of snow the tools stand in. While nothing is done to them, a little more settles on their tops, and the lantern warms each block it goes past.
  import { onMount } from 'svelte'
  import { lite, still } from '../../lib/feel'
  import { onpage } from './moves.svelte'
  let bank = $state<HTMLElement>(), gust = $state<HTMLElement>()
  let before: Element | null = null
  const bar = () => bank?.closest('nav')
  onMount(() => {
    const nav = bar()!
    let lies = 0.6
    before = nav.querySelector('.tray .here')
    const timer = setInterval(() => { if (lies < 1 && !document.hidden && !still() && !lite() && !document.documentElement.hasAttribute('data-idle')) nav.style.setProperty('--lying', (lies += 0.04).toFixed(2)) }, 9000)
    return () => { clearInterval(timer); nav.style.removeProperty('--lying') }
  })
  onpage((back) => {
    const all = [...(bar()?.querySelectorAll('.tray button') ?? [])], now = bar()?.querySelector('.tray .here') ?? null, a = before ? all.indexOf(before) : -1, b = now ? all.indexOf(now) : -1
    before = now
    const way = (back ? -1 : 1) * (getComputedStyle(bank!).direction === 'rtl' ? -1 : 1)
    gust?.animate([{ transform: `translateX(${way * 100}%)`, opacity: 0 }, { opacity: 0.9, offset: 0.3 }, { transform: `translateX(${way * -100}%)`, opacity: 0 }], { duration: 640, easing: 'cubic-bezier(0.3, 0.2, 0.5, 1)' })
    if (a < 0 || b < 0) return
    const between = a < b ? all.slice(a + 1, b) : all.slice(b + 1, a).reverse()
    between.forEach((e, i) => e.animate([{ opacity: 0 }, { opacity: 0.9, offset: 0.35 }, { opacity: 0 }], { pseudoElement: '::before', duration: 260, delay: 20 + (150 * (i + 1)) / (between.length + 1), easing: 'ease-out' }))
  })
</script>

<i class="drift"></i><i class="bank" bind:this={bank}></i><i class="gust" bind:this={gust}></i>

<style>
  i { position: absolute; inset: 0; }
  .drift { top: -19px; background: var(--i-bank-2) -260px 0 / auto 60px repeat-x; } .bank { top: -8px; background: var(--i-bank) 0 0 / auto 130px repeat-x, linear-gradient(#0000 110px, var(--p-snow) 0); }
  .gust { top: -46px; height: 96px; background: var(--i-wisp) 50% 0 / auto 96px repeat-x; opacity: 0; }
</style>
