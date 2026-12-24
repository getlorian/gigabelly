<script lang="ts">
  /**
   * Removing a Windows program. Its own uninstaller does the work in its own window.
   * This sheet waits until the program is really gone, then offers what it left behind.
   */
  import { onDestroy } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import AppIcon from './AppIcon.svelte';
  import Dots from './Dots.svelte';
  import Mascot from './Mascot.svelte';
  import { api } from './api';
  import { refusal, t, tj } from './i18n';
  import { expand, push } from './motion';
  import { add } from './progress';
  import { app, attempt, moved, type Leaving } from './state.svelte';
  import { explain } from './trouble';

  let { it, onclose }: { it: Leaving; onclose: () => void } = $props();
  const program = $derived(it.parts[0]!);
  let step = $state<'ask' | 'wait' | 'clean'>('ask');
  let starting = $state(false);
  /** The started process has ended. It may have passed the work on to another one. */
  let returned = $state(false);
  let declined = $state(false);
  let error = $state<unknown>(null);
  const trouble = $derived(error === null ? null : explain(error));

  let left = false;
  onDestroy(() => (left = true));
  const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));

  let run = 0;
  async function start() {
    if (starting) return;
    starting = true;
    declined = false;
    error = null;
    const mine = ++run;
    try {
      const yes = await api.uninstallApp(program.key);
      if (left) return;
      if (yes) {
        returned = false;
        step = 'wait';
        watch(mine);
      } else {
        declined = true;
        step = 'ask';
      }
    } catch (e) {
      console.warn(e);
      error = e;
      // An earlier uninstaller may still be at work.
      if (step === 'wait') watch(mine);
    } finally {
      starting = false;
    }
  }

  async function watch(mine: number) {
    try {
      // Some remove their entry first and the files after it, so a gone entry counts
      // once the process has ended too, or after a few seconds.
      for (let gone = 0; gone < 6;) {
        await pause(1000);
        if (left || mine !== run) return;
        const s = await api.uninstallState();
        returned = !s.open;
        if (s.gone && !s.open) break;
        gone = s.gone ? gone + 1 : 0;
      }
      const parts = await api.uninstallRest();
      add('apps');
      app.eaten = { path: it.path!, name: it.name };
      await moved();
      if (left) return;
      if (parts.length) app.leaving = { name: it.name, path: it.path, parts, left: true, locked: null, note: t('u_left'), picked: new SvelteSet() };
      else step = 'clean';
    } catch (e) {
      if (left || mine !== run) return;
      console.warn(e);
      error = e;
      step = 'ask';
    }
  }
</script>

{#key step}
  <div in:push={{ x: step === 'ask' ? -1 : 1 }}>
    {#if step === 'ask'}
      <header>
        <AppIcon path={it.path} name={it.name} />
        <div class="grow">
          <h1 class="cut" title={it.name}>{it.name}</h1>
          <p class="muted cut">{it.note}</p>
        </div>
      </header>
      {#if it.locked}
        <p class="muted">{refusal(it.locked)}</p>
      {:else}
        <p class="muted">{t('u_ask')}</p>
      {/if}
      {#if trouble}
        <div class="said" role="alert" transition:expand><p class="voice">{trouble.title}</p><p class="muted">{trouble.help}</p></div>
      {:else if declined}
        <div class="said" role="status" transition:expand><p class="muted">{t('u_declined')}</p></div>
      {/if}
      <div class="stackd">
        {#if !it.locked}<button class="btn main big" onclick={start} disabled={starting}>{t(trouble ? 'u_retry' : 'u_start')}</button>{/if}
        {#if trouble?.fix === 'apps'}<button class="btn big" onclick={() => attempt(api.openAppSettings())}>{t('u_settings')}</button>{/if}
        {#if program.path}<button class="btn quiet big" onclick={() => attempt(api.revealPart(program.key))}>{t('reveal')}</button>
        {:else if it.locked}<button class="btn big" onclick={onclose}>{t('ok')}</button>{/if}
      </div>
    {:else if step === 'wait'}
      <div class="center">
        <AppIcon path={it.path} name={it.name} />
        <h1>{returned ? t('u_still') : tj('u_wait', 'u_wait_plain')}</h1>
        <p class="muted">{t(returned ? 'u_wait_returned' : 'u_wait_sub')}</p>
        <div class="dots"><Dots /></div>
      </div>
      {#if trouble}<div class="said" role="alert" transition:expand><p class="voice">{trouble.title}</p><p class="muted">{trouble.help}</p></div>{/if}
      <div class="stackd">
        {#if returned}<div transition:expand><button class="btn big" onclick={start} disabled={starting}>{t('u_again')}</button></div>{/if}
        <button class="btn quiet big" onclick={onclose}>{t('u_leave')}</button>
      </div>
    {:else}
      <div class="center">
        <div class="belly"><Mascot mood="spitting" line={t('done_quip')} /></div>
        <h1>{t('u_gone', { n: it.name })}</h1>
        <p class="muted">{t('u_clean')}</p>
      </div>
      <div class="stackd"><button class="btn main big" onclick={onclose}>{t('ok')}</button></div>
    {/if}
  </div>
{/key}

<style>
  header { display: flex; align-items: center; gap: 14px; --icon: 68px; margin: -4px 0 14px -5px; }
  .center { text-align: center; display: grid; gap: 6px; justify-items: center; }
  h1 { overflow-wrap: anywhere; }
  .dots { margin: 14px 0 0; }
  .belly { width: 180px; }
  .said { font-size: var(--note); }
  .said::before { content: ''; display: block; height: 16px; }
  .stackd { display: grid; gap: 8px; margin-top: 24px; }
  .big { width: 100%; padding: 11px 16px; font-size: var(--lead); }
  .quiet { margin-bottom: -10px; }
</style>
