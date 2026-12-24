<script lang="ts">
  /** Asks how much space is needed and suggests what to remove for it. */
  import { onMount } from 'svelte';
  import Dots from './Dots.svelte';
  import RuleRow from './RuleRow.svelte';
  import Segmented from './Segmented.svelte';
  import { api, type Suggestion } from './api';
  import { bytes } from './format';
  import { t } from './i18n';
  import { expand } from './motion';
  import { app, attempt, gigabyte, go, mainDisk, openPlan, type RoomState } from './state.svelte';

  let { room, onclose }: { room: RoomState; onclose: () => void } = $props();
  const AMOUNTS = [5, 10, 20, 50, 100];
  let amount = $derived(Math.round(room.bytes / gigabyte()));
  /** What this app has moved to the trash and what still takes up space there. */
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
  }
  function want(gb: number) {
    if (!(gb > 0)) return;
    room.bytes = Math.min(gb, 100_000) * gigabyte();
    ask();
  }
  onMount(() => {
    if (!room.data) ask();
    attempt(api.undoList()).then((u) => (waiting = (u ?? []).reduce((s, x) => s + x.bytes, 0)));
  });

  const lists = $derived(room.data ? [...room.data.picked, ...room.data.yours] : []);
  const sizeOf = (s: Suggestion) => {
    const listed = s.details.reduce((a, d) => a + (room.on.has(d.id) ? d.size : 0), 0);
    // Items beyond the listed details have no own size here. They are chosen together.
    return s.items.length > s.details.length && s.items.every((i) => room.on.has(i)) ? s.size : listed;
  };
  const sum = $derived(lists.reduce((a, s) => a + sizeOf(s), 0));
  const set = (ids: number[], on: boolean) => ids.forEach((i) => (on ? room.on.add(i) : room.on.delete(i)));
  const missing = $derived(room.bytes - sum);
</script>

<h1>{t('room_title')}</h1>
{#if mainDisk()}<p class="muted">{t('room_sub', { a: bytes(mainDisk()!.free) })}</p>{/if}
<div class="amount">
  <Segmented bind:value={() => amount, want} label={t('room_title')} options={AMOUNTS.map((n) => [n, `${n}`])} />
  <label><input type="number" min="1" max="100000" value={amount} onchange={(e) => want(e.currentTarget.valueAsNumber)} aria-label={t('room_title')} /> GB</label>
</div>

{#if waiting > 1e8}
  <p class="tip" transition:expand>{t('room_trash', { a: bytes(waiting) })} <button class="link" onclick={() => { onclose(); go('toilet'); }}>{t('room_trash_go')}</button></p>
{/if}

{#if !room.data}
  <div class="wait"><Dots /></div>
{:else}
  <div class="list" transition:expand>
    {#each room.data.picked as s (s.rule)}<RuleRow {s} has={(id) => room.on.has(id)} {set} />{/each}
    {#if room.data.size < room.bytes && room.data.yours.length}
      <p class="yours"><b>{t(room.data.picked.length ? 'room_short' : 'room_none')}</b><span class="muted">{t('room_yours')}</span></p>
      {#each room.data.yours as s (s.rule)}<RuleRow {s} has={(id) => room.on.has(id)} {set} />{/each}
    {:else if !lists.length}
      <p class="muted">{t('room_nothing')}</p>
    {/if}
  </div>
{/if}
<div class="end">
  <span class="num grow muted">{t('review_sum', { a: bytes(sum) })}{#if missing > 5e7 && room.data}<small>{t('room_missing', { a: bytes(missing) })}</small>{/if}</span>
  <button class="btn" onclick={onclose}>{t('cancel')}</button>
  <button class="btn main" disabled={!sum || app.planning} onclick={() => openPlan([...room.on])}>{t('review_next')}</button>
</div>

<style>
  h1 + p { margin-top: 4px; }
  .amount { display: flex; align-items: center; gap: 14px; margin-top: 18px; }
  .amount input { width: 74px; border: 0; border-radius: 10px; padding: 5px 9px; background: var(--fill); color: var(--text); text-align: right; font: inherit; appearance: textfield; }
  .amount input::-webkit-inner-spin-button { display: none; }
  .tip { margin-top: 16px; padding: 11px 14px; border-radius: 12px; background: var(--fill); font-size: var(--note); }
  .link { border: 0; background: none; padding: 0; color: var(--accent-text); font-size: inherit; }
  .link:hover { text-decoration: underline; }
  .wait { padding: 40px 0; display: grid; place-items: center; }
  .list { margin: 14px -28px 0; padding: 0 28px; max-height: min(340px, 40vh); overflow: auto; }
  .yours { display: grid; gap: 2px; margin: 18px 0 4px; font-size: var(--note); }
  .yours b { font-weight: 600; font-size: var(--body, inherit); }
  .end { display: flex; align-items: center; gap: 8px; padding-top: 20px; }
  small { display: block; font-size: var(--small); }
</style>
