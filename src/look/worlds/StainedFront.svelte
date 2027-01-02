<script lang="ts">
  // The window the sidebar is: stone round it, then lead, then clear lozenges, and panes that follow its arch. The tools are panes too, in stained.css.
  import drawn from './stained.json'
  const { arch } = drawn
</script>

<div class="stone"></div><div class="frame"></div><div class="quarry"></div>
<svg viewBox="0 0 228 112" preserveAspectRatio="none">
  <path class="name" d="{arch.in}H0z" />
  {#each arch.panes as p}<path d={p.d} style="fill:var(--g{p.c})" />{/each}
  {#each arch.panes as p}<path class="sheen" d={p.d} />{/each}
  {#each ['lead', 'came'] as c}<g class={c}><path d={arch.in} /><path d={arch.ribs} /><path class="sill" d="M9 112H219" /></g>{/each}
  {#each arch.ends as [x, y]}<ellipse class="blob" cx={x} cy={y} rx="3" ry="2.6" /><ellipse class="glint" cx={x - 0.5} cy={y - 0.6} rx="1.3" ry="0.9" />{/each}
</svg>

<style>
  div, svg { position: absolute; }
  .stone, .frame, .quarry {
    --y: calc(var(--w) * var(--k, 1)); clip-path: shape(from 0 calc(var(--y) * 0.491), curve to 34.2% calc(var(--y) * 0.1667) with 0.9% calc(var(--y) * 0.307) / 16.7% calc(var(--y) * 0.228), curve to 50% 0 with 43% calc(var(--y) * 0.1316) / 48.2% calc(var(--y) * 0.07), curve to 65.8% calc(var(--y) * 0.1667) with 51.8% calc(var(--y) * 0.07) / 57% calc(var(--y) * 0.1316), curve to 100% calc(var(--y) * 0.491) with 83.3% calc(var(--y) * 0.228) / 99.1% calc(var(--y) * 0.307), line to 100% 100%, line to 0 100%);
  }
  .stone { inset: -9px -7px -7px; background: linear-gradient(90deg, var(--rock-1), var(--rock-2) 4% 96%, var(--rock-3)); }
  .frame { inset: -1px 0 0; background: linear-gradient(90deg, var(--lead), var(--came) 1.2%, var(--lead) 2.4% 97.600%, var(--came) 98.800%, var(--lead)); }
  .quarry { inset: 5px 5px 5px; background: var(--i-quarry) 50% 0 / 90px 138px, var(--nav); }
  svg { inset: 0 0 auto; width: 100%; height: calc(var(--w) * 0.491 * var(--k, 1)); overflow: visible; clip-path: shape(from 5px 130%, line to 5px 100%, curve to 34.2% 34.500% with 2% 64% / 17.500% 48.500%, curve to 50% 5px with 43% 28.500% / 48.2% 17%, curve to 65.8% 34.500% with 51.8% 17% / 57% 28.500%, curve to calc(100% - 5px) 100% with 82.500% 48.500% / 98% 64%, line to calc(100% - 5px) 130%); }
  .name { fill: var(--nav); } .sheen { fill: #fff; opacity: 0.1; }
  .lead path { fill: none; stroke: var(--lead); stroke-width: 4.2; } .came path { fill: none; stroke: var(--came); stroke-width: 1.1; } .blob { fill: var(--lead); } .glint { fill: var(--came); }
  :global(.slim) svg { display: none; }
</style>
