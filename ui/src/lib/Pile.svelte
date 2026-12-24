<script lang="ts">
  /** Icons of what is about to be removed: the app, or the three largest items. */
  import AppIcon from './AppIcon.svelte';
  import FileIcon from './FileIcon.svelte';
  import type { Plan } from './api';
  import { land } from './motion';
  let { items, leaving }: { items: Plan['items']; leaving: boolean } = $props();

  const isApp = (path: string) => /\.app$/i.test(path);
  const top = $derived.by(() => {
    const one = items.filter((i) => isApp(i.path));
    return one.length === 1 ? one : [...items].sort((a, b) => b.size - a.size).slice(0, 3);
  });
</script>

<div class={['pile', { leaving }]} aria-hidden="true">
  {#each top as f, i (f.path)}
    <div class="seat" style="transition-delay:{i * 50}ms"><div in:land|global={i}>{#if isApp(f.path)}<AppIcon path={f.path} />{:else}<FileIcon kind={f.kind} />{/if}</div></div>
  {/each}
</div>

<style>
  .pile { display: flex; justify-content: center; gap: 2px; --icon: 76px; }
  .seat { transition: transform 0.3s cubic-bezier(0.5, -0.2, 0.8, 0.5), opacity 0.26s; }
  .seat :global(svg) { width: 60px; height: 60px; }
  .leaving .seat { transform: translateY(26px) scale(0.55); opacity: 0; }
</style>
