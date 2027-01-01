<script lang="ts">
  import type { Section } from './state.svelte';
  let { v }: { v: Section } = $props();
  const P: Record<Section, string> = {
    check: 'M10 3v4M5 17l1-7h8l1 7zM8.5 13.5V17M11.5 13.5V17',
    map: 'M3 6a1.5 1.5 0 0 1 1.5-1.5h3l2 2h6A1.5 1.5 0 0 1 17 8v6a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 3 14z',
    apps: 'M4.5 3.5h3a1 1 0 0 1 1 1v3a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1v-3a1 1 0 0 1 1-1M12.5 3.5h3a1 1 0 0 1 1 1v3a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1v-3a1 1 0 0 1 1-1M4.5 11.5h3a1 1 0 0 1 1 1v3a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1v-3a1 1 0 0 1 1-1M12 12l4 4M16 12l-4 4',
    toilet: 'M4 6h12M8 6V4h4v2M5.5 6l.7 10h7.6l.7-10',
    prefs: 'M3 6h7M14 6h3M3 14h3M10 14h7M12 8a2 2 0 1 0 0-4 2 2 0 0 0 0 4M8 16a2 2 0 1 0 0-4 2 2 0 0 0 0 4',
  };
</script>

<svg viewBox="0 0 20 20" aria-hidden="true"><path d={P[v]} /></svg>

<style>
  svg { width: 18px; height: 18px; flex: none; }
  path { fill: none; stroke: currentColor; stroke-width: 1.4; stroke-linecap: round; stroke-linejoin: round; }
</style>
