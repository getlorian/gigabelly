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
  /** The safe items in everyday terms. */
  const parts = $derived((['junk', 'dev'] as const).flatMap((key) => {
    const of = (room.data?.picked ?? []).filter((s) => s.menu === key);
    const ids = of.flatMap((s) => s.items);
    return ids.length ? [{ key, ids, n: ids.filter((i) => room.on.has(i)).length, size: of.reduce((a, s) => a + s.size, 0) }] : [];
  }));
  const safe = $derived(new Set((room.data?.picked ?? []).flatMap((s) => s.items)));
  const onlySafe = $derived(room.on.size > 0 && [...room.on].every((i) => safe.has(i)));
  const full = $derived(room.full || (!!room.data && !parts.length));
  const missing = $derived(all ? 0 : room.bytes - sum);
</script>

<h1>{room.data && !room.data.picked.length ? t('review_title') : t('room_ask', { a: room.data ? bytes(sum) : '…' })}</h1>
{#if room.data}
  {#if onlySafe}<p class="muted" transition:expand>{t('promise')}</p>{/if}
  {#if !full}<ul class="parts" transition:expand>
    {#each parts as p (p.key)}
      <li>
        <label>
          <input type="checkbox" checked={p.n === p.ids.length} indeterminate={p.n > 0 && p.n < p.ids.length} onchange={(e) => set(p.ids, e.currentTarget.checked)} />
          <span class="grow"><b>{t(`room_${p.key}`)}</b><small class="muted">{t(`room_${p.key}_sub`)}</small></span>
          <span class="num muted">{bytes(p.size)}</span>
        </label>
      </li>
    {/each}
  </ul>{/if}
  {#if parts.length}<button class="btn quiet more" aria-expanded={full} onclick={() => (room.full = !full)}>{t('details')}<svg viewBox="0 0 12 12" class={{ open: full }} aria-hidden="true"><path d="M2.5 4.5 6 8l3.5-3.5" /></svg></button>{/if}
{:else}
  <div class="wait"><Dots /></div>
{/if}
{#if room.data && full}
  <div transition:expand>
    <div class="amount">
      <Segmented bind:value={() => amount, want} label={t('room_title')} options={[[0, t('room_all')], ...AMOUNTS.map((n): [number, string] => [n, `${n} GB`])]} />
    </div>
    {#if waiting > 1e8}
      <p class="tip" transition:expand>{t('room_trash', { a: bytes(waiting) })} <button class="link" onclick={() => { onclose(); go('toilet'); }}>{t('room_trash_go')}</button></p>
    {/if}
      <div class="list">
        {#each room.data.picked as s (s.rule)}<RuleRow {s} has={(id) => room.on.has(id)} {set} />{/each}
        {#if !all && room.data.size < room.bytes && room.data.yours.length}
          <p class="yours"><b>{t(room.data.picked.length ? 'room_short' : 'room_none')}</b><span class="muted">{t('room_yours')}</span></p>
          {#each room.data.yours as s (s.rule)}<RuleRow {s} has={(id) => room.on.has(id)} {set} />{/each}
        {:else if !lists.length}
          <p class="muted">{t('room_nothing')}</p>
        {/if}
      </div>
  </div>
{/if}
{#if stuck.length && (full || stuck.some((s) => s.tried))}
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
  .parts { list-style: none; margin: 18px 0 6px; padding: 0; }
  .parts li:not(:last-child) { box-shadow: inset 0 -1px 0 var(--line); }
  .parts label { display: flex; align-items: center; gap: 14px; padding: 13px 0; }
  .parts + .more { margin-top: 0; }
  .more { margin-top: 10px; display: flex; align-items: center; gap: 6px; margin-left: -16px; }
  .more svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; transition: transform 0.24s; }
  .more svg.open { transform: rotate(180deg); }
  .amount { margin-top: 12px; }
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
