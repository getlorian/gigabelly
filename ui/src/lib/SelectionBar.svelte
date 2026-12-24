<script lang="ts">
  import { api } from './api';
  import { bytes, count } from './format';
  import { t, tj } from './i18n';
  import { expand } from './motion';
  import { bait } from './whims.svelte';
  import { app, attempt, openPlan, selectedSize, selection } from './state.svelte';

  /** There is another disk with room on it. */
  let elsewhere = $state(false);
  const any = $derived(selection.size > 0);
  $effect(() => {
    void app.rev;
    if (any) attempt(api.moveTargets()).then((d) => (elsewhere = !!d?.length));
  });
</script>

{#if selection.size}
  <div class="hold" transition:expand>
    <div class="bar">
      <span class="num">{bytes(selectedSize())}</span>
      <span class="muted grow">{t('selected', { n: count(selection.size) })}</span>
      <button class="btn quiet" onclick={() => selection.clear()}>{t('clear')}</button>
      {#if elsewhere}<button class="btn" disabled={app.planning} onclick={() => (app.moving = { ids: [...selection.keys()], size: selectedSize(), running: false })}>{t('mv_button')}</button>{/if}
      <button class="btn main" {@attach bait} disabled={app.planning} onclick={() => openPlan([...selection.keys()])}>{tj('spit', 'spit_plain')}</button>
    </div>
  </div>
{/if}

<style>
  .hold { flex: none; }
  .bar { display: flex; align-items: center; gap: 12px; padding: 10px 10px 10px 20px; margin: 10px 0 20px; background: var(--card); border-radius: 99px; }
</style>
