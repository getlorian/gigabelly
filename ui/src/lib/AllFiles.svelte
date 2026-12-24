<script lang="ts">
  /** Every folder, one clean list at a time. Going deeper slides in, going back slides out. */
  import KindPicker from './KindPicker.svelte';
  import ItemRow from './ItemRow.svelte';
  import Segmented from './Segmented.svelte';
  import { api, type Item, type Kind } from './api';
  import { bytes, count, date, placeName } from './format';
  import { t, tj } from './i18n';
  import { expand, push, rise } from './motion';
  import { ledge } from './season.svelte';
  import { app, attempt, complain, selection } from './state.svelte';

  type Page = { here: Item; crumbs: [number, string][]; items: Item[]; more: number };
  let page = $state.raw<Page | null>(null);
  let dir = $state(1);
  let sort = $state<'size' | 'date' | 'name'>('size');
  let request = 0;
  $effect(() => {
    void app.rev;
    const id = app.mapRoot;
    const mine = ++request;
    Promise.all([api.nodeInfo(id), api.folder(id)])
      .then(([n, f]) => {
        if (mine !== request) return;
        dir = n.crumbs.length >= (page?.crumbs.length ?? 0) ? 1 : -1;
        page = { here: n.item, crumbs: n.crumbs, items: f.items, more: f.more };
      })
      .catch(complain);
  });
  const by = (items: Item[]) =>
    sort === 'size' ? items : [...items].sort((a, b) => (sort === 'date' ? b.mtime - a.mtime : a.name.localeCompare(b.name)));
  function enter(id: number) {
    selection.clear();
    app.mapRoot = id;
  }

  let text = $state('');
  let filter = $state(false);
  let minMb = $state(0);
  let days = $state(0);
  let kind = $state<Kind | ''>('');
  const narrowed = $derived(!!minMb || !!days || !!kind);
  let field: HTMLInputElement;
  // The shortcut may be what opened this page, so the request waits here to be taken.
  $effect(() => {
    if (!app.find) return;
    app.find = 0;
    field.focus();
    field.select();
  });
  let found = $state.raw<{ items: Item[]; more: number } | null>(null);
  let last = '';
  $effect(() => {
    void app.rev;
    const q = text.trim();
    const query = { text: q.length < 2 ? '' : q, kind: kind || null, min_mb: minMb, days };
    if (!query.text && !narrowed) return void (found = null);
    const mine = (last = JSON.stringify(query));
    const timer = setTimeout(async () => {
      const r = await attempt(api.search(query));
      if (mine !== last) return;
      // What is no longer listed must not stay picked.
      const ids = new Set(r?.items.map((i) => i.id));
      for (const id of selection.keys()) if (!ids.has(id)) selection.delete(id);
      found = r ?? { items: [], more: 0 };
    }, 220);
    return () => clearTimeout(timer);
  });
</script>

<div class="tools">
  <label class="search">
    <svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="7" cy="7" r="4.5" /><path d="M10.5 10.5 14 14" /></svg>
    <input type="search" bind:this={field} bind:value={text} placeholder={t('search')} aria-label={t('search')} />
  </label>
  <button class={['btn', { on: narrowed }]} aria-expanded={filter} onclick={() => (filter = !filter)}>{t('f_filter')}</button>
  <Segmented bind:value={sort} label={t('sort')} options={[['size', t('weight_size')], ['date', t('weight_date')], ['name', t('name')]]} />
</div>
{#if filter}
  <div class="filters" transition:expand>
    <div class="in">
      <span class="muted">{t('f_size')}</span>
      <Segmented bind:value={minMb} label={t('f_size')} options={[[0, t('f_any')], [100, '> 100 MB'], [1000, '> 1 GB'], [10000, '> 10 GB']]} />
      <span class="muted">{t('f_age')}</span>
      <Segmented bind:value={days} label={t('f_age')} options={[[0, t('f_any')], [-7, t('f_week')], [-30, t('f_month')], [365, t('f_year')], [1096, t('f_years')]]} />
      <span class="muted">{t('f_kind')}</span>
      <KindPicker bind:value={kind} folders side="left" />
    </div>
  </div>
{/if}

<div class="view">
  {#if found}
    <div class="page" in:rise>
      {#if found.items.length}<ul class="group" {@attach ledge}>{#each by(found.items) as i (i.id)}<ItemRow item={i} />{/each}</ul>{#if found.more}<p class="muted none">{t('m_more', { n: count(found.more) })}</p>{/if}
      {:else}<p class="muted none">{tj('empty_list', 'empty_plain')}</p>{/if}
    </div>
  {:else if page}
    {const p = $derived(page)}
    {#key p.here.id}
      <div class="page" in:push={{ x: dir }}>
        <header>
          {#if p.crumbs.length > 1}
            <button class="round" aria-label={t('m_back')} onclick={() => enter(p.crumbs.at(-2)![0])}><svg viewBox="0 0 12 12" aria-hidden="true"><path d="M7.5 2.5 4 6l3.5 3.5" /></svg></button>
          {/if}
          <div class="grow">
            <h2 class="cut">{p.crumbs.length > 1 ? p.here.name : placeName(p.crumbs[0]![1])}</h2>
            <p class="muted num">{bytes(p.here.size)}, {t('files', { n: count(p.here.files) })}</p>
          </div>
        </header>
        {#if p.items.length}
          <ul class="group" {@attach ledge}>
            {#each by(p.items) as i (i.id)}
              <ItemRow item={i} share={p.here.size ? i.size / p.here.size : 0} note={i.dir ? t('files', { n: count(i.files) }) : date(i.mtime)} onopen={(f) => enter(f.id)} />
            {/each}
          </ul>
          {#if p.more}<p class="muted none">{t('m_more', { n: count(p.more) })}</p>{/if}
        {:else}<p class="muted none">{t('m_empty')}</p>{/if}
      </div>
    {/key}
  {/if}
</div>

<style>
  .tools { display: flex; align-items: center; gap: 14px; margin-bottom: 18px; flex: none; }
  .search { flex: 1; display: flex; align-items: center; gap: 9px; background: var(--fill); border-radius: 99px; padding: 0 14px; transition: box-shadow 0.18s; }
  .search:focus-within { box-shadow: 0 0 0 2px var(--focus); }
  .search svg { width: 14px; flex: none; }
  .search circle, .search path, .round path { fill: none; stroke: var(--muted); stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .search input { flex: 1; border: 0; outline: 0; background: none; color: var(--text); font: inherit; padding: 7px 0; user-select: text; -webkit-user-select: text; -webkit-appearance: none; appearance: none; }
  .search input::placeholder { color: var(--muted); }
  .tools .on { background: var(--text); color: var(--bg); }
  .filters { flex: none; }
  .in { display: grid; grid-template-columns: auto 1fr; align-items: center; justify-items: start; gap: 10px 18px; padding-bottom: 20px; font-size: var(--note); }
  .view { flex: 1; min-height: 0; position: relative; margin: 0 -32px; overflow: hidden; }
  .page { height: 100%; overflow: auto; padding: 0 32px 28px; }
  header { display: flex; align-items: center; gap: 14px; margin-bottom: 14px; min-height: 44px; }
  .round { width: 34px; height: 34px; border-radius: 50%; border: 0; background: var(--fill); display: grid; place-items: center; flex: none; transition: background 0.15s, transform 0.12s; }
  .round:hover { background: var(--hover); }
  .round:active { transform: scale(0.94); }
  .round svg { width: 14px; }
  .round path { stroke: var(--text); }
  .none { text-align: center; padding: 18px; font-size: var(--note); }
</style>
