<script lang="ts">
  // Style, mode, theme, accent and app icon. `few` leaves out the last two, for the first setup.
  import { onMount } from 'svelte'
  import { t } from '../lang/index.svelte'
  import { everyFont } from '../look/fonts'
  import { Check, FolderOpen, Plus, RefreshCw } from '../look/icons'
  import { ALL, LOOKS, type OwnLook } from '../look/looks'
  import { audition } from '../look/sound'
  import { TILE_IDS, TILES } from '../look/tiles'
  import { BLENDS, COLOURED, QUIET, type ThemeId } from '../look/themes'
  import { kit } from '../look/worlds/kit.svelte'
  import { picture } from '../look/worlds/pictures'
  import { isWorld } from '../look/worlds/worlds'
  import { spread } from './feel'
  import Logo from './Logo.svelte'
  import { addons } from './addons.svelte'
  import { lettersOf, packs } from './packs.svelte'
  import { fits, sift } from './sift.svelte'
  import { autoTone, look, modeColours, MODES, OLEDS, pack, paint, settings, theme, tone, type Glass, type Mode } from './settings.svelte'
  let { few = false }: { few?: boolean } = $props()

  const POURS = [['#f0a81e', 'Amber'], ['#ff8f66', 'Coral'], ['#e8638c', 'Rose'], ['#a98bf5', 'Violet'], ['#5b9dff', 'Blue'], ['#3fbfa3', 'Sea green'], ['#a3c94a', 'Lime']]
  const ABOUT_MODE: Record<Mode, string> = { light: 'Bright and clear', slate: 'A soft grey, easy on the eyes', dark: 'Dark, with a little depth', oled: 'True black, for OLED screens', system: 'Follows Windows' }
  const SETS: [string, ThemeId[]][] = [['Quiet', QUIET], ['Coloured', COLOURED], ['Blends', BLENDS]]
  /** The theme that's being pointed at, by name. */
  let over = $state('')
  type Theme = ReturnType<typeof look>
  // In Setup there's nothing to search with.
  const shown = (name: string, more = '') => few || fits(name, more)
  onMount(() => { void everyFont(); void packs.refresh() })
  /** In Setup, Decant's own styles are pictures, whether they've been used or not. In Settings they're with the other looks once they have, and the gallery has the rest. */
  const tiles = $derived(few ? packs.here.filter((p) => !p.own) : packs.here)
  const hasColours = (p: { colours: Record<string, unknown> }) => Object.keys(p.colours).length > 0
  const basePacks = $derived(tiles.filter((p) => !hasColours(p)))
  const fullPacks = $derived(tiles.filter(hasColours))
  const showSplit = $derived(few || fullPacks.length > 0)
  const coloured = $derived(pack())
  const locked = $derived(!!coloured && hasColours(coloured))
  // Each tile has Decant's name the way that style draws it.
  $effect(() => { for (const p of tiles) if (isWorld(p.base)) void kit.logo(p.base) })
  const more = () => { addons.filter = 'styles'; sift.typed = ''; sift.tab = 'addons' }
  /** The theme's own pour first, then the rest. */
  const picked = $derived(settings.pour ?? theme().pour)
  const pours = $derived([[theme().pour, 'Theme default'], ...POURS.filter(([c]) => c !== theme().pour)])
</script>

{#snippet tick(on: boolean)}{#if on}<span class="badge"><Check size={11} strokeWidth={4} /></span>{/if}{/snippet}

{#if shown(t('Style'), [...Object.values(LOOKS), ...packs.here].map((l) => t(l.name)).join(' '))}<fieldset data-find={t('Style')}>
  <legend>Style</legend>
  {#if showSplit}<div class="part-head"><span>Base styles</span><small class="soft">Work with every theme colour</small></div>{/if}
  <div class="looks glide ring">
    {#each Object.entries(LOOKS) as [id, l]}
      {const on = $derived(settings.look === id && !pack())}
      <button class={['look', `as-${id}`, { here: on }]} aria-pressed={on} title={t(l.about)} onclick={() => { packs.look(id as OwnLook); if (settings.sounds) audition(id as OwnLook) }}>
        <span class="taste"><Logo look={id as OwnLook} level={0.55} height="min(1.7em, 19cqi)" /></span>
        <span class="called">{t(l.name)}</span>
      </button>
    {/each}
    {#each basePacks as p (p.id)}
      {const on = $derived(pack()?.id === p.id)}
      <button class={['look', `as-${p.base}`, { here: on }]} aria-pressed={on} title={t(p.about)} onclick={() => packs.wear(p)}>
        <span class="taste"><Logo look={p.base} level={0.55} height="min(1.7em, 19cqi)" /></span>
        <span class="called" style:font-family={lettersOf(p)}>{t(p.name)}</span>
      </button>
    {/each}
  </div>
  {#if showSplit}<div class="style-split">
    <div class="part-head"><span>Full styles</span><small class="soft">Keep their own page colours</small></div>
    {#if few}<div class="worlds" role="group" aria-label="More styles">
      {#each packs.all.filter((p) => p.own) as p (p.id)}
        {const on = $derived(pack()?.id === p.id)}
        {const seen = $derived(picture(p.id, tone() === 'light'))}
        <button class={{ on }} aria-pressed={on} title={t(p.about)} disabled={packs.busy[p.id]} onclick={() => packs.use(p, true)}>
          <span class="seen" style:background={p.colours[tone()]?.bg}>{#if seen}<img src={seen} alt="" draggable="false" />{/if}</span>{@render tick(on)}<span class="clip">{t(p.name)}</span>
        </button>
      {/each}
    </div>{/if}
    {#if fullPacks.length}<div class="looks glide ring">
      {#each fullPacks as p (p.id)}
        {const on = $derived(pack()?.id === p.id)}
        <button class={['look', `as-${p.base}`, { here: on }]} aria-pressed={on} title={t(p.about)} onclick={() => packs.wear(p)}>
          <span class="taste"><Logo look={p.base} level={0.55} height="min(1.7em, 19cqi)" /></span>
          <span class="called" style:font-family={lettersOf(p)}>{t(p.name)}</span>
        </button>
      {/each}
    </div>{/if}
  </div>{/if}
  {#if !few}<div class="more"><button class="btn" onclick={more}><Plus size={16} />Get more styles</button><button class="btn" onclick={() => packs.take()}><FolderOpen size={16} />Import .decant-look file…</button></div>{/if}
  {const own = $derived(pack())}
  <small class="soft">{own ? (own.about ? `${t(own.about)}. ` : '') : `${t(ALL[settings.look].about)}. `}{settings.look === 'glow' && !own && tone() === 'light' ? 'Looks best in Dark or Onyx.' : isWorld(settings.look) ? 'Changes the layout, scenery, icons, logo, sounds and movement.' : 'Changes materials, icons, jars, sounds and movement.'}</small>
</fieldset>{/if}
{#if shown(t('Mode'), MODES.map(([, name]) => t(name)).join(' '))}<fieldset data-find={t('Mode')}>
  <legend>Mode</legend>
  <div class="squares">
    {#each MODES as [id, name] (id)}
      {const on = $derived(settings.mode === id)}
      {const [page, card, line] = $derived(modeColours(id === 'system' ? autoTone() : id))}
      <button class={['sq', { on }]} style="--page:{page};--card:{card};--rim:{line}" aria-pressed={on} title={t(name)} aria-label={t(name)} onclick={() => spread(() => (settings.mode = id))}>
        <span class="face mode">{#if id === 'system'}<RefreshCw size={19} strokeWidth={2} color={autoTone() === 'light' ? '#33353b' : '#e9eaee'} />{/if}</span>{@render tick(on)}
      </button>
    {/each}
    <span class="now"><b>{t(MODES.find(([id]) => id === settings.mode)![1])}</b><small class="soft">{t(ABOUT_MODE[settings.mode])}</small></span>
  </div>
</fieldset>{/if}
{#if shown(t('Theme'), [...SETS.flatMap(([, ids]) => ids), ...OLEDS].map((id) => look(id).name).join(' '))}<fieldset data-find={t('Theme')}>
  <legend>Theme<span class="soft">{over || theme().name}</span></legend>
  {#if locked}<small class="soft note">{t(coloured!.name)} has its own page colours, so a theme changes little besides the app icon.</small>{/if}
  <div class={['sets', { dim: locked }]}>
    {#snippet swatch(g: Theme, pick: () => void, black = false)}
      {const on = $derived(theme().id === g.id)}
      <button class={['sq', { on }]} aria-pressed={on} title={g.name} aria-label={g.name} onpointerenter={() => (over = g.name)} onpointerleave={() => (over = '')} style="--h:{g.h};--h2:{g.h2};--c:{g.c};--pour:{g.pour}" onclick={() => spread(() => { pick(); settings.pour = null })}>
        <span class={['face theme', { black }]}><svg viewBox="0 0 40 40" aria-hidden="true"><path d="M0 26c5-4 10-4 15 0s14 4 25-1v15H0z" /></svg></span>{@render tick(on)}
      </button>
    {/snippet}
    {#each SETS as [name, ids] (name)}
      <div role="group" aria-label={t(name)}><small class="soft" aria-hidden="true">{t(name)}</small><div class="squares">{#each ids as id (id)}{@render swatch(look(id), () => { settings.glass = id as Glass; settings.oled = null })}{/each}</div></div>
    {/each}
    <div role="group" aria-label="OLED"><small class="soft" aria-hidden="true">OLED</small><div class="squares">{#each OLEDS as id (id)}{@render swatch(look(id), () => { settings.mode = 'oled'; settings.oled = id }, true)}{/each}</div></div>
  </div>
  <small class="soft">The two black ones are made for Onyx, and choosing one turns it on.</small>
</fieldset>{/if}
{#if !few}
{#if fits(t('Accent colour'))}<fieldset data-find={t('Accent colour')}>
  <legend>Accent colour</legend>
  <div class="pours glide ring">
    {#each pours as [c, name]}
      <button class={['dot', { here: picked === c }]} style="background:{c}" aria-label={t(name)} title={t(name)} aria-pressed={picked === c} onclick={() => spread(() => (settings.pour = c === theme().pour ? null : c))}>{#if picked === c}<Check size={16} color="var(--on-pour)" strokeWidth={3} />{/if}</button>
    {/each}
    <label class="custom" title="Custom colour"><input class={{ here: !pours.some(([c]) => c === picked) }} type="color" aria-label="Custom colour" value={picked} oninput={(e) => (settings.pour = e.currentTarget.value)} /><span>Custom</span></label>
  </div>
</fieldset>{/if}
{#if fits(t('App icon'))}<fieldset data-find={t('App icon')}>
  <legend>App icon<span class="soft">{t(TILES[settings.icon].name)}</span></legend>
  <div class="squares">
    {#each TILE_IDS as id (id)}
      {const on = $derived(settings.icon === id)}
      <button class={['sq', { on }]} aria-pressed={on} title={t(TILES[id].name)} aria-label={t(TILES[id].name)} onclick={() => (settings.icon = id)}>
        <img class="face" alt="" draggable="false" src="data:image/svg+xml,{encodeURIComponent(TILES[id].draw('p', paint()))}" />{@render tick(on)}
      </button>
    {/each}
  </div>
  <small class="soft">Shown on the taskbar, in the system tray and on Decant’s shortcuts.</small>
</fieldset>{/if}
{/if}

<style>
  fieldset { border: 0; margin: 0; padding: 0; min-width: 0; } legend { padding: 0 0 0.5em; font-weight: 500; }
  .part-head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0.2em 0.6em; margin-bottom: 0.45em; font-size: 0.92em; font-weight: 500; }
  .part-head small { font-weight: 400; font-size: 0.94em; }
  .style-split { margin-top: 0.85em; padding-top: 0.85em; border-top: 1px solid var(--line); }
  .note { display: block; margin: -0.15em 0 0.65em; }
  .sets.dim { opacity: 0.55; transition: opacity 0.16s; }
  .sets.dim:is(:hover, :focus-within) { opacity: 1; }
  .looks { display: grid; grid-template-columns: repeat(auto-fill, minmax(max(5.6em, 22%), 1fr)); gap: 0.6em 0.5em; margin-bottom: 0.5em; } .looks::before { border-radius: var(--round); }
  .look { display: grid; gap: 0.5em; padding: 0.7em 0.2em 0.55em; min-width: 0; border: 1px solid var(--line); border-radius: var(--round); background: var(--sunk); text-align: center; }
  .look:hover { background: color-mix(in oklch, var(--sunk), var(--ink) 5%); } .look:active { scale: 0.97; }
  .more { display: flex; flex-wrap: wrap; gap: 0.5em; margin-block: 0.2em 0.7em; } .look .called { overflow-wrap: anywhere; }
  .worlds { display: grid; grid-template-columns: repeat(auto-fill, minmax(6.2em, 1fr)); gap: 0.6em 0.5em; margin-bottom: 0.5em; }
  .worlds button { position: relative; display: grid; gap: 0.3em; min-width: 0; padding: 0; border: 0; background: none; font-size: 0.92em; font-weight: 500; text-align: center; transition: scale 0.2s var(--spring); } .worlds button:active { scale: 0.96; transition-duration: 0.04s; }
  .seen { display: block; aspect-ratio: 1180 / 780; border-radius: calc(var(--round) * 0.5); overflow: clip; box-shadow: 0 0 0 1px var(--edge); } .seen img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .worlds button:hover .seen { box-shadow: 0 0 0 1px var(--ink); } .worlds .on .seen { box-shadow: 0 0 0 2px var(--surface), 0 0 0 4px var(--focus); }
  .taste { container-type: inline-size; display: grid; place-items: center; min-height: 1.9em; } .taste :global(.logo) { color: var(--ink); }
  .called { font: 600 1.05em/1.2 var(--display); } .look.here .called { text-decoration: underline; text-decoration-thickness: 2px; text-underline-offset: 4px; text-decoration-color: var(--pour); }
  /* Each name in its own look's letters, with Windows' own behind them for the languages those don't have. See looks.css. */
  .as-glass .called { font-family: 'Familjen Grotesk Variable', var(--cjk), sans-serif; } .as-deck .called { font-family: Bahnschrift, var(--cjk), sans-serif; } .as-plain .called { font-family: 'Segoe UI Variable Display', 'Segoe UI', var(--cjk), sans-serif; } .as-paper .called { font-family: 'Literata Variable', Georgia, var(--cjk), serif; }
  .as-clay .called { font-family: 'Nunito Variable', var(--cjk), sans-serif; font-weight: 850; } .as-pixel .called { font-family: 'Jersey 15', var(--cjk), sans-serif; font-weight: 400; font-size: 1.35em; line-height: 0.93; } .as-glow .called { font-family: 'Exo 2 Variable', var(--cjk), sans-serif; font-weight: 350; }
  :global(:lang(ru, uk)) .as-glass .called { font-family: 'Segoe UI Variable Display', 'Segoe UI', sans-serif; } :global(:lang(ru, uk)) .as-pixel .called { font-family: 'Pixelify Sans Variable', sans-serif; font-size: 1.05em; line-height: 1.2; }
  /* Small squares with soft corners: modes, themes and app icons. Each shows what it does and nothing else. */
  legend { display: flex; gap: 0.6em; align-items: baseline; width: 100%; } legend .soft { font-weight: 400; }
  .squares { display: flex; flex-wrap: wrap; gap: 9px; align-items: center; } .squares + small, .sets + small { display: block; margin-top: 0.7em; }
  .sets { display: flex; flex-wrap: wrap; gap: 0.75em 1.7em; } .sets small { display: block; margin-bottom: 0.45em; font-size: 0.86em; }
  .sq { --size: 44px; position: relative; width: var(--size); height: var(--size); padding: 0; border: 0; background: none; border-radius: 30%; transition: scale 0.2s var(--spring); }
  .face { display: block; width: 100%; height: 100%; border-radius: 28%; overflow: hidden; }
  @supports (corner-shape: squircle) { .sq, .face { border-radius: 42%; corner-shape: squircle; } }
  .sq:hover { scale: 1.07; } .sq:active { scale: 0.93; transition-duration: 0.04s; }
  .sq.on { outline: 2px solid var(--focus); outline-offset: 2px; }
  /* Moving along them with Tab looks different from the one that's chosen. */
  .sq:focus-visible { outline: 3px solid var(--ink); outline-offset: 3px; }
  .badge { position: absolute; top: -5px; inset-inline-end: -5px; display: grid; place-items: center; width: 17px; height: 17px; border-radius: 50%; background: var(--focus); color: var(--surface); box-shadow: 0 0 0 2px var(--surface); animation: pop 0.24s var(--spring); }
  @keyframes pop { from { scale: 0.3; opacity: 0; } }
  .mode { display: grid; place-items: center; background: var(--page); box-shadow: inset 0 0 0 1px var(--rim), 0 0 0 1px color-mix(in oklch, var(--ink) 16%, transparent); }
  .theme { background: linear-gradient(150deg, oklch(0.5 calc(0.092 * var(--c)) var(--h2)), oklch(0.335 calc(0.07 * var(--c)) var(--h)) 72%); }
  .theme.black { background: #000; box-shadow: inset 0 0 0 1.5px oklch(0.55 calc(0.08 * var(--c)) var(--h)); }
  .theme svg { display: block; width: 100%; height: 100%; } .theme path { fill: var(--pour); }
  .now { flex: 1 1 100%; line-height: 1.3; } .now b { font-weight: 600; margin-inline-end: 0.5em; }
  .pours { display: flex; flex-wrap: wrap; gap: 0.6em; align-items: center; }
  .dot { width: 2.1em; height: 2.1em; padding: 0; border-radius: 50%; border: 0; display: grid; place-items: center; }
  .pours::before { border-radius: 50%; } .dot:active { scale: 0.88; }
  .custom { display: flex; align-items: center; gap: 0.5em; margin-inline-start: 0.3em; }
  input[type='color'] { appearance: none; width: 2.1em; height: 2.1em; padding: 0; border: 1px solid var(--edge); border-radius: 50%; background: none; overflow: hidden; }
  input[type='color']::-webkit-color-swatch-wrapper { padding: 0; } input[type='color']::-webkit-color-swatch { border: 0; }
</style>
