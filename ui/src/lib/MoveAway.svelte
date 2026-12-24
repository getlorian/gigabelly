<script lang="ts">
  /** Moves the chosen items to another disk: pick the disk, confirm, copy, done. */
  import { onMount } from 'svelte';
  import Dots from './Dots.svelte';
  import FileIcon from './FileIcon.svelte';
  import { api, type Disk, type Job, type MoveDone, type MoveTick } from './api';
  import { bytes, count, diskName, shortPath } from './format';
  import { failure, refusal, t, tj } from './i18n';
  import { expand, rise } from './motion';
  import { checkGoals } from './progress';
  import { app, attempt, complain, moved, selection } from './state.svelte';

  let { it, onclose }: { it: { ids: number[]; size: number; running: boolean }; onclose: () => void } = $props();
  let disks = $state.raw<Disk[] | null>(null);
  let job = $state.raw<Job | null>(null);
  let checking = $state(false);
  let tick = $state.raw<MoveTick | null>(null);
  let done = $state.raw<MoveDone | null>(null);
  let stopping = $state(false);
  onMount(() => { attempt(api.moveTargets()).then((d) => (disks = d ?? [])); });

  async function choose(d: Disk) {
    checking = true;
    job = (await attempt(api.planMove(it.ids, app.overview?.scan ?? 0, d.mount))) ?? null;
    checking = false;
  }
  async function start() {
    it.running = true;
    try {
      done = await api.executeMove(job!.token, (x) => (tick = x));
      selection.clear();
      app.boot!.saved.cleaned += done.bytes;
      checkGoals();
      await moved();
    } catch (e) {
      complain(e);
      job = null;
    }
    it.running = stopping = false;
  }
  const part = $derived(job && tick ? Math.min(1, tick.done / Math.max(1, job.bytes * 2)) : 0);
  const cloud = $derived([...new Set(job?.items.map((i) => i.cloud).filter((c) => c !== null))].join(', '));
  const step = $derived(done ? 'done' : it.running ? 'run' : checking ? 'check' : job ? 'ask' : 'pick');
</script>

{#snippet list(rows: { path: string; note: string }[])}
  <ul class="paths">{#each rows.slice(0, 200) as r (r.path)}<li><span class="cut" title={r.path}>{shortPath(r.path)}</span><span class="muted num">{r.note}</span></li>{/each}</ul>
{/snippet}

{#key step}
  <div in:rise>
    {#if step === 'pick'}
      <h1>{t('mv_title', { a: bytes(it.size) })}</h1>
      <p class="muted">{t('mv_sub')}</p>
      {#if !disks}<div class="wait"><Dots /></div>
      {:else if disks.length}
        <ul class="group disks">
          {#each disks as d (d.mount)}
            <li><button onclick={() => choose(d)}><FileIcon kind="disk" /><span class="grow">{diskName(d)}</span><span class="muted num">{t('free', { a: bytes(d.free) })}</span></button></li>
          {/each}
        </ul>
      {:else}<p class="none">{t('mv_no_disk')}</p>{/if}
      <div class="stackd"><button class="btn quiet big" onclick={onclose}>{t('cancel')}</button></div>
    {:else if step === 'check'}
      <div class="center"><h1>{t('checking')}</h1><div class="wait"><Dots /></div></div>
    {:else if step === 'ask' && job}
      <div class="center">
        {#if job.items.length}
          <h1><span class="figure num">{bytes(job.size)}</span>{t('mv_ask', { d: diskName(job.disk) })}</h1>
          <p class="muted note">{t('mv_how')}</p>
        {:else}<h1>{t('mv_none')}</h1>{/if}
        {#if cloud}<p class="warn">{t('mv_cloud', { s: cloud })}</p>{/if}
        {#if job.items.length && !job.fits}<p class="warn">{t('mv_full', { a: bytes(job.bytes), b: bytes(job.disk.free) })}</p>{/if}
      </div>
      {#if job.items.length}{@render list(job.items.map((i) => ({ path: i.path, note: bytes(i.size) })))}{/if}
      {#if job.blocked.length}
        <p class="sub muted">{t('mv_blocked', { n: count(job.blocked.length) })}</p>
        {@render list(job.blocked.map((b) => ({ path: b.path, note: refusal(b.reason) })))}
      {/if}
      <div class="stackd">
        {#if job.items.length}<button class="btn main big" disabled={!job.fits} onclick={start}>{t('mv_yes')}</button>{/if}
        <button class="btn quiet big" onclick={() => (job = null)}>{t('m_back')}</button>
      </div>
    {:else if step === 'run' && job}
      <div class="center">
        <h1>{tj('mv_run', 'mv_run_plain')}</h1>
        <p class="muted cut name">{shortPath(job.items[tick?.item ?? 0]?.path ?? '')}</p>
      </div>
      <div class="track" role="progressbar" aria-valuenow={Math.round(part * 100)} aria-valuemin="0" aria-valuemax="100" aria-label={t('mv_run_plain')}><i style="transform:scaleX({part})"></i></div>
      <p class="muted center">{t('mv_keep_plugged')}</p>
      <div class="stackd"><button class="btn big" disabled={stopping} onclick={() => { stopping = true; api.cancel(); }}>{t('stop')}</button></div>
    {:else if done && job}
      <div class="center">
        <h1>{done.count ? t('mv_done', { a: bytes(done.bytes), d: diskName(job.disk) }) : t(done.stopped ? 'mv_stopped' : 'mv_failed')}</h1>
        <p class="muted note">{t(done.count ? 'mv_done_sub' : 'mv_safe')}</p>
      </div>
      {#if done.failed.length}
        <div transition:expand><p class="sub muted">{t('mv_blocked', { n: count(done.failed.length) })}</p>{@render list(done.failed.map((f) => ({ path: f.path, note: failure(f.error) })))}</div>
      {/if}
      <div class="stackd">
        <button class="btn main big" onclick={onclose}>{t('ok')}</button>
        {#if done.count}<button class="btn big" onclick={() => attempt(api.revealMoved(0))}>{t('mv_show')}</button>{/if}
      </div>
    {/if}
  </div>
{/key}

<style>
  .center { text-align: center; display: grid; gap: 6px; justify-items: center; }
  h1 .figure { display: block; }
  .note { max-width: 42ch; text-wrap: pretty; }
  .disks { margin-top: 18px; }
  .disks button { width: 100%; display: flex; align-items: center; gap: 12px; border: 0; background: none; text-align: left; padding: 11px 16px 11px 12px; transition: background 0.15s; }
  .disks button:hover { background: var(--hover); }
  .disks li:not(:last-child) { box-shadow: inset 0 -1px 0 var(--line); }
  .none { margin-top: 18px; padding: 13px 16px; border-radius: 14px; background: var(--fill); font-size: var(--note); }
  .warn { margin-top: 10px; padding: 12px 16px; border-radius: 14px; background: var(--fill); color: var(--bad-text); font-size: var(--note); }
  .wait { padding: 30px 0; display: grid; place-items: center; }
  .stackd { display: grid; gap: 8px; margin-top: 22px; }
  .big { padding: 11px; font-size: var(--lead); }
  .sub { margin-top: 16px; font-size: var(--note); }
  .paths { list-style: none; margin: 14px 0 0; padding: 4px 14px; border-radius: 12px; background: var(--fill); max-height: 170px; overflow: auto; font-size: var(--note); }
  .paths li { display: flex; justify-content: space-between; gap: 16px; padding: 6px 0; }
  .paths li > :last-child { flex: none; max-width: 60%; }
  .name { max-width: 100%; }
  .track { height: 10px; margin: 22px 0 12px; border-radius: 9px; background: var(--fill); overflow: hidden; }
  .track i { display: block; height: 100%; border-radius: 9px; background: var(--orange); transform-origin: 0 50%; transition: transform 0.2s linear; }
</style>
