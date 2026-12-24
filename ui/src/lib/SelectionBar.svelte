<script lang="ts">
  import { bytes, count } from './format';
  import { t, tj } from './i18n';
  import { expand } from './motion';
  import { bait } from './whims.svelte';
  import { app, openPlan, selectedSize, selection } from './state.svelte';
</script>

{#if selection.size}
  <div class="hold" transition:expand>
    <div class="bar">
      <span class="num">{bytes(selectedSize())}</span>
      <span class="muted grow">{t('selected', { n: count(selection.size) })}</span>
      <button class="btn quiet" onclick={() => selection.clear()}>{t('clear')}</button>
      <button class="btn main" {@attach bait} disabled={app.planning} onclick={() => openPlan([...selection.keys()])}>{tj('spit', 'spit_plain')}</button>
    </div>
  </div>
{/if}

<style>
  .hold { flex: none; }
  .bar { display: flex; align-items: center; gap: 12px; padding: 10px 10px 10px 20px; margin: 10px 0 20px; background: var(--card); border-radius: 99px; }
</style>
