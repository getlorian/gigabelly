<script lang="ts">
  /** The cleanup list: everything that can go, or just enough for a given amount. */
  import { onMount } from 'svelte';
  import Dots from './Dots.svelte';
  import RuleRow from './RuleRow.svelte';
  import Segmented from './Segmented.svelte';
  import { api, type Suggestion } from './api';
  import { bytes, shortPath } from './format';
  import { failure, t } from './i18n';
  import { expand } from './motion';
  import { ALL, app, attempt, gigabyte, go, noteDeveloper, openPlan, trashSize, type RoomState } from './state.svelte';

  let { room, onclose }: { room: RoomState; onclose: () => void } = $props();
  const AMOUNTS = [5, 10, 20, 50];
  const all = $derived(room.bytes === ALL);
  /** In gigabytes, 0 for everything. */
  const amount = $derived(all ? 0 : Math.round(room.bytes / gigabyte()));
  /** What still takes up space in the trash. */
  let waiting = $state(0);
  let asked = 0;

  async function ask() {
    const mine = ++asked;
    const bytes = room.bytes;
    const data = await attempt(api.makeRoom(bytes));
    if (mine !== asked || !data) return;
    room.on.clear();
    data.picked.forEach((s) => s.items.forEach((i) => room.on.add(i)));
    room.data = data;
    noteDeveloper([...data.picked, ...data.yours]);
  }
  function want(gb: number) {
    room.bytes = gb ? gb * gigabyte() : ALL;
    ask();
  }
  onMount(() => {
    if (!room.data) ask();
    trashSize().then((n) => (waiting = n));
  });

  const lists = $derived(room.data ? [...room.data.picked, ...room.data.yours] : []);
  const stuck = $derived((room.data?.stuck ?? []).filter((s) => s.size > 1e6));
  const sizeOf = (s: Suggestion) => {
    const listed = s.details.reduce((a, d) => a + (room.on.has(d.id) ? d.size : 0), 0);
    // Items beyond the listed details have no own size here and are only chosen together.
    const rest = s.items.slice(s.details.length).some((i) => room.on.has(i));
    return listed + (rest ? s.size - s.details.reduce((a, d) => a + d.size, 0) : 0);
  };
  const sum = $derived(lists.reduce((a, s) => a + sizeOf(s), 0));
  const set = (ids: number[], on: boolean) => ids.forEach((i) => (on ? room.on.add(i) : room.on.delete(i)));
  const missing = $derived(all ? 0 : room.bytes - sum);
</script>

<h1>{t('review_title')}</h1>
<p class="muted">{t('review_note')}</p>
<div class="amount">
  <Segmented bind:value={() => amount, want} label={t('room_title')} options={[[0, t('room_all')], ...AMOUNTS.map((n): [number, string] => [n, `${n} GB`])]} />
</div>

{#if waiting > 1e8}
  <p class="tip" transition:expand>{t('room_trash', { a: bytes(waiting) })} <button class="link" onclick={() => { onclose(); go('toilet'); }}>{t('room_trash_go')}</button></p>
{/if}

{#if !room.data}
  <div class="wait"><Dots /></div>
{:else}
  <div class="list" transition:expand>
    {#each room.data.picked as s (s.rule)}<RuleRow {s} has={(id) => room.on.has(id)} {set} />{/each}
    {#if !all && room.data.size < room.bytes && room.data.yours.length}
      <p class="yours"><b>{t(room.data.picked.length ? 'room_short' : 'room_none')}</b><span class="muted">{t('room_yours')}</span></p>
      {#each room.data.yours as s (s.rule)}<RuleRow {s} has={(id) => room.on.has(id)} {set} />{/each}
    {:else if !lists.length}
      <p class="muted">{t('room_nothing')}</p>
    {/if}
  </div>
{/if}
{#if stuck.length}
  <details class="stuck" open={stuck.some((s) => s.tried)} transition:expand>
    <summary>{t('stuck', { a: bytes(stuck.reduce((a, s) => a + s.size, 0)) })}</summary>
    <p class="muted">{t('stuck_sub')}</p>
    <ul>{#each stuck as s (s.id)}<li><span class="cut" title={s.path}>{shortPath(s.path)}<small class="muted">{failure(s.error)}</small></span><span class="num muted">{bytes(s.size)}</span></li>{/each}</ul>
    <button class="btn" disabled={app.planning} onclick={() => openPlan(stuck.map((s) => s.id))}>{t('try_again')}</button>
  </details>
{/if}
<div class="end">
  <span class="num grow muted">{t('review_sum', { a: bytes(sum) })}{#if missing > 5e7 && room.data}<small>{t('room_missing', { a: bytes(missing) })}</small>{/if}</span>
  <button class="btn" onclick={onclose}>{t('cancel')}</button>
  <button class="btn main" disabled={!sum || app.planning} onclick={() => openPlan([...room.on])}>{t('review_next')}</button>
</div>

<style>
  h1 + p { margin-top: 4px; }
  .amount { margin-top: 18px; }
  .tip { margin-top: 16px; padding: 11px 14px; border-radius: 12px; background: var(--fill); font-size: var(--note); }
  .link { border: 0; background: none; padding: 0; color: var(--accent-text); font-size: inherit; }
  .link:hover { text-decoration: underline; }
  .wait { padding: 40px 0; display: grid; place-items: center; }
  .list { margin: 14px -28px 0; padding: 0 28px; max-height: min(340px, 40vh); overflow: auto; }
  .stuck { margin-top: 14px; padding: 11px 14px; border-radius: 12px; background: var(--fill); font-size: var(--note); }
  .stuck .btn { background: var(--sheet); }
  .stuck summary { cursor: pointer; font-weight: 600; }
  .stuck ul { list-style: none; margin: 6px 0 10px; padding: 0; max-height: 130px; overflow: auto; }
  .stuck li { display: flex; justify-content: space-between; gap: 16px; padding: 4px 0; }
  .stuck li > :last-child { flex: none; }
  .yours { display: grid; gap: 2px; margin: 18px 0 4px; font-size: var(--note); }
  .yours b { font-weight: 600; font-size: var(--body, inherit); }
  .end { display: flex; align-items: center; gap: 8px; padding-top: 20px; }
  small { display: block; font-size: var(--small); }
</style>
