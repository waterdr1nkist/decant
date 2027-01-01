<script lang="ts">
  // What to do next with a finished file, without having to go and find it.
  import { t } from '../lang/index.svelte'
  import { ArrowRight, ChevronDown, Minimize2 } from '../look/icons'
  import { NAMES, show } from './app.svelte'
  import type { Tool } from './settings.svelte'
  import { fits, shrink, sizes, TOOL } from './tools'
  let { paths, from, name }: { paths: string[]; /** The tool that made it. */ from: Tool; name: string } = $props()
  const id = $props.id()
  const can = $derived(fits(paths).filter((x) => x !== from))
  let menu = $state<HTMLElement>()
  let open = $state(false)
  function pick(go: () => void) { menu!.hidePopover(); go() }
  function keys(e: KeyboardEvent) {
    const all = [...menu!.querySelectorAll('button')], i = all.indexOf(document.activeElement as HTMLButtonElement)
    const to = { ArrowDown: i + 1, ArrowUp: i - 1, Home: 0, End: -1 }[e.key]
    if (to === undefined) return
    e.preventDefault()
    all.at(to % all.length)?.focus()
  }
</script>

{#if can.length}
  <button class="btn onward" popovertarget={id} aria-haspopup="menu" aria-expanded={open} aria-label="Continue with {name}" title="Continue with"><ArrowRight size={15} /><span>Continue with</span><ChevronDown size={14} /></button>
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div {id} class="menu lg-thick" popover role="menu" bind:this={menu} onkeydown={keys} ontoggle={(e) => { open = e.newState === 'open'; if (open) menu!.querySelector('button')?.focus({ preventScroll: true }) }}>
    {#if open}
      {#each can as tool (tool)}
        {const Icon = $derived(TOOL[tool])}
        <button role="menuitem" onclick={() => pick(() => show(tool, $state.snapshot(paths)))}><Icon size={16} />{t(NAMES[tool])}</button>
      {/each}
      {#if can.includes('compress') && sizes().length}
        <hr />
        {#each sizes() as p (p.name)}<button role="menuitem" title="Starts straight away" onclick={() => pick(() => shrink($state.snapshot(paths), p))}><Minimize2 size={16} />{t(p.name)}<small class="num">{p.mb} MB</small></button>{/each}
      {/if}
    {/if}
  </div>
{/if}

<style>
  .onward :global(svg:last-child) { opacity: 0.7; margin-inline: -0.1em -0.25em; }
</style>
