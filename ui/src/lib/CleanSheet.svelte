<script lang="ts">
  /** The cleanup sheet: choose (suggestions or app parts), confirm, done. */
  import { prefersReducedMotion } from 'svelte/motion';
  import AppPick from './AppPick.svelte';
  import CountUp from './CountUp.svelte';
  import Dots from './Dots.svelte';
  import Haul from './Haul.svelte';
  import Mascot from './Mascot.svelte';
  import Modal from './Modal.svelte';
  import MoveAway from './MoveAway.svelte';
  import Pile from './Pile.svelte';
  import Room from './Room.svelte';
  import Uninstall from './Uninstall.svelte';
  import { bytes, count, shortPath } from './format';
  import { failure, refusal, t, worthLine } from './i18n';
  import { expand, numberMs, push } from './motion';
  import { bait } from './whims.svelte';
  import type { Plan } from './api';
  import { app, closePlan, executePlan, go, openPlan, undo } from './state.svelte';

  /** The items are on their way. Stays true long enough for the scene to be understood. */
  let hauling = $state(false);
  const step = $derived(app.restored ? 'restored' : hauling && app.plan ? 'haul' : app.outcome ? 'done' : app.plan ? 'confirm' : app.planning ? 'checking' : app.leaving ? (app.leaving.parts[0]?.what === 'program' ? 'uninstall' : 'app') : 'room');
  /** Items whose removal also removes them from other devices through a sync service. */
  const synced = $derived(app.plan?.items.filter((i) => i.cloud) ?? []);
  const services = $derived([...new Set(synced.map((i) => i.cloud!))].join(', '));
  /** Kinds of data in the plan that cannot be recreated, the worst loss first. */
  const personal = $derived((['wallet', 'passwords', 'photos', 'messages', 'notes', 'browser'] as const).filter((s) => app.plan?.items.some((i) => i.sensitive === s)));
  /** Git projects with work that may exist only here. */
  const unsent = $derived([...new Set(app.plan?.items.flatMap((i) => i.unsent ?? []))]);
  // Items with a warning sort first, then changed items.
  type Row = Plan['items'][number];
  const rank = (i: Row) => (i.sensitive ? 0 : i.unsent !== null ? 1 : i.cloud ? 2 : i.changed ? 3 : 4);
  const notes = (i: Row) => [i.sensitive && t(`private_${i.sensitive}`) + (i.vault ? ` (${i.vault})` : ''), i.unsent !== null && t('unsent_note'), i.cloud, i.changed && t('plan_changed')].filter(Boolean).join(', ');
  const order = { uninstall: -1, room: 0, app: 0, checking: 1, confirm: 2, haul: 3, done: 4, restored: 5 };
  /** The confirmation was reached from a list and leads back to it. */
  const listed = $derived(!!app.leaving || !!app.room);
  let last = 0;
  let from = $state(1);
  $effect.pre(() => {
    from = order[step] >= last ? 1 : -1;
    last = order[step];
  });

  let showFailed = $state(false);
  let undoing = $state(false);
  async function back() {
    undoing = true;
    showFailed = false;
    if (app.outcome?.undo != null) await undo(app.outcome.undo);
    undoing = false;
  }

  /** After an undo, Belly briefly shows a relieved line. */
  let relieved = $state(false);
  $effect.pre(() => {
    if (!app.restored || prefersReducedMotion.current) return;
    relieved = true;
    const timer = setTimeout(() => (relieved = false), 3900);
    return () => clearTimeout(timer);
  });
  let leaving = $state(false);
  const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
  /** What stayed, grouped by reason, largest first. */
  const stayed = $derived.by(() => {
    const sizes = new Map(app.plan?.items.map((i) => [i.path, i]));
    const all = (app.outcome?.failed ?? []).map((f) => ({ ...f, why: failure(f.error), size: sizes.get(f.path)?.size ?? 0, id: sizes.get(f.path)?.id ?? null }));
    const why = [...new Set(all.map((f) => f.why))].map((text) => {
      const l = all.filter((f) => f.why === text);
      return { text, n: l.length, size: l.reduce((s, f) => s + f.size, 0) };
    });
    return { all: all.sort((a, b) => b.size - a.size), size: all.reduce((s, f) => s + f.size, 0), why: why.sort((a, b) => b.size - a.size), ids: all.flatMap((f) => (f.id === null ? [] : [f.id])) };
  });
  /** Plays the icon exit first. The actual move is often too fast to see. */
  async function yes() {
    if (leaving) return;
    leaving = true;
    showFailed = false;
    await wait(numberMs() * 0.9);
    hauling = true;
    const start = performance.now();
    await executePlan();
    if (app.outcome?.count && !prefersReducedMotion.current) await wait(Math.max(700, 2600 - (performance.now() - start)));
    hauling = leaving = false;
  }

  function close() {
    if (app.progress || undoing || leaving) return;
    app.leaving = app.room = null;
    showFailed = false;
    closePlan();
  }
</script>

<Modal open={!!app.leaving || !!app.room || !!app.plan || app.planning || !!app.restored} label={t('review_title')} onclose={close}>
  {#key step}
    <div in:push={{ x: from }}>
      {#if step === 'room' && app.room}
        <Room room={app.room} onclose={close} />
      {:else if step === 'app' && app.leaving}
        <AppPick it={app.leaving} onclose={close} />
      {:else if step === 'uninstall' && app.leaving}
        <Uninstall it={app.leaving} onclose={close} />
      {:else if step === 'checking'}
        <div class="center">
          <h1>{t('checking')}</h1>
          <p class="muted">{t('checking_sub')}</p>
          <div class="dots"><Dots /></div>
          <button class="btn" onclick={closePlan}>{t('cancel')}</button>
        </div>
      {:else if step === 'confirm' && app.plan}
        {const p = $derived(app.plan)}
        <div class="center">
          {#if p.items.length}
            <Pile items={p.items} {leaving} />
            <h1><span class="figure num">{bytes(p.total)}</span>{t('plan_ask')}</h1>
            <p class="muted note">{t('plan_note')}</p>
            {#if personal.length}
              <div class="alert" role="note">
                <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="8" cy="15.5" r="4" /><path d="M11 12.5 19.5 4M16 7.5l3 3" /></svg>
                <div><b>{t('plan_private')}</b>{#each personal as s (s)}<p>{t(`private_${s}`)}: {t(`private_${s}_sub`)}</p>{/each}</div>
              </div>
            {/if}
            {#if unsent.length}
              <div class="alert" role="note">
                <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="7" cy="6" r="2.5" /><circle cx="7" cy="18" r="2.5" /><circle cx="17" cy="9" r="2.5" /><path d="M7 8.5v7M17 11.5c0 3-4 3-10 4" /></svg>
                <div><b>{t('plan_unsent')}</b><p>{t('plan_unsent_sub', { p: unsent.slice(0, 3).join(', ') + (unsent.length > 3 ? ` +${count(unsent.length - 3)}` : '') })}</p></div>
              </div>
            {/if}
            {#if synced.length}
              <div class="alert" role="note">
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 18.5a4.5 4.5 0 0 1-.6-8.96 6 6 0 0 1 11.5 1.5A3.75 3.75 0 0 1 17.5 18.5Z" /></svg>
                <div><b>{t('plan_cloud')}</b><p>{p.items.length === 1 ? t('plan_cloud_one', { s: services }) : t('plan_cloud_sub', { n: count(synced.length), s: services })}</p></div>
              </div>
            {/if}
          {:else}<h1>{t('plan_none')}</h1>{/if}
        </div>
        {#if p.items.length && (!app.room || personal.length || unsent.length || synced.length || p.items.some((i) => i.changed))}
          <ul class="paths">
            {#each [...p.items].sort((a, b) => rank(a) - rank(b)).slice(0, 200) as i (i.path)}<li><span class="cut" title={i.path}>{shortPath(i.path)}{#if notes(i)}<small>{notes(i)}</small>{/if}</span><span class="num muted">{bytes(i.size)}</span></li>{/each}
            {#if p.items.length > 200}<li class="muted">+{count(p.items.length - 200)}</li>{/if}
          </ul>
        {/if}
        {#if p.blocked.length}
          <p class="sub muted">{t('plan_blocked', { n: count(p.blocked.length) })}</p>
          <ul class="paths">{#each p.blocked.slice(0, 100) as b (b.path)}<li><span class="cut" title={b.path}>{shortPath(b.path)}</span><span class="muted">{refusal(b.reason)}</span></li>{/each}</ul>
        {/if}
        <div class="stackd">
          {#if p.items.length}
            <button class="btn main big" {@attach bait} onclick={yes} disabled={leaving || !!app.progress}>{t(synced.length === p.items.length ? 'plan_cloud_yes' : 'plan_yes')}</button>
          {/if}
          <button class="btn quiet big" onclick={() => (listed ? closePlan() : close())} disabled={leaving || !!app.progress}>{listed ? t('m_back') : t('cancel')}</button>
        </div>
      {:else if step === 'haul' && app.plan}
        <Haul items={app.plan.items} total={app.plan.total} done={app.outcome ? app.plan.items.length : app.progress?.[0] ?? 0} moved={app.outcome?.bytes ?? app.progress?.[1] ?? 0} />
      {:else if app.outcome}
        {const o = $derived(app.outcome)}
        <div class="center">
          <div class="belly"><Mascot mood={o.bytes ? 'spitting' : undefined} line={o.bytes ? t('done_quip') : undefined} /></div>
          {#if o.count}
            <p class="figure freed num">−<CountUp from={0} value={o.bytes} /></p>
            <p>{t('done_flush')}</p>
            {#if worthLine(o.bytes)}<p class="muted">{worthLine(o.bytes)}</p>{/if}
          {:else}
            <h1>{t('done_nothing')}</h1>
          {/if}
        </div>
        {#if o.failed.length}
          <div class="stayed" role="note">
            <b>{t('done_failed', { a: bytes(stayed.size) })}</b>
            {#each stayed.why as w (w.text)}<p><span>{w.text}</span><span class="num muted">{t('places', { n: count(w.n) })}, {bytes(w.size)}</span></p>{/each}
            <div class="row">
              {#if stayed.ids.length && !app.leaving}<button class="btn" disabled={undoing} onclick={() => openPlan(stayed.ids)}>{t('try_again')}</button>{/if}
              <button class="btn quiet" aria-expanded={showFailed} onclick={() => (showFailed = !showFailed)}>{t('show_list')}</button>
            </div>
          </div>
        {/if}
        {#if showFailed}
          <div transition:expand>
            <ul class="paths">{#each stayed.all as f (f.path)}<li><span class="cut" title={f.path}>{shortPath(f.path)}<small>{f.why}</small></span><span class="num muted">{bytes(f.size)}</span></li>{/each}</ul>
          </div>
        {/if}
        <div class="stackd">
          {#if o.count}
            <button class="btn main big" onclick={() => { close(); app.emptying = true; go('toilet'); }} disabled={undoing}>{t('done_empty')}</button>
            <div class="pair">
              {#if o.undo != null}<button class="btn big" onclick={back} disabled={undoing}>{t('undo')}</button>{/if}
              <button class="btn big" onclick={close} disabled={undoing}>{t('done_later')}</button>
            </div>
          {:else}
            <button class="btn main big" onclick={close}>{t('ok')}</button>
          {/if}
        </div>
      {:else if app.restored}
        {const r = $derived(app.restored)}
        <div class="center">
          <div class="belly"><Mascot mood={r.count ? 'swallowing' : undefined} line={r.count ? t(relieved ? 'undone_relief' : 'undone_quip') : undefined} /></div>
          <h1>{!r.count ? t('undone_none') : r.failed.length ? t('undone_some', { n: count(r.count) }) : t('undone')}</h1>
          {#if r.count}<p class="muted num">+{bytes(r.bytes)}</p>{/if}
          {#if r.failed.length}<p class="muted">{t('undone_failed', { n: count(r.failed.length) })}</p>{/if}
        </div>
        {#if r.failed.length}
          <ul class="paths">{#each r.failed as f (f.path)}<li><span class="cut" title={f.path}>{shortPath(f.path)}</span><span class="muted">{failure(f.error)}</span></li>{/each}</ul>
        {/if}
        <div class="stackd"><button class="btn main big" onclick={close}>{t('ok')}</button></div>
      {/if}
    </div>
  {/key}
</Modal>

<Modal open={!!app.moving} label={t('mv_button')} onclose={() => { if (!app.moving?.running) app.moving = null; }}>
  {#if app.moving}<MoveAway it={app.moving} onclose={() => (app.moving = null)} />{/if}
</Modal>

<style>
  .center { text-align: center; display: grid; gap: 6px; justify-items: center; }
  .stackd { display: grid; gap: 8px; margin-top: 24px; }
  .pair { display: flex; gap: 8px; }
  .pair .btn { flex: 1; }
  .dots { margin: 18px 0 22px; }
  .paths small { display: block; font-size: var(--small); color: var(--accent-text); }
  .big { padding: 11px; font-size: var(--lead); }
  .paths { list-style: none; margin: 16px 0 0; padding: 4px 14px; border-radius: 12px; background: var(--fill); max-height: clamp(76px, 100vh - 520px, 200px); overflow: auto; font-size: var(--note); }
  .paths li { display: flex; justify-content: space-between; gap: 16px; padding: 6px 0; }
  .paths li > :last-child { flex: none; }
  .sub { margin-top: 16px; font-size: var(--note); }
  .sub + .paths { margin-top: 6px; }
  .belly { width: 180px; }
  h1 .figure { display: block; }
  .note { max-width: 40ch; }
  .alert { display: flex; gap: 12px; align-items: flex-start; text-align: left; margin-top: 14px; padding: 13px 16px; border-radius: 14px; background: var(--fill); font-size: var(--note); }
  .alert b { font-weight: 600; color: var(--bad-text); }
  .alert svg { width: 24px; flex: none; fill: none; stroke: var(--bad-text); stroke-width: 1.6; stroke-linejoin: round; }
  .stayed { margin-top: 18px; padding: 14px 16px; border-radius: 14px; background: var(--fill); font-size: var(--note); }
  .stayed b { font-size: var(--lead); font-weight: 600; }
  .stayed p { display: flex; justify-content: space-between; gap: 16px; margin-top: 4px; }
  .stayed p > :last-child { flex: none; }
  .stayed .row { margin-top: 10px; }
  .stayed .btn:not(.quiet) { background: var(--sheet); }
  .freed { color: var(--good-text); margin-top: 8px; }
</style>
