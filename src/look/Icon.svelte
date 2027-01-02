<script lang="ts">
  import type { Component } from 'svelte'
  import type { Props } from './icons'
  import { pack, settings } from '../lib/settings.svelte'
  import drawings from './icons.json'
  import { ALL, type LookId } from './looks'
  import { kit, type Drawings } from './worlds/kit.svelte'
  import type { Hand } from './worlds/worlds'
  let { name, lucide: Lucide, look, size = 24, color, strokeWidth, fill: asked, class: c, ...rest }: Props & { name: string; lucide: Component<Props> } = $props()
  const own = $derived(look ? null : pack()?.icons)
  /** `look` is a look's id, or the name of a family. */
  const family = $derived(own ? (own === 'lucide' ? undefined : own) : Object.hasOwn(ALL, look ?? settings.look) ? ALL[(look as LookId) ?? settings.look].icons : (look as Hand))
  // A world's icons are fetched. Until they're here, it's Lucide's.
  const set = $derived(family && ((drawings as Partial<Record<string, Drawings>>)[family] ?? kit.icons[family as Hand]))
  /** What can be filled, in every look: record, stop, play, pause and a favourite's star. */
  const SOLID: Record<string, string> = { Square: 'M4 4h16v16H4z', Circle: 'M12 3a9 9 0 0 1 0 18 9 9 0 0 1 0-18z', Play: 'M7 4.6v14.8a1.2 1.2 0 0 0 1.84 1.01l11.6-7.4a1.2 1.2 0 0 0 0-2.02L8.84 3.59A1.2 1.2 0 0 0 7 4.6z', Pause: 'M6 4h4.2v16H6zM13.8 4H18v16h-4.2z', Star: 'M12 2.5l2.95 5.98 6.6.96-4.78 4.65 1.13 6.57L12 17.56l-5.9 3.1 1.13-6.57-4.78-4.65 6.6-.96z' }
  const fill = $derived(asked === 'none' || !SOLID[name] ? undefined : asked)
</script>

{#if !set}<Lucide {size} color={color ?? 'currentColor'} {strokeWidth} fill={asked ?? 'none'} class={c} {...rest} />
{:else}<svg width={size} height={size} viewBox="0 0 {fill ? 24 : set.box} {fill ? 24 : set.box}" fill="none" class={['lucide', c]} style:color aria-hidden="true" {...rest}>{#if fill}<path fill="currentColor" d={family === 'pixel' && name === 'Circle' ? 'M8 4h8v2h2v2h2v8h-2v2h-2v2H8v-2H6v-2H4V8h2V6h2z' : SOLID[name]} />{:else}{@html set.draw[name]}{/if}</svg>{/if}
