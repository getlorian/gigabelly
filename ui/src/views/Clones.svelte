<script lang="ts">
  import ItemRow from '../lib/ItemRow.svelte';
  import Page from '../lib/Page.svelte';
  import Segmented from '../lib/Segmented.svelte';
  import SelectionBar from '../lib/SelectionBar.svelte';
  import Thumb from '../lib/Thumb.svelte';
  import { api, type Army, type HuntTick, type Item } from '../lib/api';
  import { bytes, count, date } from '../lib/format';
  import { expand, rise } from '../lib/motion';
  import { t, tj } from '../lib/i18n';
  import { ledge } from '../lib/season.svelte';
  import { app, complain, jokes, selection, toggle, unlock } from '../lib/state.svelte';

  let mode = $state<'clones' | 'looks'>('clones');
  let min = $state(10);
  let tick = $state<HuntTick | null>(null);
  let hunting = $state(false);
  let stopped = false;
  let found = $state.raw<Record<'clones' | 'looks', Army[] | null>>({ clones: null, looks: null });
  const armies = $derived(found[mode]);
  let unread = $state(0);
  let rev = app.rev;
  // svelte-ignore state_referenced_locally
  let scan = app.overview?.scan;

  // Every removal from this page must leave at least one member of each group.
  $effect(() => {
    app.groups = mode;
    return () => void (app.groups = 'none');
  });

  async function hunt() {
    const what = mode;
    hunting = true;
    stopped = false;
    tick = null;
    selection.clear();
    try {
      if (what === 'looks') {
        const looks = await api.findLooks((x) => (tick = x));
        if (stopped) return;
        found = { ...found, looks: looks.groups };
        unread = looks.unread;
        return;
      }
      const list = await api.findClones(min, (x) => (tick = x));
      if (stopped) return;
      found = { ...found, clones: list };
      if (!list.length) unlock('only_child');
      if (list.reduce((s, a) => s + a.waste, 0) >= 1e9) unlock('clones');
    } catch (e) {
      complain(e);
    } finally {
      hunting = false;
    }
  }
  function stop() {
    stopped = true;
    api.cancel();
  }
  // After a cleanup, drops the moved files instead of reading the disk again.
  $effect(() => {
    if (app.rev === rev) return;
    rev = app.rev;
    // A new scan or restored files invalidate the groups.
    if (app.overview?.scan !== scan || app.restored) {
      scan = app.overview?.scan;
      found = { clones: null, looks: null };
      return;
    }
    const gone = new Set(app.outcome?.moved);
    const locked = app.outcome ? null : app.boot!.saved.keep.map((k) => k.path);
    const trim = (list: Army[] | null) => list && list
      .map((a) => {
        const files = a.files.filter((f) => !gone.has(f.id)).map((f) => (locked ? mark(f, locked) : f));
        const lost = a.files.filter((f) => gone.has(f.id)).reduce((s, f) => s + f.size, 0);
        return { ...a, files, waste: Math.max(0, a.waste - lost) };
      })
      .filter((a) => a.files.length > 1);
    found = { clones: trim(found.clones), looks: trim(found.looks) };
  });
  /** Reflects the hands-off list immediately. The engine enforces it regardless. */
  function mark(f: Item, keep: string[]): Item {
    const path = `${f.place}/${f.name}`.replaceAll('\\', '/').toLowerCase();
    const kept = keep.some((k) => `${path}/`.startsWith(`${k.replaceAll('\\', '/').toLowerCase()}/`));
    return kept ? { ...f, locked: 'kept' } : f.locked === 'kept' ? { ...f, locked: null } : f;
  }

  const waste = $derived((armies ?? []).reduce((s, a) => s + a.waste, 0));
  const pickRest = (a: Army) => { for (const f of a.files.slice(1)) if (!f.locked) selection.set(f.id, f.size); };
  // While clone groups are shown, Belly's twin appears.
  const crowd = $derived(mode === 'clones' && !hunting && !!armies?.length && jokes());
  $effect(() => {
    if (!crowd || app.twin) return;
    const timer = setTimeout(() => (app.twin = true), shows++ ? 70_000 : 2500);
    return () => clearTimeout(timer);
  });
  let shows = 0;
  $effect(() => () => void (app.twin = false));
  // Cancels a running search when the page is left.
  $effect(() => () => void (hunting && api.cancel()));
</script>

<Page view="clones" scan>
  {#snippet tools()}
    {#if hunting}
      <button class="btn" onclick={stop}>{t('stop')}</button>
    {:else}
      {#if mode === 'clones'}
        <span class="muted">{t('hunt_min')}</span>
        <Segmented bind:value={min} label={t('hunt_min')} options={[[1, '1 MB'], [10, '10 MB'], [100, '100 MB']]} />
      {/if}
      <button class="btn main" onclick={hunt}>{t(mode === 'clones' ? 'hunt' : 'looks')}</button>
    {/if}
  {/snippet}
  {#if !hunting}
    <div class="mode"><Segmented bind:value={mode} label={t('m_view')} options={[['clones', t('c_exact')], ['looks', t('c_looks')]]} onchange={() => selection.clear()} /></div>
  {/if}
  <div class="scroll">
    {#if hunting}
      <div in:rise><h2>{t(mode === 'looks' ? 'looks_busy' : tick?.stage === 2 ? 'hunt_2' : tick?.stage === 1 ? 'hunt_1' : 'hunt_0')}</h2>
      <progress max={tick?.total || 1} value={tick?.total ? tick.done : 0}></progress>
      {#if mode === 'looks' && tick?.total}<p class="muted num">{count(tick.done)} / {count(tick.total)}</p>
      {:else if tick?.stage === 2}<p class="muted num">{bytes(tick.done)} / {bytes(tick.total)}</p>{/if}</div>
    {:else if !armies}
      {#key mode}<p class="muted" in:rise>{t(mode === 'clones' ? 'hunt_note' : 'looks_note')}</p>{/key}
    {:else if !armies.length}
      <h2 in:rise>{tj(mode === 'clones' ? 'hunt_none' : 'looks_none', 'empty_plain')}</h2>
    {:else if mode === 'clones'}
      <div class="row head" in:rise>
        <h2 class="grow">{t('hunt_found', { a: bytes(waste) })}</h2>
        <button class="btn" onclick={() => armies.forEach(pickRest)}>{t('hunt_pick')}</button>
      </div>
      {#each armies as a (a.files[0]!.id)}
        <div class="card" in:rise|global out:expand>
          <p class="row"><span class="grow muted">{t('copies', { n: count(a.files.length), a: bytes(a.size) })}</span><b class="num">{bytes(a.waste)}</b></p>
          <ul class="group" {@attach ledge}>{#each a.files as f, i (f.id)}<ItemRow item={f} note={i ? date(f.mtime) : `${date(f.mtime)}, ${t('keeper')}`} />{/each}</ul>
        </div>
      {/each}
    {:else}
      <!-- No select-all button: similarity is a judgment, so each group must be reviewed. -->
      <h2 in:rise>{t('looks_found', { n: count(armies.length) })}</h2>
      {#each armies as a (a.files[0]!.id)}
        <div class="card" in:rise|global out:expand>
          <p class="row"><span class="grow muted">{t('looks_group', { n: count(a.files.length) })}</span><button class="btn quiet" onclick={() => pickRest(a)}>{t('looks_pick')}</button></p>
          <div class="photos">
            {#each a.files as f, i (f.id)}
              <button
                class={{ on: selection.has(f.id) }} aria-pressed={selection.has(f.id)} disabled={!!f.locked} title="{f.place}/{f.name}"
                onclick={() => toggle(f)} onpointerenter={() => (app.hot = f)} onpointerleave={() => (app.hot = null)} onfocus={() => (app.hot = f)}
                oncontextmenu={(e) => { e.preventDefault(); app.menu = { x: e.clientX, y: e.clientY, item: f }; }}
              >
                <Thumb id={f.id} name={f.name} />
                <span class="cut">{f.name}</span>
                <small class="muted num">{bytes(f.size)}{i ? '' : `, ${t('largest')}`}</small>
              </button>
            {/each}
          </div>
        </div>
      {/each}
    {/if}
    {#if !hunting && mode === 'looks' && armies && unread}<p class="muted unread" in:rise>{t('looks_unread', { n: count(unread) })}</p>{/if}
  </div>
  <SelectionBar />
</Page>

<style>
  .mode { margin-bottom: 18px; flex: none; }
  .card { margin-top: 22px; }
  .card > p { padding: 0 14px 8px 4px; }
  .photos { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 12px; }
  .photos button { display: block; min-width: 0; border: 0; background: none; padding: 6px; border-radius: 16px; text-align: left; transition: background 0.15s, box-shadow 0.15s; }
  .photos button:hover { background: var(--hover); }
  .photos .on { background: var(--fill); box-shadow: inset 0 0 0 2px var(--orange); }
  .photos .cut { display: block; margin-top: 6px; font-size: var(--note); }
  .photos small { font-size: var(--small); }
  .unread { margin-top: 18px; }
  progress { width: 100%; height: 8px; margin: 14px 0 8px; accent-color: var(--orange); }
</style>
