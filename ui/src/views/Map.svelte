<script lang="ts">
  import AllFiles from '../lib/AllFiles.svelte';
  import Bubbles from '../lib/Bubbles.svelte';
  import Page from '../lib/Page.svelte';
  import Segmented from '../lib/Segmented.svelte';
  import { lookup } from '../lib/about';
  import { api, type Item } from '../lib/api';
  import { bytes, count, pathOf, percent, placeName } from '../lib/format';
  import { aboutText, refusal, t } from '../lib/i18n';
  import { rise } from '../lib/motion';
  import { app, complain, selection, toggle, unlock } from '../lib/state.svelte';

  // Search is part of the full list view.
  let view = $state<'simple' | 'full'>('simple');
  $effect(() => {
    if (app.find) view = 'full';
  });
  let folder = $state.raw<{ here: Item; crumbs: [number, string][]; items: Item[]; more: number } | null>(null);
  let hover = $state(-1);
  const known = $derived(folder?.here.dir ? lookup(pathOf(folder.here)) : null);
  const here = $derived(known && aboutText(known));

  let request = 0;
  $effect(() => {
    void app.rev;
    const root = app.mapRoot;
    if (!app.overview) return;
    const mine = ++request;
    Promise.all([api.nodeInfo(root), api.folder(root)])
      .then(([node, inside]) => {
        if (mine !== request) return;
        folder = { here: node.item, crumbs: node.crumbs, items: inside.items.filter((i) => i.size > 0), more: inside.more };
        hover = -1;
        // The first crumb is the scanned folder itself.
        if (node.crumbs.length > 12) unlock('deep');
      })
      .catch(complain);
  });
  function enter(id: number) {
    app.mapRoot = id;
  }
  function menu(e: MouseEvent, item = folder?.items.find((i) => i.id === hover)) {
    e.preventDefault();
    if (item) app.menu = { x: e.clientX, y: e.clientY, item };
  }
  // The space bar previews the hovered item.
  $effect(() => {
    if (view === 'simple') app.hot = folder?.items.find((i) => i.id === hover) ?? null;
  });
  const pick = (i: Item) => (i.dir ? enter(i.id) : toggle(i));
</script>

<Page view="map" scan>
  {#snippet tools()}
    <Segmented bind:value={view} label={t('m_view')} options={[['simple', t('m_simple')], ['full', t('m_full')]]} />
  {/snippet}
  {#if view === 'full'}
    <div class="fill" in:rise><AllFiles /></div>
  {:else if folder}
    <div class="cols" in:rise>
      <!-- svelte-ignore a11y_no_static_element_interactions (the list next to it offers the same) -->
      <div class="picture" oncontextmenu={menu}>
        {#if folder.items.length}
          {#key folder.here.id}<Bubbles items={folder.items} more={folder.more} total={folder.here.size} bind:hover onpick={pick} />{/key}
        {:else}
          <p class="muted">{t('m_empty')}</p>
        {/if}
      </div>
      {#key folder.here.id}
        <aside in:rise>
          <nav>
            {#each folder.crumbs as [id, name], i (id)}
              {#if i}<span class="muted">/</span>{/if}
              <button class="cut" disabled={i === folder.crumbs.length - 1} onclick={() => enter(id)}>{i ? name : placeName(name)}</button>
            {/each}
          </nav>
          <p class="figure sum num">{bytes(folder.here.size)}</p>
          <p class="muted num">{t('files', { n: count(folder.here.files) })}</p>
          {#if here}<p class="here">{here.what}</p>{/if}
          {#if folder.crumbs.length > 1}<button class="btn back" onclick={() => enter(folder!.crumbs.at(-2)![0])}>{t('m_back')}</button>{/if}
          <ul>
            {#each folder.items as i (i.id)}
              <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
              <li class={{ hover: hover === i.id }} oncontextmenu={(e) => menu(e, i)} onmouseenter={() => (hover = i.id)} onmouseleave={() => (hover = -1)}>
                <input type="checkbox" aria-label={i.name} checked={selection.has(i.id)} disabled={!!i.locked} title={i.locked ? refusal(i.locked) : ''} onchange={() => toggle(i)} />
                <button onclick={() => pick(i)}>
                  <span class="cut grow">{i.name}</span>
                  <span class="num muted">{percent(i.size / folder.here.size)}</span>
                  <span class="num size">{bytes(i.size)}</span>
                </button>
              </li>
            {/each}
          </ul>
          {#if folder.more}<p class="muted more">{t('m_more', { n: count(folder.more) })}</p>{/if}
        </aside>
      {/key}
    </div>
  {/if}
</Page>

<style>
  .fill { flex: 1; min-height: 0; display: flex; flex-direction: column; }
  .cols { flex: 1; min-height: 0; display: grid; grid-template-columns: 1fr 270px; gap: 40px; padding-bottom: 28px; }
  .picture { position: relative; min-width: 0; min-height: 0; display: grid; place-content: center; }
  aside { display: flex; flex-direction: column; min-height: 0; }
  nav { display: flex; flex-wrap: wrap; gap: 0 6px; margin-bottom: 10px; }
  nav button { border: 0; background: none; padding: 0; color: var(--muted); max-width: 100%; }
  nav button:hover { color: var(--text); }
  nav button:disabled { color: var(--text); }
  .sum { font-size: var(--question); }
  .here { margin-top: 10px; font-size: var(--note); }
  .back { align-self: flex-start; margin-top: 12px; }
  ul { list-style: none; margin: 18px 0 0; padding: 0; overflow: auto; min-height: 0; }
  li { display: flex; align-items: center; gap: 11px; content-visibility: auto; contain-intrinsic-size: auto 39px; }
  li:not(:last-child) > button { box-shadow: inset 0 -1px 0 var(--line); }
  li input { width: 17px; height: 17px; }
  li button { flex: 1; min-width: 0; display: flex; gap: 10px; align-items: baseline; border: 0; background: none; padding: 9px 0; text-align: left; }
  li button > :first-child { transition: color 0.15s; }
  li.hover button > :first-child { color: var(--accent-text); }
  .size { width: 62px; text-align: right; }
  .more { padding-top: 10px; font-size: var(--note); }
</style>
