<script lang="ts">
  import type { Snippet } from 'svelte';
  import NotYet from './NotYet.svelte';
  import { viewName, viewPlain, viewSub } from './i18n';
  import { app, type View } from './state.svelte';
  let { view, scan = false, tools, children }: { view: View; scan?: boolean; tools?: Snippet; children: Snippet } = $props();
</script>

<section>
  <header>
    <div class="grow">
      <h1>{viewName(view)}{#if viewPlain(view)}<span>{viewPlain(view)}</span>{/if}</h1>
      <p class="muted">{viewSub(view)}</p>
    </div>
    {#if tools && (!scan || app.overview)}{@render tools()}{/if}
  </header>
  {#if scan && !app.overview}
    <NotYet />
  {:else}
    {@render children()}
  {/if}
</section>

<style>
  section { height: 100%; display: flex; flex-direction: column; padding: 34px 32px 0; min-height: 0; }
  header { display: flex; align-items: flex-end; gap: 16px; margin-bottom: 24px; flex-wrap: wrap; }
  h1 span { font: 400 var(--lead) var(--ui); letter-spacing: 0; color: var(--muted); margin-left: 12px; }
</style>
