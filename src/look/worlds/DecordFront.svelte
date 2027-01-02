<script lang="ts">
  // Discord-style left server rail inside the sidebar. Purely decorative (aria-hidden in App.svelte); real tool buttons sit in the channel column beside it.
  import { app } from '../../lib/app.svelte'

  const PROCESS = new Set(['convert', 'download', 'compress', 'clean'])
  const EDIT = new Set(['video', 'sound', 'photo', 'pdf'])
  const ORGANISE = new Set(['rename', 'history'])

  const active = $derived(
    app.view === 'settings' ? 'settings'
      : PROCESS.has(app.view) ? 'process'
      : EDIT.has(app.view) ? 'edit'
      : ORGANISE.has(app.view) ? 'organise'
      : 'home',
  )
</script>

<div class="dc-rail">
  <div class={['dc-slot', { 'dc-on': active === 'home' }]}>
    <i class="dc-pill"></i>
    <span class="dc-guild dc-home">
      <svg viewBox="0 0 28 24" aria-hidden="true">
        <path fill="currentColor" d="M23.1 4.1A21 21 0 0 0 17.9 2.5l-.6 1.3a19 19 0 0 0-6.6 0l-.6-1.3A21 21 0 0 0 4.9 4.1C1.8 8.8 1 13.4 1.4 17.9a21 21 0 0 0 6.3 3.2l1.4-2.2a14 14 0 0 1-2.1-1l.5-.4c4.1 1.9 8.5 1.9 12.6 0l.5.4c-.7.4-1.4.7-2.1 1l1.4 2.2a21 21 0 0 0 6.3-3.2c.5-5.2-.9-9.7-3.1-13.8zM9.8 15.1c-1.2 0-2.2-1.1-2.2-2.5s1-2.5 2.2-2.5 2.2 1.1 2.2 2.5-1 2.5-2.2 2.5zm8.4 0c-1.2 0-2.2-1.1-2.2-2.5s1-2.5 2.2-2.5 2.2 1.1 2.2 2.5-1 2.5-2.2 2.5z" />
      </svg>
    </span>
  </div>
  <span class="dc-sep"></span>
  <div class={['dc-slot', { 'dc-on': active === 'process' }]}>
    <i class="dc-pill"></i>
    <span class="dc-guild">
      <svg viewBox="0 0 20 20" aria-hidden="true">
        <path fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M4 7h11l-2.5-2.5M16 13H5l2.5 2.5" />
      </svg>
    </span>
  </div>
  <div class={['dc-slot', { 'dc-on': active === 'edit' }]}>
    <i class="dc-pill"></i>
    <span class="dc-guild">
      <svg viewBox="0 0 20 20" aria-hidden="true">
        <path fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M3 13l4-4 3 3 4-5 3 3M3 5h14v10H3z" />
      </svg>
    </span>
  </div>
  <div class={['dc-slot', { 'dc-on': active === 'organise' }]}>
    <i class="dc-pill"></i>
    <span class="dc-guild">
      <svg viewBox="0 0 20 20" aria-hidden="true">
        <path fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M3 6h5l1.8 2H17v7H3z" />
      </svg>
    </span>
  </div>
  <div class="dc-spacer"></div>
  <span class="dc-sep"></span>
  <div class={['dc-slot', { 'dc-on': active === 'settings' }]}>
    <i class="dc-pill"></i>
    <span class="dc-guild dc-gear">
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="12" cy="12" r="3.2" fill="currentColor" />
        <path fill="currentColor" fill-rule="evenodd" d="M10.4 3h3.2l.6 2.2a7 7 0 0 1 1.6.66l2-1.15 2.26 2.26-1.15 2a7 7 0 0 1 .66 1.6L21.8 11v3.2l-2.2.6a7 7 0 0 1-.66 1.6l1.15 2-2.26 2.26-2-1.15a7 7 0 0 1-1.6.66l-.6 2.2h-3.2l-.6-2.2a7 7 0 0 1-1.6-.66l-2 1.15L4 18.4l1.15-2a7 7 0 0 1-.66-1.6L2.3 14.2V11l2.2-.6a7 7 0 0 1 .66-1.6L4 6.8l2.26-2.26 2 1.15a7 7 0 0 1 1.6-.66zM12 7.5a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9z" />
      </svg>
    </span>
  </div>
  <div class="dc-slot">
    <span class="dc-guild dc-plus">
      <svg viewBox="0 0 20 20" aria-hidden="true">
        <path fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" d="M10 4.5v11M4.5 10h11" />
      </svg>
    </span>
  </div>
</div>

<style>
  .dc-rail {
    position: absolute;
    inset-block: 0;
    inset-inline-start: 0;
    width: var(--dc-rail-w, 3.75em);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.48em;
    padding-block: 0.68em;
    background: var(--dc-rail);
    border-inline-end: 1px solid var(--nav-line);
    pointer-events: none;
  }
  .dc-slot {
    position: relative;
    display: grid;
    place-items: center;
    width: 100%;
    flex: none;
  }
  .dc-pill {
    position: absolute;
    inset-inline-start: 0;
    width: 4px;
    height: 8px;
    border-start-end-radius: 4px;
    border-end-end-radius: 4px;
    background: var(--dc-pill);
    opacity: 0;
    transform: scaleY(0.4);
    transition: height 0.2s var(--settle), opacity 0.16s, transform 0.2s var(--settle);
  }
  .dc-on .dc-pill {
    height: 2.2em;
    opacity: 1;
    transform: scaleY(1);
  }
  .dc-guild {
    display: grid;
    place-items: center;
    width: 2.55em;
    height: 2.55em;
    border-radius: 50%;
    background: var(--dc-guild);
    color: var(--dc-guild-ink);
    transition: border-radius 0.18s var(--settle), background-color 0.16s, color 0.14s;
  }
  .dc-guild svg {
    width: 1.28em;
    height: 1.28em;
  }
  .dc-home svg {
    width: 1.45em;
    height: 1.45em;
  }
  .dc-on .dc-guild,
  .dc-home {
    border-radius: 34%;
    background: var(--dc-blurple);
    color: #fff;
  }
  .dc-home:not(.dc-on .dc-home) {
    background: var(--dc-guild);
    color: var(--dc-guild-ink);
    border-radius: 50%;
  }
  .dc-on .dc-home {
    background: var(--dc-blurple);
    color: #fff;
    border-radius: 34%;
  }
  .dc-sep {
    flex: none;
    width: 1.75em;
    height: 2px;
    border-radius: 2px;
    background: var(--nav-line);
    opacity: 0.75;
  }
  .dc-spacer {
    flex: 1 1 auto;
  }
  .dc-plus {
    color: var(--dc-green);
  }
  :global(.frame.slim) .dc-rail {
    display: none;
  }
</style>
