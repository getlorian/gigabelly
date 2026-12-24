<script lang="ts">
  /** The cleanup sheet: choose (suggestions or app parts), confirm, done. */
  import { untrack } from 'svelte';
  import { prefersReducedMotion } from 'svelte/motion';
  import { SvelteSet } from 'svelte/reactivity';
  import type { Suggestion } from './api';
  import AppPick from './AppPick.svelte';
  import CountUp from './CountUp.svelte';
  import Dots from './Dots.svelte';
  import Mascot from './Mascot.svelte';
  import Modal from './Modal.svelte';
  import MoveAway from './MoveAway.svelte';
  import Pile from './Pile.svelte';
  import Room from './Room.svelte';
  import RuleRow from './RuleRow.svelte';
  import Uninstall from './Uninstall.svelte';
  import { bytes, count, shortPath } from './format';
  import { failure, refusal, t, tj } from './i18n';
  import { expand, numberMs, push } from './motion';
  import { bait } from './whims.svelte';
  import { app, closePlan, executePlan, go, openPlan, undo } from './state.svelte';

  const step = $derived(app.restored ? 'restored' : app.outcome ? 'done' : app.plan ? 'confirm' : app.planning ? 'checking' : app.leaving ? (app.leaving.parts[0]?.what === 'program' ? 'uninstall' : 'app') : app.room ? 'room' : 'review');
  /** Items whose removal also removes them from other devices through a sync service. */
  const synced = $derived(app.plan?.items.filter((i) => i.cloud) ?? []);
  const services = $derived([...new Set(synced.map((i) => i.cloud!))].join(', '));
  // Synced items sort first, then changed items.
  const rank = (i: { cloud: string | null; changed: boolean }) => (i.cloud ? 0 : i.changed ? 1 : 2);
  const order = { uninstall: -1, review: 0, room: 0, app: 0, checking: 1, confirm: 2, done: 3, restored: 4 };
  /** The confirmation was reached from a list and leads back to it. */
  const listed = $derived(!!app.review || !!app.leaving || !!app.room);
  let last = 0;
  let from = $state(1);
  $effect.pre(() => {
    from = order[step] >= last ? 1 : -1;
    last = order[step];
  });

  // Items the user unticked. Preserved when going back from the confirmation.
  const keep = new SvelteSet<number>();
  $effect(() => {
    if (!app.review) untrack(() => keep.clear());
  });
  const sizeOf = (s: Suggestion) => (s.items.every((i) => keep.has(i)) ? 0 : s.size - s.details.reduce((a, d) => a + (keep.has(d.id) ? d.size : 0), 0));
  const total = $derived((app.review ?? []).reduce((a, s) => a + sizeOf(s), 0));
  const set = (ids: number[], on: boolean) => ids.forEach((i) => (on ? keep.delete(i) : keep.add(i)));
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
  /** Plays the icon exit first. The actual move is often too fast to see. */
  async function yes() {
    if (leaving) return;
    leaving = true;
    await new Promise((r) => setTimeout(r, numberMs() * 0.9));
    await executePlan();
    leaving = false;
  }

  function close() {
    if (app.progress || undoing || leaving) return;
    app.review = app.leaving = app.room = null;
    showFailed = false;
    closePlan();
  }
</script>

<Modal open={!!app.review || !!app.leaving || !!app.room || !!app.plan || app.planning || !!app.restored} label={t('review_title')} onclose={close}>
  {#key step}
    <div in:push={{ x: from }}>
      {#if step === 'review'}
        <h1>{t('review_title')}</h1>
        <p class="muted">{t('review_note')}</p>
        <div class="list">
          {#each app.review ?? [] as s (s.rule)}<RuleRow {s} has={(id) => !keep.has(id)} {set} />{/each}
        </div>
        <div class="end">
          <span class="num grow muted">{t('review_sum', { a: bytes(total) })}</span>
          <button class="btn" onclick={close}>{t('cancel')}</button>
          <button class="btn main" disabled={!total} onclick={() => openPlan((app.review ?? []).flatMap((s) => s.items).filter((i) => !keep.has(i)))}>{t('review_next')}</button>
        </div>
      {:else if step === 'room' && app.room}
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
            {#if synced.length}
              <div class="cloud" role="note">
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 18.5a4.5 4.5 0 0 1-.6-8.96 6 6 0 0 1 11.5 1.5A3.75 3.75 0 0 1 17.5 18.5Z" /></svg>
                <div><b>{t('plan_cloud')}</b><p>{p.items.length === 1 ? t('plan_cloud_one', { s: services }) : t('plan_cloud_sub', { n: count(synced.length), s: services })}</p></div>
              </div>
            {/if}
          {:else}<h1>{t('plan_none')}</h1>{/if}
        </div>
        {#if p.items.length && (!(app.review || app.room) || synced.length || p.items.some((i) => i.changed))}
          <ul class="paths">
            {#each [...p.items].sort((a, b) => rank(a) - rank(b)).slice(0, 200) as i (i.path)}<li><span class="cut" title={i.path}>{shortPath(i.path)}{#if i.cloud || i.changed}<small>{[i.cloud, i.changed && t('plan_changed')].filter(Boolean).join(', ')}</small>{/if}</span><span class="num muted">{bytes(i.size)}</span></li>{/each}
            {#if p.items.length > 200}<li class="muted">+{count(p.items.length - 200)}</li>{/if}
          </ul>
        {/if}
        {#if p.blocked.length}
          <p class="sub muted">{t('plan_blocked', { n: count(p.blocked.length) })}</p>
          <ul class="paths">{#each p.blocked.slice(0, 100) as b (b.path)}<li><span class="cut" title={b.path}>{shortPath(b.path)}</span><span class="muted">{refusal(b.reason)}</span></li>{/each}</ul>
        {/if}
        <div class="stackd">
          {#if p.items.length}
            <button class="btn main big" {@attach bait} onclick={yes} disabled={leaving || !!app.progress}>{app.progress?.[1] ? t('working', { n: app.progress[0], m: p.items.length }) : t(synced.length === p.items.length ? 'plan_cloud_yes' : 'plan_yes')}</button>
          {/if}
          <button class="btn quiet big" onclick={() => (listed ? closePlan() : close())} disabled={leaving || !!app.progress}>{listed ? t('m_back') : t('cancel')}</button>
        </div>
      {:else if app.outcome}
        {const o = $derived(app.outcome)}
        <div class="center">
          <div class="belly"><Mascot mood={o.bytes ? 'spitting' : undefined} line={o.bytes ? t('done_quip') : undefined} /></div>
          {#if o.count}
            <p class="figure freed num">−<CountUp from={0} value={o.bytes} /></p>
            <p class="muted">{t('done_flush')}</p>
          {:else}
            <h1>{t('done_nothing')}</h1>
          {/if}
          {#if o.failed.length}
            <button class="btn quiet" aria-expanded={showFailed} onclick={() => (showFailed = !showFailed)}>{t('done_failed', { n: count(o.failed.length) })}</button>
          {/if}
        </div>
        {#if showFailed}
          <div transition:expand>
            <ul class="paths">{#each o.failed as f (f.path)}<li><span class="cut" title={f.path}>{shortPath(f.path)}</span><span class="muted">{failure(f.error)}</span></li>{/each}</ul>
          </div>
        {/if}
        <div class="stackd">
          <button class="btn main big" onclick={close} disabled={undoing}>{t('ok')}</button>
          <div class="pair">
            {#if o.undo != null}<button class="btn big" onclick={back} disabled={undoing}>{t('undo')}</button>{/if}
            <button class="btn big" onclick={() => { close(); go('toilet'); }} disabled={undoing}>{tj('flush', 'flush_plain')}</button>
          </div>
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
  .list { margin: 18px -28px 0; padding: 0 28px; max-height: min(400px, 48vh); overflow: auto; }
  .end { display: flex; align-items: center; gap: 8px; padding-top: 20px; }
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
  .cloud { display: flex; gap: 12px; align-items: flex-start; text-align: left; margin-top: 14px; padding: 13px 16px; border-radius: 14px; background: var(--fill); font-size: var(--note); }
  .cloud b { font-weight: 600; color: var(--bad-text); }
  .cloud svg { width: 24px; flex: none; fill: none; stroke: var(--bad-text); stroke-width: 1.6; stroke-linejoin: round; }
  .freed { color: var(--good-text); margin-top: 8px; }
</style>
