<script lang="ts">
  import ItemRow from '../lib/ItemRow.svelte';
  import Page from '../lib/Page.svelte';
  import Segmented from '../lib/Segmented.svelte';
  import Thumb from '../lib/Thumb.svelte';
  import { api, type Forgotten, type Item } from '../lib/api';
  import { bytes, count, date } from '../lib/format';
  import { t, tj } from '../lib/i18n';
  import { rise } from '../lib/motion';
  import { ledge } from '../lib/season.svelte';
  import { app, attempt, go, pick, scan, selection, toggle } from '../lib/state.svelte';

  let months = $state(3);
  let found = $state.raw<Forgotten | null>(null);
  $effect(() => {
    void app.rev;
    const m = months;
    if (!app.overview) return;
    attempt(api.forgotten(m)).then((r) => {
      if (m === months && r) found = r;
    });
  });
  const downloads = $derived(found?.downloads ?? []);
  const shots = $derived(found?.screenshots ?? []);
  const sum = (l: Item[]) => l.reduce((a, i) => a + i.size, 0);
  const free = (l: Item[]) => l.filter((i) => !i.locked);
  const all = (l: Item[]) => free(l).every((i) => selection.has(i.id));
  function toggleAll(l: Item[]) {
    if (all(l)) free(l).forEach((i) => selection.delete(i.id));
    else free(l).forEach(pick);
  }
  function rescan() {
    go('check');
    scan({ type: 'home' });
  }
</script>

{#snippet head(title: string, l: Item[])}
  <div class="head">
    <h2 class="grow">{title}<span class="num muted">{bytes(sum(l))}</span></h2>
    {#if free(l).length}<button class="btn" onclick={() => toggleAll(l)}>{t(all(l) ? 'select_none' : 'select_all')}</button>{/if}
  </div>
{/snippet}

<Page view="forgotten" scan>
  {#snippet tools()}
    <span class="muted">{t('dl_for')}</span>
    <Segmented bind:value={months} label={t('dl_for')} options={[3, 6, 12].map((n) => [n, n === 12 ? t('year') : t('months', { n })])} />
  {/snippet}
  <div class="scroll">
    {#if downloads.length}
      <section in:rise>
        {@render head(t('dl_title'), downloads)}
        <ul class="group" {@attach ledge}>
          {#each downloads as i (i.id)}<ItemRow item={i} note={i.dir ? t('files', { n: count(i.files) }) : date(i.mtime)} />{/each}
        </ul>
      </section>
    {/if}
    {#if shots.length}
      <section in:rise>
        {@render head(t('shots_title'), shots)}
        <div class="group photos">
          {#each shots as f (f.id)}
            <button
              class={{ on: selection.has(f.id) }} aria-pressed={selection.has(f.id)} disabled={!!f.locked} title="{f.place}/{f.name}"
              onclick={() => toggle(f)} onpointerenter={() => (app.hot = f)} onpointerleave={() => (app.hot = null)} onfocus={() => (app.hot = f)}
              oncontextmenu={(e) => { e.preventDefault(); app.menu = { x: e.clientX, y: e.clientY, item: f }; }}
            >
              <Thumb id={f.id} name={f.name} />
              <span class="cut">{date(f.mtime)}</span>
              <small class="muted num">{bytes(f.size)}</small>
            </button>
          {/each}
        </div>
      </section>
    {/if}
    {#if found && !downloads.length && !shots.length && (found.downloads || found.screenshots)}<p class="muted">{tj('dl_none', 'dl_none_plain')}</p>{/if}
    {#if found && !found.downloads}
      <p class="muted outside">{t('dl_outside')}</p>
      <button class="btn rescan" onclick={rescan}>{t('scan_mine')}</button>
    {/if}
  </div>
</Page>

<style>
  section + section, section + .outside { margin-top: 36px; }
  .head { display: flex; align-items: center; gap: 20px; margin-bottom: 12px; }
  h2 span { font: 400 var(--lead) var(--ui); letter-spacing: 0; margin-left: 12px; }
  .photos { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 12px; padding: 14px; }
  .photos button { display: block; min-width: 0; border: 0; background: none; padding: 6px; border-radius: 16px; text-align: left; transition: background 0.15s, box-shadow 0.15s; }
  .photos button:hover { background: var(--hover); }
  .photos .on { background: var(--fill); box-shadow: inset 0 0 0 2px var(--orange); }
  .photos .cut { display: block; margin-top: 6px; font-size: var(--note); }
  .photos small { font-size: var(--small); }
  .rescan { margin-top: 14px; }
</style>
