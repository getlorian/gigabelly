<script lang="ts">
  /** One folder, one level. Only the biggest item gets colour: that is the answer to the question. */
  import type { Item } from './api';
  import { bytes, count } from './format';
  import { t } from './i18n';
  import { dim } from './motion';
  import { pack } from './pack';
  import { selection } from './state.svelte';

  let { items, more, total, hover = $bindable(), onpick }: { items: Item[]; more: number; total: number; hover: number; onpick: (i: Item) => void } = $props();

  let w = $state(0);
  let h = $state(0);
  const shown = $derived(items.slice(0, 12).filter((i) => i.size > total * 0.006));
  const rest = $derived(total - shown.reduce((s, i) => s + i.size, 0));
  const restCount = $derived(items.length - shown.length + more);
  const all = $derived.by(() => {
    const list: { item: Item | null; size: number }[] = shown.map((item) => ({ item, size: item.size }));
    if (restCount > 0 && rest > total * 0.006) list.push({ item: null, size: rest });
    return list.sort((a, b) => b.size - a.size);
  });
  const circles = $derived(pack(all.map((a) => a.size), w - 8, h - 8));
</script>

<div class="space" out:dim bind:clientWidth={w} bind:clientHeight={h}>
  {#each all as a, i (a.item?.id ?? -1)}
    {const c = $derived(circles[i])}
    {#if c}
      <button
        class={{ first: a.item && a.item.id === shown[0]?.id, rest: !a.item, hover: a.item?.id === hover, picked: a.item && selection.has(a.item.id) }}
        style="left:{c.x - c.r + 4}px;top:{c.y - c.r + 4}px;width:{c.r * 2}px;height:{c.r * 2}px;font-size:{Math.min(19, Math.max(12, c.r * 0.17))}px"
        aria-label="{a.item?.name ?? t('m_rest', { n: count(restCount) })}, {bytes(a.size)}"
        disabled={!a.item}
        onmouseenter={() => (hover = a.item?.id ?? -1)}
        onmouseleave={() => (hover = -1)}
        onclick={() => a.item && onpick(a.item)}
      >
        {#if c.r > 34}
          <span class="cut" style="max-width:{c.r * 1.65}px">{a.item?.name ?? t('m_rest', { n: count(restCount) })}</span>
          <span class="num size">{bytes(a.size)}</span>
        {/if}
      </button>
    {/if}
  {/each}
</div>

<style>
  .space { position: absolute; inset: 0; }
  button {
    position: absolute; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 1px; padding: 0;
    border: 0; border-radius: 50%; background: var(--raised); color: var(--text); line-height: 1.3;
    transition: background 0.2s, box-shadow 0.2s; animation: arrive 0.35s cubic-bezier(0.2, 0.8, 0.3, 1);
  }
  .size { font-size: 0.86em; color: var(--muted); }
  button.hover { background: var(--line); box-shadow: 0 0 0 1px var(--muted); }
  .first, button.first.hover { background: var(--orange); color: var(--ink-on-brand); }
  .first .size { color: var(--brand-ink); }
  .rest { background: none; border: 1px solid var(--line); color: var(--muted); }
  .picked { box-shadow: 0 0 0 2px var(--bg), 0 0 0 4px var(--focus); }
  @keyframes arrive { from { transform: scale(0.88); opacity: 0; } }
  @media (prefers-reduced-motion: reduce) { button { animation: none; } }
</style>
