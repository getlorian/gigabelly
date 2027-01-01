<script lang="ts">
  import RuleRow from '../lib/RuleRow.svelte';
  import Page from '../lib/Page.svelte';
  import { api, type Suggestion } from '../lib/api';
  import { bytes, count } from '../lib/format';
  import { expand, rise } from '../lib/motion';
  import { t, tj } from '../lib/i18n';
  import { ledge } from '../lib/season.svelte';
  import { app, attempt, jokes, noteDeveloper, selection, unlock } from '../lib/state.svelte';

  let all = $state.raw<Suggestion[] | null>(null);
  $effect(() => {
    void app.rev;
    if (!app.overview) return;
    attempt(api.suggestions()).then((r) => {
      all = r ?? [];
      noteDeveloper(all);
      if (all.some((s) => s.rule === 'node_modules' && s.size >= 10e9)) unlock('heavy_modules');
      if (all.filter((s) => s.menu === 'dev').length >= 6) unlock('polyglot');
    });
  });
  let copies = $state(0);
  $effect(() => {
    if (app.overview) api.localSnapshots().then((n) => (copies = n), console.warn);
  });
  const junk = $derived((all ?? []).filter((s) => s.menu === 'junk'));
  /** Empty on most computers, and then not mentioned. */
  const dev = $derived((all ?? []).filter((s) => s.menu === 'dev'));
  const removable = (l: Suggestion[]) => l.filter((s) => s.risk !== 'info').reduce((a, s) => a + s.size, 0);
  const total = $derived(removable(all ?? []));
  const safe = $derived((all ?? []).filter((s) => s.risk === 'safe'));

  const sizes = $derived(new Map((all ?? []).flatMap((s) => s.details.map((d) => [d.id, d.size] as const))));
  function set(ids: number[], on: boolean) {
    for (const i of ids) {
      const size = sizes.get(i);
      // Items beyond the listed details are not shown and cannot be selected here.
      if (on && size !== undefined) selection.set(i, size);
      else selection.delete(i);
    }
  }
</script>

{#snippet groups(list: Suggestion[])}
  {#each ['safe', 'careful', 'info'] as const as risk (risk)}
    {const group = $derived(list.filter((s) => s.risk === risk))}
    {#if group.length}
      <div class="risk" in:rise out:expand>
        <h3>{t(risk)}</h3>
        <p class="muted">{t(`${risk}_sub`)}</p>
        <div class="group pad" {@attach ledge}>{#each group as s (s.rule)}
          <RuleRow {s} has={(id) => selection.has(id)} {set} />
        {/each}</div>
      </div>
    {/if}
  {/each}
{/snippet}

<Page view="diet" scan>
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
    {@render groups(junk)}
    {#if dev.length}
      <div class="dev" in:rise out:expand>
        <h2>{t('dev_title')}{#if removable(dev)}<span class="num muted">{bytes(removable(dev))}</span>{/if}</h2>
        <p class="muted">{t('dev_sub')}</p>
        {@render groups(dev)}
      </div>
    {/if}
    {#if copies}<div class="copies" in:rise><p>{t('snapshots', { n: count(copies) })}</p><p class="muted">{t('snapshots_sub')}</p></div>{/if}
  </div>
</Page>

<style>
  .copies { margin-top: 28px; font-size: var(--note); }
  .pad { padding: 0 16px; }
  .quip { color: var(--muted); }
  .risk { margin-top: 28px; }
  h3 { font-size: var(--head); font-weight: 600; letter-spacing: -0.01em; }
  h3 + .muted { margin-bottom: 12px; }
  .dev { margin-top: 44px; padding-top: 30px; border-top: 1px solid var(--line); }
  .dev h2 { font-size: var(--title); font-weight: 500; }
  .dev h2 span { font: 400 var(--lead) var(--ui); letter-spacing: 0; margin-left: 12px; }
</style>
