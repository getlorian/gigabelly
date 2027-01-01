<script lang="ts">
  import type { Snippet } from 'svelte';
  import NotYet from './NotYet.svelte';
  import { pageName, pageNote } from './i18n';
  import { app, tabsOf, type View } from './state.svelte';
  let { view, scan = false, tools, children }: { view: View; scan?: boolean; tools?: Snippet; children: Snippet } = $props();
  /** The tabs above already show the name. */
  const tabbed = $derived(tabsOf(view).length > 0);
</script>

<section class={{ tabbed }}>
  <header>
    <div class="grow">
      <h1>{pageName(view)}</h1>
      {#if pageNote(view)}<p class="muted">{pageNote(view)}</p>{/if}
    </div>
    {#if tools && (!scan || app.overview)}<div class="tools">{@render tools()}</div>{/if}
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
  /* Wraps the tools instead of squeezing the text. */
  header > .grow { flex-basis: 260px; }
  .tools { display: flex; align-items: center; gap: 16px; }
  .tabbed { padding-top: 20px; }
  .tabbed header { align-items: center; margin-bottom: 20px; }
  /* Only for screen readers. */
  .tabbed h1 { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
</style>
