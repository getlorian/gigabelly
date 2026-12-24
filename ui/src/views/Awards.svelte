<script lang="ts">
  import Page from '../lib/Page.svelte';
  import { ACHIEVEMENTS, type AchievementId } from '../lib/achievements';
  import { date } from '../lib/format';
  import { t } from '../lib/i18n';
  import { ledge } from '../lib/season.svelte';
  import { app, lang } from '../lib/state.svelte';

  const got = $derived(app.boot!.saved.achievements);
  const l = $derived(lang() === 'tr' ? 1 : 0);
  const all = Object.entries(ACHIEVEMENTS) as [AchievementId, (typeof ACHIEVEMENTS)[AchievementId]][];
  const sorted = $derived([...all].sort(([a], [b]) => (got[b] ?? 0) - (got[a] ?? 0)));
</script>

<Page view="awards">
  {#snippet tools()}<span class="num muted">{t('awards_count', { n: all.filter(([id]) => got[id]).length, m: all.length })}</span>{/snippet}
  <ul>
    {#each sorted as [id, a] (id)}
      {const on = $derived(got[id])}
      <li class={{ on }} {@attach ledge}>
        <span class="medal" aria-hidden="true"><svg viewBox="0 0 24 24">{#if on}<path d="M5 12.5l4.5 4.5L19 7.5" />{:else}<path d="M12 7v6M12 17v.01" />{/if}</svg></span>
        <span class="grow">
          <b>{on || !a[4] ? a[l] : t('secret')}</b>
          <span class="muted">{on || !a[4] ? a[l + 2] : '???'}</span>
          {#if on}<span class="muted num date">{date(on)}</span>{/if}
        </span>
      </li>
    {/each}
  </ul>
</Page>

<style>
  ul { flex: 1; overflow: auto; list-style: none; margin: 0; padding: 0 0 28px; display: grid; grid-template-columns: repeat(auto-fill, minmax(270px, 1fr)); gap: 10px; align-content: start; }
  li { display: flex; gap: 14px; align-items: center; background: var(--card); border-radius: 14px; padding: 14px; min-height: 92px; }
  li:not(.on) { background: none; border: 1px solid var(--line); }
  b { display: block; font: 600 var(--lead)/1.25 var(--display); }
  .grow > span { display: block; font-size: var(--note); }
  .date { font-size: var(--small) !important; }
  .medal { width: 44px; height: 44px; padding: 9px; border-radius: 12px; background: var(--raised); flex: none; }
  .on .medal { background: var(--pickle); }
  path { fill: none; stroke: var(--muted); stroke-width: 3; stroke-linecap: round; stroke-linejoin: round; }
  .on path { stroke: #141414; }
</style>
