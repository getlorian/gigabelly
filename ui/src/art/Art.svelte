<script lang="ts">
  /**
   * Artwork for the README, drawn with the mascot component. Not part of the app.
   * Scenes: /art.html#hero, #find, #choose and #undo. tools/record-art.sh saves them to docs/.
   */
  import Belly from '../mascot/Belly.svelte';
  import type { Mood } from '../mascot';

  const scene = location.hash.slice(1) || 'hero';
  const PARTS = [['#0f9fb5', 30], ['#2f7fd6', 23], ['#c9820f', 14], ['#6a3fc0', 11], ['#e865a6', 22]] as const;
  /** Height of a pixel of the bite, and how many are missing in each row of the bar. */
  const PIXEL = 16;
  const BITE = [7, 6, 6, 4, 3, 1];
  const bitten = `polygon(0 0, ${BITE.map((n, i) => `calc(100% - ${n * PIXEL}px) ${i * PIXEL}px, calc(100% - ${n * PIXEL}px) ${(i + 1) * PIXEL}px`).join(', ')}, 0 100%)`;
  /** Left, bottom, size, turn and color. */
  const CRUMBS = [[968, 0, 28, 8, 4], [1012, 0, 18, -14, 4], [986, 26, 16, 24, 4], [1042, 0, 11, 30, 4]] as const;

  const TILES: Record<string, { mood: Mood; full: number }> = {
    find: { mood: 'scanning', full: 0.78 },
    choose: { mood: 'lifting', full: 0.72 },
    undo: { mood: 'swallowing', full: 0.8 },
  };
  const tile = TILES[scene];
</script>

{#if tile}
  <div class="tile {scene}"><div class="belly"><Belly fullness={tile.full} mood={tile.mood} /></div></div>
{:else}
  <div class="hero">
    <div class="logo">gigabelly</div>
    <div class="bar" style:clip-path={bitten}>{#each PARTS as [color, share] (color)}<i style="background:{color};flex:{share}"></i>{/each}</div>
    {#each CRUMBS as [x, y, size, turn, part], i (i)}<i class="crumb" style="left:{x}px;bottom:{104 + y}px;width:{size}px;height:{size}px;rotate:{turn}deg;background:{PARTS[part][0]}"></i>{/each}
    <div class="belly"><Belly fullness={0.86} mood="innocent" /></div>
  </div>
{/if}

<style>
  :global(body) { margin: 0; background: transparent; }
  .hero, .tile { position: relative; overflow: hidden; background: linear-gradient(#fbf8f1, #efe8da); }
  .hero { width: 1600px; height: 640px; border-radius: 44px; }
  .logo { position: absolute; left: 100px; top: 132px; font: 500 168px/1 'DynaPuff Variable'; letter-spacing: -0.02em; color: var(--orange); }
  .bar { position: absolute; left: 108px; bottom: 104px; width: 850px; height: 96px; display: flex; gap: 6px; border-radius: 26px 0 0 26px; overflow: hidden; }
  .crumb { position: absolute; border-radius: 22%; }
  .hero .belly { position: absolute; left: 1062px; bottom: 76px; width: 440px; }
  .tile { width: 800px; height: 560px; border-radius: 40px; }
  .tile .belly { position: absolute; left: 165px; bottom: 50px; width: 450px; }
  .choose { background: linear-gradient(#d3f78d, #bdec64); }
  .undo { background: linear-gradient(#cfe9f7, #b4dbf0); }
</style>
