<script lang="ts">
  import Page from '../lib/Page.svelte';
  import { api } from '../lib/api';
  import { date, decimalComma } from '../lib/format';
  import { t } from '../lib/i18n';
  import { dim } from '../lib/motion';
  import { ledge } from '../lib/season.svelte';
  import { attempt, lang } from '../lib/state.svelte';

  let hide = $state(true);
  let saved = $state('');
  async function save(f: 'html' | 'csv' | 'json') {
    saved = '';
    if (await attempt(api.saveReport(f, hide, { turkish: lang() === 'tr', comma: decimalComma(), date: date(Date.now() / 1000) }))) saved = f;
  }
</script>

<Page view="report" scan>
  <div class="scroll">
    <p>{t('report_intro')}</p>
    <label class="row"><input type="checkbox" bind:checked={hide} />{t('report_private')}</label>
    <ul {@attach ledge}>
      {#each ['html', 'csv', 'json'] as const as f (f)}
        <li>
          <b class="num">{f.toUpperCase()}</b>
          <span class="grow muted">{t(`report_${f}`)}</span>
          {#if saved === f}<span class="ok" transition:dim>{t('report_saved')}</span>{/if}
          <button class="btn" onclick={() => save(f)}>{t('save')}</button>
        </li>
      {/each}
    </ul>
    <p class="muted">{t('report_cli')}</p>
    <pre>belly scan /srv --format json --private
belly disks --fail-above 90</pre>
  </div>
</Page>

<style>
  .scroll { flex: 1; overflow: auto; display: grid; gap: 14px; align-content: start; max-width: 620px; padding-bottom: 28px; }
  ul { list-style: none; margin: 4px 0 18px; padding: 0; background: var(--card); border-radius: 16px; }
  li { display: flex; align-items: center; gap: 16px; padding: 12px 14px 12px 20px; }
  li + li { border-top: 1px solid var(--line); }
  li b { width: 46px; }
  .ok { color: var(--good-text); font-weight: 500; }
  pre { margin: 0; font: var(--note)/1.7 var(--mono); background: var(--card); padding: 14px 20px; border-radius: 14px; user-select: text; -webkit-user-select: text; }
</style>
