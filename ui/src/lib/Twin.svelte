<script lang="ts">
  /**
   * The mascot's twin on the page for duplicates. Appears next to Belly and copies its moves, at first with
   * small delays, then with a wrong move that exposes it.
   */
  import { onMount } from 'svelte';
  import { MASCOTS, type Cue } from '../mascot';
  import { fullness, settings } from './state.svelte';

  let { x, y, w, oncue, onend }: { x: number; y: number; w: number; oncue: (c: Cue) => void; onend: () => void } = $props();
  const Shape = $derived((MASCOTS[settings().mascot] ?? MASCOTS.belly!).component);
  /** Belly's moves and the clone's delay for each, in seconds. */
  const SHOW = ([['sides', 0.12], ['hops', 0.14], ['sway', 0.3], ['bow', 0.55]] as const).map(([act, late]) => ({ act, late })).sort(() => Math.random() - 0.5)
    .map((s, i) => ({ act: s.act, late: [0.12, 0.2, 0.5][i] ?? 0.5 })).slice(0, 3);
  let cue = $state.raw<Cue>();
  let up = $state(false);
  let n = 0;
  let busted = false;
  const timers = new Set<ReturnType<typeof setTimeout>>();
  const later = (s: number, f: () => void) => timers.add(setTimeout(f, s * 1000));
  const own = (act: Cue['act']) => (cue = { act, n: ++n });
  let m = 0;
  const his = (act: Cue['act']) => oncue({ act, n: ++m });

  function bust() {
    if (busted) return;
    busted = true;
    for (const t of timers) clearTimeout(t);
    his('glares');
    later(0.15, () => own('exposed'));
    later(2.9, () => (up = false));
    later(3.6, onend);
  }
  onMount(() => {
    requestAnimationFrame(() => (up = true));
    his('notices');
    SHOW.forEach(({ act, late }, i) => {
      const at = 2.1 + i * 2.5;
      later(at, () => his(act));
      later(at + late, () => own(act));
    });
    // The last move goes wrong.
    const at = 2.1 + SHOW.length * 2.5;
    later(at, () => his('sides'));
    later(at + 0.35, () => own('hops'));
    later(at + 1.3, bust);
    return () => { for (const t of timers) clearTimeout(t); };
  });
</script>

<button class={{ up }} style="left:{x}px;top:{y}px;width:{w}px" onclick={bust} aria-label="Belly?" tabindex="-1">
  <Shape fullness={fullness()} mood="duet" {cue} />
</button>

<style>
  button { position: fixed; z-index: 3; border: 0; padding: 0; background: none; transform: translateY(190px); transition: transform 0.6s cubic-bezier(0.5, 0, 0.7, 0.4); }
  .up { transform: none; transition: transform 0.75s cubic-bezier(0.2, 1.25, 0.4, 1); }
</style>
