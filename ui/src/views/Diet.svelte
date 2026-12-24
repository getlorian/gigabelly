<script lang="ts">
  import RuleRow from '../lib/RuleRow.svelte';
  import Page from '../lib/Page.svelte';
  import SelectionBar from '../lib/SelectionBar.svelte';
  import { api, type Suggestion } from '../lib/api';
  import { bytes, count } from '../lib/format';
  import { expand, rise } from '../lib/motion';
  import { t, tj } from '../lib/i18n';
  import { ledge } from '../lib/season.svelte';
  import { app, attempt, jokes, selection, unlock } from '../lib/state.svelte';

  let { menu }: { menu: 'junk' | 'dev' } = $props();
  let all = $state.raw<Suggestion[] | null>(null);
  $effect(() => {
    void app.rev;
    if (!app.overview) return;
    attempt(api.suggestions()).then((r) => {
      all = r ?? [];
      if (all.some((s) => s.rule === 'node_modules' && s.size >= 10e9)) unlock('heavy_modules');
      if (all.filter((s) => s.menu === 'dev').length >= 6) unlock('polyglot');
    });
  });
  let copies = $state(0);
  $effect(() => {
    if (menu === 'junk' && app.overview) api.localSnapshots().then((n) => (copies = n), console.warn);
  });
  const mine = $derived((all ?? []).filter((s) => s.menu === menu));
  const total = $derived(mine.filter((s) => s.risk !== 'info').reduce((a, s) => a + s.size, 0));
  const safe = $derived(mine.filter((s) => s.risk === 'safe'));

  const sizes = $derived(new Map(mine.flatMap((s) => s.details.map((d) => [d.id, d.size] as const))));
  function set(ids: number[], on: boolean) {
    for (const i of ids) {
      const size = sizes.get(i);
      // Items beyond the listed details are not shown and cannot be selected here.
      if (on && size !== undefined) selection.set(i, size);
      else selection.delete(i);
    }
  }
</script>

<Page view={menu === 'dev' ? 'dev' : 'diet'} scan>
  {#snippet tools()}
    {#if safe.length}<button class="btn" onclick={() => safe.forEach((s) => set(s.items, true))}>{t('select_all_safe')}</button>{/if}
  {/snippet}
  <div class="scroll">
    {#if total > 0}
      <div in:rise><p class="figure num">{bytes(total)}</p>
      {#if jokes() && total > 1e9}<p class="voice quip">{t('maybe_ate')}</p>{/if}</div>
    {:else if all}
      <p class="muted">{tj('empty_list', 'empty_plain')}</p>
    {/if}
    {#each ['safe', 'careful', 'info'] as const as risk (risk)}
      {const group = $derived(mine.filter((s) => s.risk === risk))}
      {#if group.length}
        <div in:rise out:expand>
        <h2>{t(risk)}</h2>
        <p class="muted">{t(`${risk}_sub`)}</p>
        <div class="group pad" {@attach ledge}>{#each group as s (s.rule)}
          <RuleRow {s} has={(id) => selection.has(id)} {set} />
        {/each}</div>
        </div>
      {/if}
    {/each}
    {#if copies}<div class="copies" in:rise><p>{t('snapshots', { n: count(copies) })}</p><p class="muted">{t('snapshots_sub')}</p></div>{/if}
  </div>
  <SelectionBar />
</Page>

<style>
  .copies { margin-top: 28px; font-size: var(--note); }
  .pad { padding: 0 16px; }
  .quip { color: var(--muted); }
  h2 { margin-top: 32px; }
  h2 + .muted { margin-bottom: 12px; }
</style>
