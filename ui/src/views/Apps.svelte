<script lang="ts" module>
  /** Time of the last full measurement. Milliseconds since the epoch. */
  let measured = 0;
</script>

<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import { prefersReducedMotion } from 'svelte/motion';
  import { flip } from 'svelte/animate';
  import { SvelteSet } from 'svelte/reactivity';
  import AppIcon from '../lib/AppIcon.svelte';
  import Mascot from '../lib/Mascot.svelte';
  import Page from '../lib/Page.svelte';
  import Segmented from '../lib/Segmented.svelte';
  import { api, type AppInfo, type Apps, type Glance, type HuntTick, type Part } from '../lib/api';
  import type { Bait } from '../lib/state.svelte';
  import { bytes, count, date } from '../lib/format';
  import { t } from '../lib/i18n';
  import { dim, numberMs, pop, rise } from '../lib/motion';
  import { app, attempt, jokes, onWindows, tookApp, unlock } from '../lib/state.svelte';

  let list = $state.raw<Apps | null>(null);
  let seen = $state.raw<Glance[]>([]);
  let tick = $state.raw<HuntTick | null>(null);
  let sort = $state<'size' | 'used' | 'name'>('size');
  let text = $state('');

  let request = 0;
  let again = $state(0);
  /** An uninstaller may have finished while another window was in front. */
  const returned = () => { if ((onWindows() || list?.apps.some((a) => a.store)) && list && !app.leaving && !app.plan) again++; };
  $effect(() => {
    void app.rev;
    void again;
    // After an undo, restored items are missing from the cached list.
    const fresh = !!untrack(() => app.restored) || Date.now() - measured > 600_000;
    const mine = ++request;
    // Names and icons are available at once. Sizes take a few seconds.
    if (!untrack(() => list)) attempt(api.glanceApps()).then((g) => { if (g) seen = g; });
    attempt(api.listApps(fresh, (x) => { if (mine === request) tick = x; })).then((r) => {
      if (r && fresh) measured = Date.now();
      if (mine !== request) return;
      tick = null;
      list = r ?? list ?? { apps: [], orphans: [] };
    });
  });

  const sum = (p: Part[]) => p.reduce((s, x) => s + x.size, 0);
  /** Path of an app, or the id of one that something else removes. It may have no known folder. */
  const placeOf = (a: AppInfo) => (a.parts[0]!.what === 'program' ? a.id : a.parts[0]!.path);
  interface Card { path: string; name: string; size: number; info: AppInfo | null }
  const cards = $derived.by<Card[]>(() => {
    const all = list
      ? list.apps.map((a) => ({ path: placeOf(a), name: a.name, size: sum(a.parts), info: a }))
      : seen.map((g) => ({ ...g, size: 0, info: null }));
    // Unknown last-use times are not the same as never used. They sort last.
    return all.sort((a, b) => (list && sort === 'size' && b.size - a.size)
      || (list && sort === 'used' && (a.info!.used ?? 1e12) - (b.info!.used ?? 1e12))
      || a.name.localeCompare(b.name));
  });
  /** The data of a store can contain the apps it manages. They count once. */
  const total = $derived.by(() => {
    const rooms = (list?.apps ?? []).filter((a) => !a.store).flatMap((a) => a.parts.map((p) => `${p.path}/`));
    return cards.reduce((s, c) => (c.info?.store && rooms.some((r) => c.info!.parts[0]!.path.startsWith(r)) ? s : s + c.size), 0);
  });
  // Makes "siir" match "Şiir".
  const plain = (s: string) => s.toLocaleLowerCase('tr').normalize('NFD').replace(/\p{M}/gu, '').replaceAll('ı', 'i');
  const shown = $derived(cards.filter((c) => plain(c.name).includes(plain(text.trim()))));
  const orphans = $derived((list?.orphans ?? []).filter((o) => plain(o.id).includes(plain(text.trim()))));

  const DAY = 86_400;
  function since(used: number | null) {
    if (!used) return '';
    const d = (Date.now() / 1000 - used) / DAY;
    if (d < 7) return t('a_week');
    if (d < 31) return t('a_month');
    return d < 730 ? t('a_months', { n: Math.floor(d / 30.5) }) : t('a_years', { n: Math.floor(d / 365.25) });
  }

  // Belly leaves its corner and appears in the grid as a fake app card.
  let grid = $state<HTMLElement>();
  let slot = $state(-1);
  let found = $state(false);
  /** The mascot has left the fake card. The empty tile stays for a moment. */
  let hole = $state(false);
  let fake = $state<HTMLElement>();
  let visits = 0;
  const later = new Set<ReturnType<typeof setTimeout>>();
  const after = (ms: number, f: () => void) => later.add(setTimeout(f, ms));
  const entries = $derived.by<(Card | null)[]>(() => {
    if (slot < 0 || !plain(t('fake_name')).includes(plain(text.trim()))) return shown;
    const at = Math.min(slot, shown.length);
    return [...shown.slice(0, at), null, ...shown.slice(at)];
  });
  const ready = $derived(!!list && cards.length > 3 && jokes() && !prefersReducedMotion.current);
  $effect(() => {
    if (!ready || app.hiding || slot >= 0) return;
    const wait = visits ? 60_000 + Math.random() * 40_000 : 5000 + Math.random() * 3000;
    let timer = setTimeout(function go() {
      // Does not move cards under the pointer, or while the page is busy.
      if (text || app.leaving || app.plan || app.outcome || app.restored || app.toasts.length || snack || app.snack || grid?.matches(':hover')) timer = setTimeout(go, 1500);
      else app.hiding = 'slips';
    }, wait);
    return () => clearTimeout(timer);
  });
  $effect(() => {
    if (app.hiding !== 'gone') return;
    after(900, function arrive() {
      if (grid?.matches(':hover')) return after(700, arrive);
      visits++;
      slot = 1 + Math.floor(Math.random() * Math.min(9, untrack(() => shown.length)));
    });
  });
  function caught() {
    if (found) return;
    found = true;
    after(1900, () => {
      const b = fake?.getBoundingClientRect();
      if (b?.width) app.exit = { x: b.left, y: b.top, w: b.width };
      hole = true;
      app.hiding = null;
      after(1500, () => {
        slot = -1;
        after(400, () => (found = hole = false));
      });
    });
  }
  onDestroy(() => {
    for (const x of later) clearTimeout(x);
    app.hiding = app.exit = app.gaze = null;
  });

  // Belly's eyes move from icon to icon and stay on the hovered one.
  let pointed = false;
  function gaze(card: Element | undefined, close: boolean) {
    const b = card?.querySelector('span')?.getBoundingClientRect();
    pointed = close;
    app.gaze = b ? { x: b.left + b.width / 2, y: b.top + b.height / 2, close } : null;
  }
  $effect(() => {
    if (!ready) return;
    const i = setInterval(() => {
      if (pointed) return;
      const all = grid?.querySelectorAll('.card') ?? [];
      gaze(all[Math.floor(Math.random() * all.length)], false);
    }, 1700);
    return () => clearInterval(i);
  });

  // After an app is removed and the sheet is closed, its icon becomes Belly's snack.
  let snack = $state.raw<Bait | null>(null);
  let from = { x: 0, y: 0 };
  $effect(() => {
    const [o, l] = [app.outcome, untrack(() => app.leaving)];
    if (o && l?.path) {
      snack = tookApp(l, o) ? { path: l.path, name: l.name, ...from } : null;
    } else if (!o && snack && !app.toasts.length) {
      // Waits until no notice covers the mascot. If it is hiding in the grid, the snack reveals it.
      if (app.restored || !jokes()) snack = null;
      else if (slot >= 0) untrack(caught);
      else if (!app.hiding) {
        app.snack = snack;
        snack = null;
      }
    } else if (app.restored) snack = null;
  });

  // A Windows program is gone before the sheet closes, so its snack waits for that.
  $effect(() => {
    const { eaten } = app;
    if (!eaten || app.leaving || app.plan || app.outcome || app.restored) return;
    app.eaten = null;
    if (jokes()) snack = { ...eaten, ...from };
  });

  function show(name: string, parts: Part[], a?: AppInfo, card?: Element) {
    const b = card?.getBoundingClientRect();
    from = b ? { x: b.left + b.width / 2, y: b.top + 56 } : { x: innerWidth / 2, y: innerHeight / 2 };
    app.leaving = {
      name, parts, path: a && placeOf(a), locked: a?.locked ?? null, left: !a && onWindows(), store: a?.store,
      note: !a ? t('a_orphans') : a.store ? [t('s_note', { s: a.store }), a.used && t('a_used', { d: date(a.used) })].filter(Boolean).join(', ') : onWindows() ? [a.maker, a.version && t('u_version', { v: a.version })].filter(Boolean).join(', ') : a.used ? t('a_used', { d: date(a.used) }) : t('a_unknown'),
      // Leftovers of removed apps are not preselected; the user decides.
      picked: new SvelteSet(a && !a.locked ? (a.store ? [] : parts).filter((p) => !p.risky && p.what !== 'program').map((p) => p.key) : []),
    };
  }
</script>

<svelte:window onfocus={returned} />
<Page view="apps">
  {#snippet tools()}
    {#if cards.length}
      <label class="search">
        <svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="7" cy="7" r="4.5" /><path d="M10.5 10.5 14 14" /></svg>
        <input type="search" bind:value={text} placeholder={t('a_find')} aria-label={t('a_find')} />
      </label>
      <Segmented bind:value={sort} label={t('sort')} options={[['size', t('weight_size')], ...(onWindows() ? [] : [['used', t('a_sort_used')] as ['used', string]]), ['name', t('name')]]} />
    {/if}
  {/snippet}
  <div class="scroll">
    {#if cards.length}
      <p class="muted num sum">
        {#if list}{t('a_total', { n: count(cards.length), a: bytes(total) })}
        {:else}{t('a_measuring', { n: tick?.done ?? 0, m: tick?.total || cards.length })}{/if}
      </p>
      <ul class="grid" in:rise bind:this={grid}>
        {#each entries as c (c?.path ?? 'belly')}
          <li animate:flip={{ duration: numberMs() }} transition:pop>
            {#if !c}
              <!-- Nothing here can be removed. Pressing it only exposes the mascot. -->
              <div class="card fake" role="presentation" onclickcapture={(e) => { e.stopPropagation(); unlock('impostor'); caught(); }}>
                <span class={['tile', { hole }]}><span class="him" bind:this={fake}>{#if !hole}<Mascot bubble={false} mood={found ? 'found' : 'posing'} />{/if}</span></span>
                <span class="cut name">{t(found ? 'fake_found' : 'fake_name')}</span>
                <span class="num size">{bytes(0)}</span>
                <span class="cut age">{t('fake_age')}</span>
              </div>
            {:else}
            <button class="card" disabled={!c.info} title={c.name} onclick={(e) => show(c.name, c.info!.parts, c.info!, e.currentTarget)}
              onpointerenter={(e) => gaze(e.currentTarget, true)} onpointerleave={() => gaze(undefined, false)}>
              <AppIcon path={c.path} name={c.name} />
              <span class="cut name">{c.name}</span>
              {#if c.info}
                {#if c.size || !onWindows()}<span class="num size" in:dim>{bytes(c.size)}</span>{/if}
                <span class="cut age" in:dim>{onWindows() && !c.size ? t('a_nosize') : (!onWindows() && since(c.info.used)) || c.info.store || c.info.maker}</span>
              {/if}
            </button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#if (list && !cards.length) || (list && text && !shown.length && !orphans.length)}<p class="muted" in:rise>{t('empty_plain')}</p>{/if}
    {#if orphans.length}
      <div in:rise>
        <h2>{t('a_orphans')}</h2>
        <p class="muted why">{t(onWindows() ? 'a_orphans_sub_win' : 'a_orphans_sub')}</p>
        <ul class="grid">
          {#each orphans as o (o.parts[0]!.path)}
            <li>
              <button class="card" title={o.id} onclick={() => show(o.id, o.parts)}>
                <AppIcon name={o.id.split('.').at(-1)} />
                <span class="cut name">{o.id}</span>
                <span class="num size">{bytes(sum(o.parts))}</span>
              </button>
            </li>
          {/each}
        </ul>
      </div>
    {/if}
    {#if onWindows() && list}
      <p class="muted store" in:rise>{t('a_store')} <button class="btn" onclick={() => attempt(api.openAppSettings())}>{t('u_settings')}</button></p>
    {/if}
  </div>
</Page>

<style>
  .search { display: flex; align-items: center; gap: 8px; width: 170px; background: var(--fill); border-radius: 99px; padding: 0 13px; transition: box-shadow 0.18s; }
  .search:focus-within { box-shadow: 0 0 0 2px var(--focus); }
  .search svg { width: 13px; flex: none; }
  .search circle, .search path { fill: none; stroke: var(--muted); stroke-width: 1.5; stroke-linecap: round; }
  .search input { flex: 1; min-width: 0; border: 0; outline: 0; background: none; color: var(--text); font: inherit; font-size: var(--note); padding: 5px 0; user-select: text; -webkit-user-select: text; -webkit-appearance: none; appearance: none; }
  .search input::placeholder { color: var(--muted); }
  ul { list-style: none; margin: 0; padding: 0; }
  .sum { margin-bottom: 10px; }
  /* Cards have no background until hovered. */
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(138px, 1fr)); gap: 6px; margin: 0 -10px; }
  .card { width: 100%; height: 100%; display: flex; flex-direction: column; align-items: center; border: 0; background: none; border-radius: 20px; padding: 16px 8px 14px; text-align: center; min-height: 164px; transition: background 0.18s; }
  .card > :global(span:first-child) { transition: transform 0.28s cubic-bezier(0.3, 1.5, 0.6, 1); }
  .card:hover { background: var(--card); }
  .card:hover > :global(span:first-child) { transform: translateY(-3px) scale(1.05); }
  .card:active > :global(span:first-child) { transform: scale(0.96); }
  /* Same margin and corner radius as the other icons. */
  .tile { position: relative; display: grid; place-items: center; width: 80px; aspect-ratio: 1; flex: none; }
  .tile::before { content: ''; position: absolute; inset: 9%; border-radius: 23%; background: var(--pickle); border: 1.5px dashed transparent; transition: background 0.25s, border-color 0.25s, opacity 0.25s; }
  .hole::before { background: transparent; border-color: var(--muted); opacity: 0.55; }
  .him { position: relative; width: 58px; }
  .cut { max-width: 100%; }
  .name { margin-top: 9px; font-size: var(--note); font-weight: 500; }
  .size { font: 400 var(--lead) / 1.35 var(--display); }
  .age { font-size: var(--small); color: var(--muted); }
  h2 { margin-top: 36px; }
  .store { display: flex; align-items: center; flex-wrap: wrap; gap: 6px 12px; margin-top: 30px; font-size: var(--note); }
  .store .btn { font-size: inherit; padding: 5px 13px; }
  .why { max-width: 70ch; margin: 4px 0 12px; }
</style>
