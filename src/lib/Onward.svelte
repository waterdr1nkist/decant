<script lang="ts">
  // What to do next with a finished file, without having to go and find it.
  import { t } from '../lang/index.svelte'
  import { ArrowRight, ChevronDown } from '../look/icons'
  import { arrows } from './menu'
  import type { Tool } from './settings.svelte'
  import { fits, onward } from './tools'
  let { paths, from, name }: { paths: string[]; /** The tool that made it. */ from: Tool; name: string } = $props()
  const id = $props.id()
  const can = $derived(fits(paths).some((x) => x !== from))
  let menu = $state<HTMLElement>()
  let open = $state(false)
  function pick(go: () => unknown) { menu!.hidePopover(); go() }
</script>

{#if can}
  <button class="btn onward" popovertarget={id} aria-haspopup="menu" aria-expanded={open} aria-label="Continue with {name}" title="Continue with"><ArrowRight class="onwards" size={15} /><span>Continue with</span><ChevronDown size={14} /></button>
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div {id} class="menu lg-thick" popover role="menu" bind:this={menu} onkeydown={arrows} ontoggle={(e) => { open = e.newState === 'open'; if (open) menu!.querySelector('button')?.focus({ preventScroll: true }) }}>
    {#if open}
      {#each onward($state.snapshot(paths), from) as c}
        {#if c}{const Icon = $derived(c.icon)}<button role="menuitem" title={c.hint ? 'Starts straight away' : undefined} onclick={() => pick(c.go)}>{#if Icon}<Icon size={16} />{/if}{t(c.label)}{#if c.hint}<small class="num">{c.hint}</small>{/if}</button>{:else}<hr />{/if}
      {/each}
    {/if}
  </div>
{/if}

<style>
  .onward :global(svg:last-child) { opacity: 0.7; margin-inline: -0.1em -0.25em; }
</style>
