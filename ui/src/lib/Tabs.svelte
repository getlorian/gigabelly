<script lang="ts">
  /** Pages of the current section. */
  import { pageName, sectionName } from './i18n';
  import { app, go, sectionOf, type View } from './state.svelte';

  let { pages }: { pages: readonly View[] } = $props();
</script>

<nav aria-label={sectionName(sectionOf(app.view))}>
  {#each pages as v (v)}
    <button aria-current={app.view === v ? 'page' : undefined} onclick={() => go(v)}>{pageName(v)}</button>
  {/each}
</nav>

<style>
  nav { display: flex; gap: 24px; margin: 30px 32px 0; border-bottom: 1px solid var(--line); }
  button { position: relative; border: 0; background: none; padding: 4px 0 11px; font: 500 var(--lead) var(--display); color: var(--muted); white-space: nowrap; transition: color 0.18s; }
  button:hover, button[aria-current] { color: var(--text); }
  button::after { content: ''; position: absolute; inset: auto 0 0; height: 2px; border-radius: 2px; background: var(--orange); transform: scaleX(0); transition: transform 0.24s cubic-bezier(0.25, 0.8, 0.3, 1); }
  button[aria-current]::after { transform: none; }
</style>
