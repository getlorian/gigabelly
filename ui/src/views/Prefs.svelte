<script lang="ts">
  import type { Snippet } from 'svelte';
  import Page from '../lib/Page.svelte';
  import ProblemButton from '../lib/ProblemButton.svelte';
  import Segmented from '../lib/Segmented.svelte';
  import UpdateButton from '../lib/UpdateButton.svelte';
  import { t } from '../lib/i18n';
  import { expand } from '../lib/motion';
  import { shortPath } from '../lib/format';
  import { api } from '../lib/api';
  import { acceptKeep, app, attempt, complain, onMac, savePrefs, unkeep } from '../lib/state.svelte';
  import { MASCOTS } from '../mascot';

  const s = $derived(app.boot!.saved.settings);
  let jokes = $derived(s.jokes ? 'on' : 'off');
  let asking = $state(false);
  let latest = $state(false);
  async function look() {
    asking = true;
    const found = await attempt(api.checkUpdate());
    asking = false;
    latest = found === null;
    if (found) app.boot!.update = found;
  }
  // Shows the actual state, not the requested one.
  let watch = $derived(s.watch ? 'on' : 'off');
  async function setWatch() {
    const on = watch === 'on';
    try {
      await api.setWatch(on);
      s.watch = on;
    } catch (e) {
      watch = s.watch ? 'on' : 'off';
      complain(e);
    }
  }
</script>

{#snippet line(title: string, sub: string, control: Snippet)}
  <div class="line"><div class="grow"><b>{title}</b>{#if sub}<p class="muted">{sub}</p>{/if}</div>{@render control()}</div>
{/snippet}

<Page view="prefs">
  <div class="scroll">
    {@render line(t('p_lang'), '', langs)}
    {#snippet langs()}<Segmented bind:value={s.lang} label={t('p_lang')} options={[['auto', t('auto')], ['tr', 'Türkçe'], ['en', 'English']]} onchange={savePrefs} />{/snippet}
    {@render line(t('p_theme'), '', themes)}
    {#snippet themes()}<Segmented bind:value={s.theme} label={t('p_theme')} options={[['system', t('auto')], ['dark', t('dark')], ['light', t('light')]]} onchange={savePrefs} />{/snippet}
    {@render line(t('p_names'), t('p_names_sub'), names)}
    {#snippet names()}<Segmented bind:value={s.names} label={t('p_names')} options={[['belly', 'Belly'], ['plain', t('plain')]]} onchange={savePrefs} />{/snippet}
    {@render line(t('p_jokes'), t('p_jokes_sub'), jokesCtl)}
    {#snippet jokesCtl()}<Segmented bind:value={() => jokes, (v) => (s.jokes = v === 'on')} label={t('p_jokes')} options={[['on', t('on')], ['off', t('off')]]} onchange={savePrefs} />{/snippet}
    {@render line(t('p_appetite'), t('p_appetite_sub'), speed)}
    {#snippet speed()}<Segmented bind:value={s.appetite} label={t('p_appetite')} options={[['nibble', t('nibble')], ['normal', t('normal')], ['feast', t('feast')]]} onchange={savePrefs} />{/snippet}
    {#if Object.keys(MASCOTS).length > 1}
      {@render line(t('p_mascot'), '', mascots)}
    {/if}
    {#snippet mascots()}<Segmented bind:value={s.mascot} label={t('p_mascot')} options={Object.entries(MASCOTS).map(([k, m]) => [k, m.name])} onchange={savePrefs} />{/snippet}
    {@render line(t('p_watch'), t(onMac() ? 'p_watch_sub' : 'p_watch_sub_win'), watchCtl)}
    {#snippet watchCtl()}<Segmented bind:value={watch} label={t('p_watch')} options={[['on', t('on')], ['off', t('off')]]} onchange={setWatch} />{/snippet}
    {#if s.watch}
      <div transition:expand>
        {@render line(t('p_every'), t('p_every_sub'), every)}
        {#snippet every()}<Segmented bind:value={s.every} label={t('p_every')} options={[['never', t('never')], ['week', t('week')], ['day', t('day')]]} onchange={savePrefs} />{/snippet}
        {@render line(t('p_alert'), '', alertCtl)}
        {#snippet alertCtl()}<Segmented bind:value={s.alert} label={t('p_alert')} options={[[0, t('never')], ...[80, 90, 95].map((n): [number, string] => [n, t('w_percent', { p: n })])]} onchange={savePrefs} />{/snippet}
      </div>
    {/if}
    {@render line(t('p_updates'), t('p_updates_sub'), updatesCtl)}
    {#snippet updatesCtl()}<Segmented bind:value={() => (s.updates ? 'on' : 'off'), (v) => (s.updates = v === 'on')} label={t('p_updates')} options={[['on', t('on')], ['off', t('off')]]} onchange={savePrefs} />{/snippet}
    <div class="keeps">
      <b>{t('p_keep')}</b>
      <p class="muted">{t('p_keep_sub')}</p>
      {#if app.boot!.saved.keep_lost}
        <div class="lost" transition:expand>
          <p>{t('p_keep_lost')}</p>
          <button class="btn main" onclick={acceptKeep}>{t('p_keep_seen')}</button>
        </div>
      {/if}
      {#each app.boot!.saved.keep as k (k.path)}
        <div class="keep" transition:expand>
          <span class="cut grow" title={k.path}>{shortPath(k.path)}{#if k.skip}<span class="muted">, {t('p_keep_skip')}</span>{/if}</span>
          <button class="btn quiet" onclick={() => unkeep(k.path)}>{t('remove')}</button>
        </div>
      {/each}
    </div>
    {@render line(t('problem'), t('problem_sub'), problem)}
    {#snippet problem()}<ProblemButton />{/snippet}
    <p class="muted foot">{t('privacy')}</p>
    <p>{t('tagline')}</p>
    <p class="muted num version">GigaBelly {app.boot!.version}
      {#if app.boot!.update}<UpdateButton class="btn main" />
      {:else if latest}<span>{t('up_none')}</span>
      {:else}<button class="btn" disabled={asking} onclick={look}>{t('up_check')}</button>{/if}
    </p>
  </div>
</Page>

<style>
  .scroll { flex: 1; overflow: auto; max-width: 720px; padding-bottom: 28px; }
  .line { display: flex; align-items: center; gap: 24px; padding: 15px 0; border-bottom: 1px solid var(--line); flex-wrap: wrap; }
  .line b { font-weight: 500; }
  .keeps { padding: 15px 0; border-bottom: 1px solid var(--line); }
  .keeps b { font-weight: 500; }
  .keep { display: flex; align-items: center; gap: 12px; padding-top: 6px; }
  .lost { display: grid; gap: 10px; justify-items: start; margin-top: 12px; padding: 14px 16px; border-radius: 14px; background: var(--fill); }
  .version { display: flex; align-items: center; gap: 14px; min-height: 40px; }
  .foot { margin: 22px 0 6px; max-width: 60ch; }
</style>
