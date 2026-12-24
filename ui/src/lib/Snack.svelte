<script lang="ts">
  /** Throws the logo of a removed app to Belly along a ballistic arc. */
  import { onMount } from 'svelte';
  import AppIcon from './AppIcon.svelte';
  import type { Bait } from './state.svelte';

  let { it, mouth, onmove, oncatch }: { it: Bait; mouth: () => { x: number; y: number }; onmove: (p: { x: number; y: number }) => void; oncatch: () => void } = $props();
  const TIME = 0.95;
  const GRAVITY = 2000;
  let style = $state('');
  onMount(() => {
    let start = 0;
    let frame = 0;
    const from = { x: it.x, y: it.y };
    const run = (ms: number) => {
      start ||= ms;
      const c = Math.min(TIME, (ms - start) / 1000);
      const to = mouth();
      const p = (['x', 'y'] as const).map((a) => {
        const g = a === 'y' ? GRAVITY : 0;
        return from[a] + ((to[a] - from[a]) / TIME - (g * TIME) / 2) * c + (g * c * c) / 2;
      }) as [number, number];
      onmove({ x: p[0], y: p[1] });
      const k = c / TIME;
      style = `transform:translate(${p[0]}px,${p[1]}px) translate(-50%,-50%) rotate(${(to.x < from.x ? -1 : 1) * 200 * k}deg) scale(${1 - 0.74 * k})`;
      if (c < TIME) frame = requestAnimationFrame(run);
      else oncatch();
    };
    frame = requestAnimationFrame(run);
    return () => cancelAnimationFrame(frame);
  });
</script>

{#if style}<div {style}><AppIcon path={it.path} name={it.name} /></div>{/if}

<style>
  div { position: fixed; left: 0; top: 0; z-index: 6; pointer-events: none; }
</style>
