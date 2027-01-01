<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import { cubicInOut } from 'svelte/easing';
  import { prefersReducedMotion, Tween } from 'svelte/motion';
  import Page from '../lib/Page.svelte';
  import Segmented from '../lib/Segmented.svelte';
  import ToiletBowl from '../lib/ToiletBowl.svelte';
  import { api, type Away, type Erased, type Undoable } from '../lib/api';
  import { bytes, count, dateTime, shortPath } from '../lib/format';
  import { failure, t, worthLine } from '../lib/i18n';
  import { expand } from '../lib/motion';
  import { checkDisk, flushed } from '../lib/progress';
  import { bait } from '../lib/whims.svelte';
  import { app, attempt, complain, undo } from '../lib/state.svelte';

  let size = $state<number | null | undefined>();
  let asking = $state(false);
  let busy = $state(false);
  let basin = $state<ReturnType<typeof ToiletBowl>>();
  /** True while the flush animation is running. */
  let going = $state(false);
  /** The flush has finished, but the trash is not empty. */
  let drained = $state(false);
  const counter = new Tween(0, { easing: cubicInOut });
  let past = $state.raw<Undoable[]>([]);
  let open = $state(false);
  /** Items moved to another disk. */
  let away = $state.raw<Away[]>([]);

  const ours = $derived(past.reduce((s, u) => s + u.bytes, 0));
  /** The trash also holds items that this app did not put there. */
  let mixed = $state(false);
  let scope = $state<'all' | 'ours'>('all');
  let erased = $state.raw<Erased | null>(null);
  async function ask(first: 'all' | 'ours' = 'all') {
    mixed = !!ours && ((await attempt(api.toiletMixed())) ?? true);
    scope = first;
    erased = result = null;
    asking = true;
  }
  /** Cleanups that can be undone and moved items, newest first. */
  const log = $derived([...past.map((u) => ({ ts: u.ts, u, a: null, i: 0 })), ...away.map((a, i) => ({ ts: a.ts, u: null, a, i }))].sort((x, y) => y.ts - x.ts));
  async function recount() {
    const d = await attempt(api.disks());
    if (d && app.boot) app.boot.disks = d;
    if (app.overview?.disk) app.overview.disk = d?.find((x) => x.mount === app.overview!.disk!.mount) ?? app.overview.disk;
    checkDisk();
  }
  const load = async () => {
    [size, past, away] = await Promise.all([attempt(api.toiletSize()), attempt(api.undoList()).then((u) => u ?? []), attempt(api.movedList()).then((m) => m ?? [])]);
  };
  $effect(() => {
    void app.rev;
    load();
  });

  // After a cleanup, the narrower choice is preselected.
  $effect(() => {
    if (!app.emptying || size === undefined) return;
    app.emptying = false;
    if (size !== 0) untrack(() => ask('ours'));
  });

  // Belly moves next to the bowl while the confirmation is shown.
  let place = $state<HTMLElement>();
  $effect(() => {
    if (!asking || !place) return;
    const here = place;
    app.place = here;
    return () => {
      if (app.place === here) app.place = null;
      app.part = null;
    };
  });
  $effect(() => { if (asking) app.part = busy ? 'glad' : 'asking'; });
  onDestroy(() => {
    app.pool = null;
    app.emptying = false;
  });

  const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
  /** Seconds since the lever was pulled. */
  let spent = $state(0);
  /** The system is still erasing. The number shows what is left. */
  let erasing = $state(false);
  /** Result of the last flush. */
  let result = $state.raw<{ gone: number; left: number } | null>(null);
  /** Awaits `work` and shows how much is left meanwhile. Also resolves once the trash reads empty, because Finder can be slow to reply. */
  async function follow(work: Promise<void>) {
    let over = false;
    const start = performance.now();
    const clock = setInterval(() => (spent = Math.round((performance.now() - start) / 1000)), 1000);
    const told = work.finally(() => (over = true));
    const seen = (async () => {
      let pause = 500;
      while (!over) {
        await wait(pause);
        if (over || !size) continue;
        const asked = performance.now();
        const left = await api.toiletSize().catch(() => null);
        if (left === 0) return;
        if (!over && left !== null) counter.set(Math.min(left, counter.target), { duration: 500 });
        // Measuring a large trash takes time itself. It must not slow down the erasing.
        pause = Math.max(800, (performance.now() - asked) * 4);
      }
      return told;
    })();
    try {
      await Promise.race([told, seen]);
    } finally {
      clearInterval(clock);
    }
  }
  async function flush() {
    busy = true;
    // The lever moves at once and the water swirls for as long as the system needs.
    // The drain opens only when the trash is empty. Otherwise the water calms down again.
    const show = !prefersReducedMotion.current;
    const bowl = basin!;
    const part = mixed && scope === 'ours';
    const full = size ?? 0;
    result = null;
    spent = 0;
    erasing = true;
    counter.set(full, { duration: 0 });
    // `erased` stays null if the trash reads empty before the reply arrives.
    const answer = follow(part ? api.eraseOurs(past.map((u) => u.ts), () => {}).then((r) => { erased = r; }) : api.toiletFlush());
    answer.catch(() => {});
    if (show) {
      bowl.flush();
      going = true;
      await wait(380);
      if (bowl.swims() && place) app.pool = { target: bowl.target, enter: bowl.enter, where: bowl.where };
      asking = false;
    }
    try {
      await answer;
      erasing = false;
      if (part && erased?.count === 0) {
        app.pool = null;
        bowl.stop();
        bowl.leave();
      } else if (show) {
        bowl.drain();
        await wait(bowl.turned());
        counter.set(part ? Math.max(0, (size ?? 0) - (erased?.bytes ?? size ?? 0)) : 0, { duration: 2600 });
        await wait(3900);
        // Prevents new blocks from appearing before the system has recounted.
        if (part) drained = true;
        else if (size) size = 0;
      }
      if (!part || erased?.count !== 0) flushed();
      await recount();
    } catch (e) {
      // Brings the mascot back out of the water before showing the error.
      app.pool = null;
      bowl.stop();
      bowl.leave();
      complain(e);
      erasing = false;
      await load();
      going = busy = asking = drained = false;
      return;
    }
    await load();
    if (!part && size !== null) result = { gone: Math.max(0, full - (size ?? 0)), left: size ?? 0 };
    going = busy = asking = drained = false;
  }
  const level = $derived((going && !counter.current) || !size ? 0.3 : Math.min(1, 0.4 + size / 40e9));
</script>

<Page view="toilet">
  <div class="body">
    <div class="bowl"><ToiletBowl bind:this={basin} {level} full={!!size && !drained} /><div class="place" bind:this={place}></div></div>
    <div class="text">
      {#if size === null}
        <h2>{t(erasing ? 'flush_works' : 'toilet_unknown')}</h2>
        <p class="muted">{t('toilet_unknown_sub')}</p>
      {:else if size !== undefined}
        <p class="figure num">{size ? bytes(going || erasing ? counter.current : size) : ''}</p>
        <h2>{erasing ? t('flush_left') : size ? t('toilet_has', { a: '' }).trim() : t('toilet_empty')}</h2>
      {/if}
      {#if erasing && spent >= 5}<p class="muted" transition:expand>{t('flush_wait', { n: count(spent) })}</p>{/if}
      {#if result && !going}
        <p transition:expand>{#if result.gone}{t('flush_done', { a: bytes(result.gone) })}{#if worthLine(result.gone)}<span class="muted rest">{worthLine(result.gone)}</span>{/if}{/if}{#if result.left > 1e6}<span class="muted rest">{t('flush_rest', { a: bytes(result.left) })}</span>{/if}</p>
      {/if}
      {#if asking}
        <div transition:expand>
          {#if mixed}<div class="scope"><Segmented bind:value={scope} label={t('flush')} options={[['all', t('flush_all')], ['ours', t('flush_ours')]]} /></div>{/if}
          <p class="ask">{mixed && scope === 'ours' ? t('ours_ask', { a: bytes(ours) }) : t(mixed || !ours ? 'flush_ask' : 'flush_ask_own')}</p>
          <div class="row">
            <button class="btn" onclick={() => (asking = false)} disabled={busy}>{t('cancel')}</button>
            <button class="btn danger" {@attach bait} onclick={flush} disabled={busy}>{t('flush_yes')}</button>
          </div>
        </div>
      {:else}
        <div class="row" transition:expand>
          <button class="btn main" onclick={() => ask()} disabled={size === 0 || going}>{t('flush')}</button>
          <button class="btn" onclick={() => attempt(api.toiletOpen())}>{t('toilet_look')}</button>
        </div>
        {#if erased && !going}
          <div class="past" transition:expand>
            {#if erased.count}<p>{t('ours_done', { a: bytes(erased.bytes) })}{#if worthLine(erased.bytes)}<span class="muted rest">{worthLine(erased.bytes)}</span>{/if}</p>{/if}
            {#if erased.failed.length}
              <p class="muted">{t('ours_left', { n: count(erased.failed.length) })}</p>
              <ul>{#each erased.failed.slice(0, 50) as f (f.path)}<li><span class="grow cut" title={f.path}>{shortPath(f.path)}<small class="muted">{failure(f.error)}</small></span></li>{/each}</ul>
            {/if}
          </div>
        {/if}
        {#if log.length && !going}
          <div class="past" transition:expand>
            <button class="btn quiet back num" aria-expanded={open} onclick={() => (open = !open)}>{t('log', { n: count(log.length) })}</button>
            {#if open}
              <ul transition:expand>
                {#each log as { u, a, i, ts } (a ? a.path + ts : ts)}
                  {#if u}
                    <li transition:expand><span class="grow num">{dateTime(ts)}<small class="muted">{t('log_trash', { n: count(u.count) })}</small></span><span class="num muted">{bytes(u.bytes)}</span><button class="btn" onclick={() => undo(ts)}>{t('undo')}</button></li>
                  {:else if a}
                    <li class={{ off: !a.online }} transition:expand><span class="grow cut" title={a.path}>{a.path.split(/[\\/]/).at(-1)}<small class="muted">{t(a.online ? 'log_moved' : 'away_off', { d: a.disk })}</small></span><span class="num muted">{bytes(a.size)}</span><button class="btn" disabled={!a.online} onclick={() => attempt(api.revealMoved(i))}>{t('away_show')}</button></li>
                  {/if}
                {/each}
              </ul>
            {/if}
          </div>
        {/if}
      {/if}
      {#if app.boot!.saved.cleaned}<p class="muted num">{t('spat_total', { a: bytes(app.boot!.saved.cleaned) })}</p>{/if}
    </div>
  </div>
</Page>

<style>
  .body { flex: 1; display: flex; align-items: center; justify-content: center; gap: 48px; padding-bottom: 60px; }
  .bowl { width: clamp(220px, 25vw, 290px); flex: none; position: relative; }
  /* On the floor beside the bowl. */
  .place { position: absolute; left: 57%; bottom: -8%; width: 43%; aspect-ratio: 1260 / 1180; pointer-events: none; }
  .text { flex: 0 1 360px; min-width: 0; display: grid; gap: 12px; justify-items: start; }
  .back { margin: -5px 0 -5px -16px; }
  .past { width: 100%; }
  .past ul { list-style: none; margin: 6px 0 0; padding: 0; max-height: 190px; overflow: auto; }
  .past li { display: flex; align-items: center; gap: 14px; padding: 6px 0; font-size: var(--note); }
  .past li + li { border-top: 1px solid var(--line); }
  .past li .btn { font-size: var(--note); padding: 4px 13px; }
  .past small { display: block; }
  .rest { display: block; }
  .off { opacity: 0.55; }
  .scope { margin-bottom: 14px; }
  .ask { margin-bottom: 14px; }
  .figure:empty { display: none; }
</style>
