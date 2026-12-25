<script lang="ts">
  /** Shown while items move to the trash: Belly carries them there, with the progress below. */
  import { onMount } from 'svelte';
  import { cubicOut } from 'svelte/easing';
  import { prefersReducedMotion, Tween } from 'svelte/motion';
  import FileIcon from './FileIcon.svelte';
  import Mascot from './Mascot.svelte';
  import { bytes, count, shortPath } from './format';
  import { t, tj } from './i18n';
  import type { Plan } from './api';

  let { items, total, done, moved }: { items: Plan['items']; total: number; /** Number of items handled so far. */ done: number; /** Bytes moved so far. */ moved: number } = $props();

  const over = $derived(done >= items.length);
  const current = $derived(items[Math.min(done, items.length - 1)]);
  const sum = new Tween(0, { duration: 500, easing: cubicOut });
  $effect(() => void sum.set(moved));
  // Failed items count as handled, so the bar follows whichever is further.
  const part = $derived(over ? 1 : Math.min(1, Math.max(sum.current / Math.max(1, total), done / Math.max(1, items.length))));

  /** Seconds for one trip to the trash and back. */
  const TRIP = 1.9;
  /** Shares of the trip: arms full, at the trash, icon in the trash. */
  const LIFT = 0.12, THERE = 0.46, IN = 0.66;
  const smooth = (a: number, b: number, v: number) => {
    const k = Math.min(1, Math.max(0, (v - a) / (b - a)));
    return k * k * (3 - 2 * k);
  };
  let c = $state(0);
  onMount(() => {
    if (prefersReducedMotion.current) return;
    let before = 0;
    let frame = requestAnimationFrame(function run(ms) {
      const dt = Math.min(0.05, (ms - (before || ms)) / 1000) / TRIP;
      before = ms;
      // The last trip ends at the trash.
      c = over && c < THERE ? Math.min(THERE, c + dt * 1.4) : over && c >= IN ? c : (c + dt) % 1;
      frame = requestAnimationFrame(run);
    });
    return () => cancelAnimationFrame(frame);
  });
  /** Place between the pile (0) and the trash (1), in shares of the way. */
  const where = (c: number) => (c < IN ? smooth(LIFT, THERE, c) : 1 - smooth(IN + 0.04, 1, c));
  const x = $derived(where(c));
  const speed = $derived((where(Math.min(1, c + 0.01)) - where(Math.max(0, c - 0.01))) / 0.02);
  const hop = $derived(Math.abs(Math.sin(x * Math.PI * 4)) * 9);
  const open = $derived(c > THERE - 0.08 && c < IN + 0.06);
  /** The carried icon in pixels from the top left of the scene. */
  const WAY = 176, HEAD = { x: 122, y: 41 }, PILE = { x: 40, y: 104 }, BIN = { x: 383, y: 100 };
  const load = $derived.by(() => {
    if (c > IN) return null;
    const head = { x: HEAD.x + x * WAY, y: HEAD.y - hop };
    if (c < LIFT) {
      const k = smooth(0, LIFT, c);
      return { x: PILE.x + (head.x - PILE.x) * k, y: PILE.y + (head.y - PILE.y) * k - Math.sin(k * Math.PI) * 14, turn: 0, size: 1 };
    }
    if (c < THERE) return { ...head, turn: speed * 1.6, size: 1 };
    const k = (c - THERE) / (IN - THERE);
    return { x: head.x + (BIN.x - head.x) * k, y: head.y + (BIN.y - head.y) * k * k - Math.sin(k * Math.PI) * 22, turn: k * 150, size: 1 - 0.45 * k };
  });
  const left = $derived(over ? 0 : Math.max(1, Math.ceil((1 - part) * 4)));
  const SPOTS = [[2, 0, -5], [30, 1, 6], [15, 24, -3], [17, 46, 7]] as const;
</script>

<div class="scene" aria-hidden="true">
  {#each SPOTS as [px, py, turn], i (i)}
    <div class={['heap', { out: i >= left }]} style="left:{px}px;bottom:{py}px;rotate:{turn}deg"><FileIcon kind={items[(done + i + 1) % items.length]?.kind ?? 'folder'} /></div>
  {/each}
  <div class="belly" style="transform:translate({x * WAY}px,{-hop}px)"><Mascot bubble={false} mood="glad" full={0.35} drift={{ x: Math.max(-1, Math.min(1, speed * 0.16)), y: 0 }} /></div>
  {#if load && !prefersReducedMotion.current}<div class="load" style="transform:translate({load.x}px,{load.y}px) translate(-50%,-50%) rotate({load.turn}deg) scale({load.size})"><FileIcon kind={current?.kind ?? 'folder'} /></div>{/if}
  <svg class={{ open }} viewBox="0 0 80 96">
    <path class="body" d="M10 26h60l-5.4 60.2A9 9 0 0 1 55.6 94H24.4a9 9 0 0 1-9-7.8z" />
    <path class="line" d="M29 42l2.4 36M40 42v36M51 42l-2.4 36" />
    <g class="lid"><path class="body" d="M30 12.5a4.5 4.5 0 0 1 4.5-4.5h11a4.5 4.5 0 0 1 4.5 4.5V16H30z" /><rect class="top" x="4" y="14" width="72" height="11" rx="5.5" /></g>
  </svg>
</div>
<div class="center">
  <h1>{tj('haul', 'haul_plain')}</h1>
  <p class="num sums"><b>{bytes(over ? moved : sum.current)}</b> <span class="muted">/ {bytes(total)}</span></p>
</div>
<div class="track" role="progressbar" aria-valuenow={Math.round(part * 100)} aria-valuemin="0" aria-valuemax="100" aria-label={t('haul_plain')}><i style="transform:scaleX({part})"></i></div>
<div class="now muted"><span class="cut" title={current?.path}>{shortPath(current?.path ?? '')}</span><span class="num">{t('haul_count', { n: count(Math.min(done + 1, items.length)), m: count(items.length) })}</span></div>

<style>
  .scene { position: relative; width: 424px; max-width: 100%; height: 150px; margin: 0 auto 18px; }
  .scene::after { content: ''; position: absolute; left: 0; right: 0; bottom: 0; height: 1px; background: var(--line); }
  .heap { position: absolute; transition: opacity 0.25s, transform 0.25s; }
  .heap.out { opacity: 0; transform: scale(0.6); }
  .heap :global(svg), .load :global(svg) { width: 42px; height: 42px; }
  .belly { position: absolute; left: 66px; bottom: 0; width: 118px; pointer-events: none; }
  .load { position: absolute; left: 0; top: 0; }
  .scene > svg { position: absolute; right: 4px; bottom: 0; width: 74px; overflow: visible; }
  .body { fill: var(--raised); stroke: var(--muted); stroke-width: 1.6; stroke-linejoin: round; }
  .top { fill: var(--raised); stroke: var(--muted); stroke-width: 1.6; }
  .line { fill: none; stroke: var(--muted); stroke-width: 2; stroke-linecap: round; opacity: 0.45; }
  .lid { transform-origin: 74px 24px; transition: transform 0.22s cubic-bezier(0.3, 1.4, 0.5, 1); }
  .open .lid { transform: rotate(48deg); }
  .center { text-align: center; }
  .sums { font-size: var(--head); margin-top: 6px; }
  .sums b { font-weight: 600; }
  .track { height: 10px; margin: 16px 0 10px; border-radius: 9px; background: var(--fill); overflow: hidden; }
  .track i { display: block; height: 100%; border-radius: 9px; background: var(--orange); transform-origin: 0 50%; transition: transform 0.2s linear; }
  .now { display: flex; justify-content: space-between; gap: 16px; font-size: var(--note); }
  .now span:last-child { flex: none; }
</style>
