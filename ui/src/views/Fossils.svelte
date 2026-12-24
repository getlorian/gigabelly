<script lang="ts">
  import ItemRow from '../lib/ItemRow.svelte';
  import Page from '../lib/Page.svelte';
  import Segmented from '../lib/Segmented.svelte';
  import SelectionBar from '../lib/SelectionBar.svelte';
  import { api, type Item } from '../lib/api';
  import { date } from '../lib/format';
  import { era, t, tj } from '../lib/i18n';
  import { rise } from '../lib/motion';
  import { ledge } from '../lib/season.svelte';
  import { app, attempt, jokes, selection, unlock } from '../lib/state.svelte';

  let years = $state(2);
  let list = $state.raw<Item[] | null>(null);
  $effect(() => {
    void app.rev;
    const y = years;
    if (!app.overview) return;
    attempt(api.fossils(y)).then((r) => {
      if (y !== years) return;
      list = r ?? [];
      if (list.some((i) => age(i) >= 10)) unlock('carbon');
    });
  });
  const age = (i: Item) => (Date.now() / 1000 - i.mtime) / 31_557_600;
</script>

<Page view="fossils" scan>
  {#snippet tools()}
    <span class="muted">{t('untouched')}</span>
    <Segmented bind:value={years} label={t('untouched')} options={[1, 2, 5, 10].map((n) => [n, n === 1 ? t('year') : t('years', { n })])} onchange={() => selection.clear()} />
  {/snippet}
  <div class="scroll">{#if list?.length}<ul class="group" in:rise {@attach ledge}>
    {#each list as i (i.id)}<ItemRow item={i} note={jokes() ? `${era(age(i))}, ${date(i.mtime)}` : date(i.mtime)} />{/each}</ul>
    {:else if list}<p class="muted">{tj('empty_list', 'empty_plain')}</p>{/if}</div>
  <SelectionBar />
</Page>
