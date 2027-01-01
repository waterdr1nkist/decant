<script lang="ts">
  // Recipes, listed and changed in place. Steps are numbered and go from left to right: no boxes and arrows to wire up.
  import { tick } from 'svelte'
  import { t } from '../lang/index.svelte'
  import { FolderOpen, Plus, Save, Trash2, X } from '../look/icons'
  import { app } from './app.svelte'
  import { add, MOST, pass, remove, take } from './recipes.svelte'
  import { TARGETS as TO } from './share'
  import { settings } from './settings.svelte'
  import { stuck, type Recipe, type Step } from './steps'
  const can = $derived({ shrinkable: app.about?.shrinkable ?? [], cleanable: app.about?.cleanable ?? [] })
  const value = (s: Step) => (s.do === 'convert' ? `convert:${s.target}` : s.do === 'compress' ? `compress:${s.preset}` : 'clean')
  function read(v: string): Step { const at = v.indexOf(':'), what = v.slice(at + 1); return v === 'clean' ? { do: 'clean' } : v.startsWith('convert:') ? { do: 'convert', target: what } : { do: 'compress', preset: what } }
  const lost = (s: Step) => s.do === 'compress' && !settings.presets.some((p) => p.name === s.preset)
  function rename(r: Recipe, el: HTMLInputElement) {
    const name = el.value.trim()
    if (name && !settings.recipes.some((x) => x !== r && x.name === name)) r.name = name
    el.value = r.name
  }
  let list = $state<HTMLElement>()
  async function another() { add(); await tick(); const el = list?.querySelector<HTMLInputElement>('li:last-child .input'); el?.focus(); el?.select() }
</script>

<ul bind:this={list}>
  {#each settings.recipes as r (r.id)}
    {const bad = $derived(stuck(r.steps, can))}
    <li>
      <div class="top"><input class="input" maxlength="40" spellcheck="false" aria-label="Recipe name" value={r.name} onchange={(e) => rename(r, e.currentTarget)} onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur() }} />
        <button class="btn bare icon" title="Export recipe…" aria-label="Export {r.name}" disabled={r.steps.some(lost)} onclick={() => pass([r])}><Save size={16} /></button>
        <button class="btn bare icon" title="Delete recipe" aria-label="Delete {r.name}" onclick={() => remove(r)}><Trash2 size={16} /></button></div>
      <ol>{#each r.steps as s, i}
        <li><b class="num" aria-hidden="true">{i + 1}</b><select class={{ bad: bad === i || lost(s) }} aria-label="Step {i + 1} of {r.name}" value={value(s)} onchange={(e) => (r.steps[i] = read(e.currentTarget.value))}>
            <optgroup label="Convert">{#each TO as to}<option value="convert:{to}">Convert to {to.toUpperCase()}</option>{/each}</optgroup>
            <optgroup label="Compress">{#each settings.presets as p (p.name)}<option value="compress:{p.name}">Compress: {t(p.name)}</option>{/each}{#if s.do === 'compress' && lost(s)}<option value={value(s)}>Compress: {s.preset}</option>{/if}</optgroup>
            <option value="clean">Remove metadata</option>
          </select>{#if r.steps.length > 1}<button class="btn bare icon" title="Remove step" aria-label="Remove step {i + 1}" onclick={() => r.steps.splice(i, 1)}><X size={14} /></button>{/if}</li>
        {/each}
        {#if r.steps.length < MOST}<li><button class="btn bare" onclick={() => r.steps.push({ do: 'clean' })}><Plus size={15} />Add step</button></li>{/if}
      </ol>
      {#if bad >= 0}<p class="soft">{`Step ${bad + 1} can’t use what the step before it makes.`}</p>{:else if r.steps.some(lost)}<p class="soft">A preset this recipe used was deleted. Choose another.</p>{/if}
    </li>
  {/each}
</ul>
<div class="add"><button class="btn" onclick={another}><Plus size={16} />New recipe</button><button class="btn" onclick={take}><FolderOpen size={16} />Import .decant-recipe file…</button>
  {#if settings.recipes.length > 1}<button class="btn" disabled={settings.recipes.some((r) => r.steps.some(lost))} onclick={() => pass(settings.recipes)}><Save size={16} />Export all</button>{/if}</div>

<style>
  ul, ol { list-style: none; margin: 0; padding: 0; } ul { display: grid; gap: 0.7em; } ul:empty { display: none; }
  ul > li { display: grid; gap: 0.6em; padding: 0.75em 0.8em 0.85em; border-radius: var(--round); background: var(--sunk); }
  .top { display: flex; align-items: center; gap: 0.4em; } .top .input { flex: 1; font-weight: 600; }
  ol { display: flex; flex-wrap: wrap; gap: 0.6em 1.1em; } ol li { display: flex; align-items: center; gap: 0.4em; min-width: 0; } ol .icon { width: 1.9em; min-height: 1.9em; }
  ol b { display: grid; place-items: center; width: 1.6em; height: 1.6em; border-radius: 50%; background: color-mix(in oklch, var(--ink) 12%, transparent); font-size: 0.88em; }
  .bad { border-color: var(--bad); }
  .add { display: flex; flex-wrap: wrap; gap: 0.5em; justify-self: start; align-self: start; }
</style>
