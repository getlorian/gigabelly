<script lang="ts">
  import { onDestroy } from 'svelte';
  import { cubicInOut } from 'svelte/easing';
  import { prefersReducedMotion, Tween } from 'svelte/motion';
  import Page from '../lib/Page.svelte';
  import ToiletBowl from '../lib/ToiletBowl.svelte';
  import { api, type Away, type Erased, type Undoable } from '../lib/api';
  import { bytes, count, dateTime, shortPath } from '../lib/format';
  import { failure, t, tj } from '../lib/i18n';
  import { expand } from '../lib/motion';
  import { bait } from '../lib/whims.svelte';
  import { app, attempt, complain, undo, unlock } from '../lib/state.svelte';

  let size = $state<number | null | undefined>();
  let asking = $state<false | 'all' | 'ours'>(false);
  let busy = $state(false);
  let basin = $state<ReturnType<typeof ToiletBowl>>();
  /** True while the flush animation is running. */
  let going = $state(false);
  const counter = new Tween(0, { easing: cubicInOut });
  let past = $state.raw<Undoable[]>([]);
  const last = $derived(past[0]);
  let older = $state(false);
  /** Things that are on another disk now. */
  let away = $state.raw<Away[]>([]);
  let far = $state(false);

  const ours = $derived(past.reduce((s, u) => s + u.bytes, 0));
  let erasing = $state<number | null>(null);
  let erased = $state.raw<Erased | null>(null);
  async function eraseOurs() {
    busy = true;
    erasing = 0;
    erased = (await attempt(api.eraseOurs(past.map((u) => u.ts), (n) => (erasing = n)))) ?? null;
    await recount();
    asking = busy = false;
    erasing = null;
    await load();
  }
  async function recount() {
    const d = await attempt(api.disks());
    if (d && app.boot) app.boot.disks = d;
    if (app.overview?.disk) app.overview.disk = d?.find((x) => x.mount === app.overview!.disk!.mount) ?? app.overview.disk;
  }
  const load = async () => {
    [size, past, away] = await Promise.all([attempt(api.toiletSize()), attempt(api.undoList()).then((u) => u ?? []), attempt(api.movedList()).then((m) => m ?? [])]);
  };
  $effect(() => {
    void app.rev;
    load();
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
  onDestroy(() => (app.pool = null));

  const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
  /** Finder can be slow to reply. Also resolves as soon as the trash reads empty. */
  async function emptied() {
    let over = false;
    const told = api.toiletFlush().finally(() => (over = true));
    const seen = (async () => {
      while (!over) {
        await wait(400);
        if (!over && size && (await api.toiletSize().catch(() => null)) === 0) return;
      }
      return told;
    })();
    await Promise.race([told, seen]);
  }
  async function flush() {
    busy = true;
    erased = null;
    // The lever moves at once and the water swirls for as long as the system needs.
    // The drain opens only when the trash is empty. Otherwise the water calms down again.
    const show = !prefersReducedMotion.current;
    const bowl = basin!;
    const answer = emptied();
    answer.catch(() => {});
    if (show) {
      bowl.flush();
      going = true;
      counter.set(size ?? 0, { duration: 0 });
      await wait(380);
      if (bowl.swims() && place) app.pool = { target: bowl.target, enter: bowl.enter, where: bowl.where };
      asking = false;
    }
    try {
      await answer;
      if (show) {
        bowl.drain();
        await wait(bowl.turned());
        counter.set(0, { duration: 2600 });
        await wait(3900);
        // Prevents new blocks from appearing before the system has recounted.
        if (size) size = 0;
      }
      unlock('flush');
      await recount();
    } catch (e) {
      // Brings the mascot back out of the water before showing the error.
      app.pool = null;
      bowl.stop();
      bowl.leave();
      complain(e);
    }
    going = busy = asking = false;
    load();
  }
  const level = $derived((going && !counter.current) || !size ? 0.3 : Math.min(1, 0.4 + size / 40e9));
</script>

<Page view="toilet">
  <div class="body">
    <div class="bowl"><ToiletBowl bind:this={basin} {level} full={!!size} /><div class="place" bind:this={place}></div></div>
    <div class="text">
      {#if size === null}
        <h2>{t('toilet_unknown')}</h2>
        <p class="muted">{t('toilet_unknown_sub')}</p>
      {:else if size !== undefined}
        <p class="figure num">{size ? bytes(going ? counter.current : size) : ''}</p>
        <h2>{size ? t('toilet_has', { a: '' }).trim() : t('toilet_empty')}</h2>
      {/if}
      {#if asking === 'ours'}
        <div transition:expand>
          <p class="ask">{t('ours_ask', { a: bytes(ours) })}</p>
          <div class="row">
            <button class="btn" onclick={() => (asking = false)} disabled={busy}>{t('cancel')}</button>
            <button class="btn danger" onclick={eraseOurs} disabled={busy}>{erasing ? t('working', { n: erasing, m: past.reduce((s, u) => s + u.count, 0) }) : t('flush_yes')}</button>
          </div>
        </div>
      {:else if asking}
        <div transition:expand>
          <p class="ask">{t('flush_ask')}</p>
          <div class="row">
            <button class="btn" onclick={() => (asking = false)} disabled={busy}>{t('cancel')}</button>
            <button class="btn danger" {@attach bait} onclick={flush} disabled={busy}>{t('flush_yes')}</button>
          </div>
        </div>
      {:else}
        <div class="row" transition:expand>
          <button class="btn main" onclick={() => (asking = 'all')} disabled={size === 0 || going}>{tj('flush', 'flush_plain')}</button>
          <button class="btn" onclick={() => attempt(api.toiletOpen())}>{t('toilet_look')}</button>
        </div>
        {#if ours && !going}<button class="btn quiet back num" transition:expand onclick={() => { erased = null; asking = 'ours'; }}>{t('ours', { a: bytes(ours) })}</button>{/if}
        {#if erased}
          <div class="past" transition:expand>
            {#if erased.count}<p>{t('ours_done', { a: bytes(erased.bytes) })}</p>{/if}
            {#if erased.failed.length}
              <p class="muted">{t('ours_left', { n: count(erased.failed.length) })}</p>
              <ul>{#each erased.failed.slice(0, 50) as f (f.path)}<li><span class="grow cut" title={f.path}>{shortPath(f.path)}<small class="muted">{failure(f.error)}</small></span></li>{/each}</ul>
            {/if}
          </div>
        {/if}
        {#if last && !going}<button class="btn quiet back num" transition:expand onclick={() => undo(last.ts)}>{t('undo_last', { a: bytes(last.bytes) })}</button>{/if}
        {#if past.length > 1 && !going}
          <div class="past" transition:expand>
            <button class="btn quiet back num" aria-expanded={older} onclick={() => (older = !older)}>{t('undo_more', { n: count(past.length - 1) })}</button>
            {#if older}
              <ul transition:expand>
                {#each past.slice(1) as u (u.ts)}
                  <li transition:expand><span class="grow num">{dateTime(u.ts)}</span><span class="num muted">{bytes(u.bytes)}</span><button class="btn" onclick={() => undo(u.ts)}>{t('undo')}</button></li>
                {/each}
              </ul>
            {/if}
          </div>
        {/if}
      {/if}
      {#if away.length && !asking && !going}
        <div class="past" transition:expand>
          <button class="btn quiet back num" aria-expanded={far} onclick={() => (far = !far)}>{t('away', { n: count(away.length) })}</button>
          {#if far}
            <ul transition:expand>
              {#each away as a, i (a.path)}
                <li class={{ off: !a.online }}><span class="grow cut" title={a.path}>{a.path.split(/[\\/]/).at(-1)}<small class="muted">{a.online ? a.disk : t('away_off', { d: a.disk })}</small></span><span class="num muted">{bytes(a.size)}</span><button class="btn" disabled={!a.online} onclick={() => attempt(api.revealMoved(i))}>{t('away_show')}</button></li>
              {/each}
            </ul>
          {/if}
        </div>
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
  .off { opacity: 0.55; }
  .ask { margin-bottom: 14px; }
  .figure:empty { display: none; }
</style>
