<script lang="ts">
  import type { Component } from 'svelte'
  import type { Props } from './icons'
  import { settings } from '../lib/settings.svelte'
  import drawings from './icons.json'
  import { LOOKS, type Look, type LookId } from './looks'
  let { name, lucide: Lucide, look, size = 24, color, strokeWidth, fill, class: c, ...rest }: Props & { name: string; lucide: Component<Props> } = $props()
  const family = $derived((LOOKS[(look as LookId) ?? settings.look] as Look).icons)
  const set = $derived(family && (drawings[family] as { box: number; draw: Record<string, string> }))
  /** Record and stop are filled in every look. */
  const SOLID: Record<string, string> = { Square: 'M4 4h16v16H4z', Circle: 'M12 3a9 9 0 0 1 0 18 9 9 0 0 1 0-18z' }
</script>

{#if !set}<Lucide {size} color={color ?? 'currentColor'} {strokeWidth} fill={fill ?? 'none'} class={c} {...rest} />
{:else}<svg width={size} height={size} viewBox="0 0 {fill ? 24 : set.box} {fill ? 24 : set.box}" fill="none" class={['lucide', c]} style:color aria-hidden="true" {...rest}>{#if fill}<path fill="currentColor" d={family === 'pixel' && name === 'Circle' ? 'M8 4h8v2h2v2h2v8h-2v2h-2v2H8v-2H6v-2H4V8h2V6h2z' : SOLID[name]} />{:else}{@html set.draw[name]}{/if}</svg>{/if}
