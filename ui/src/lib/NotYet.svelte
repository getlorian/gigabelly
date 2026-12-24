<script lang="ts">
  /** Shown while there is nothing to show. The empty place is for Belly: he comes over from his corner. */
  import { count } from './format';
  import { t, tj } from './i18n';
  import { app, go, scan } from './state.svelte';

  let place: HTMLElement;
  $effect(() => {
    app.place = place;
    // The next page may have called him already.
    return () => { if (app.place === place) app.place = null; };
  });
  function start() {
    go('check');
    scan({ type: 'home' });
  }
</script>

<div class="yet">
  <div class="place" bind:this={place}></div>
  <!-- He comes first, then the words. -->
  <div class={['words', { here: app.seated }]}>
    {#if app.scanning}
      <h1>{t('scanning')}</h1>
      <p class="muted num">{t('files', { n: count(app.tick?.files ?? 0) })}</p>
      <button class="btn" onclick={() => go('check')}>{t('yet_watch')}</button>
    {:else}
      <h1>{tj('yet', 'need_scan')}</h1>
      <p class="muted">{t('yet_sub')}</p>
      <button class="btn main" onclick={start}>{t('scan_mine')}</button>
      <button class="btn quiet" onclick={() => go('check')}>{t('yet_other')}</button>
    {/if}
  </div>
</div>

<style>
  .yet { margin: auto; padding: 44px 0 72px; display: flex; flex-direction: column; align-items: center; text-align: center; }
  .words { display: flex; flex-direction: column; align-items: center; opacity: 0; transform: translateY(8px); transition: opacity 0.26s, transform 0.26s; }
  .here { opacity: 1; transform: none; }
  .place { width: 210px; aspect-ratio: 1260 / 1180; margin-bottom: 22px; }
  p { margin: 6px 0 22px; }
  .quiet { margin-top: 6px; }
</style>
