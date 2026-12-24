<script lang="ts">
  import type { View } from './state.svelte';
  let { v }: { v: View } = $props();
  const P: Record<View, string> = {
    check: 'M3 6.5a1.5 1.5 0 0 1 1.5-1.5h11A1.5 1.5 0 0 1 17 6.5v7a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 3 13.5zM3 11.5h14M14 13.3h.01',
    map: 'M8 14.5a5 5 0 1 0 0-10 5 5 0 0 0 0 10M15 9a2 2 0 1 0 0-4 2 2 0 0 0 0 4M14.5 16a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3',
    boys: 'M4 16V9M10 16V4M16 16v-4',
    diet: 'M10 3v4M5 17l1-7h8l1 7zM8.5 13.5V17M11.5 13.5V17',
    apps: 'M4.5 3.5h3a1 1 0 0 1 1 1v3a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1v-3a1 1 0 0 1 1-1M12.5 3.5h3a1 1 0 0 1 1 1v3a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1v-3a1 1 0 0 1 1-1M4.5 11.5h3a1 1 0 0 1 1 1v3a1 1 0 0 1-1 1h-3a1 1 0 0 1-1-1v-3a1 1 0 0 1 1-1M12 12l4 4M16 12l-4 4',
    dev: 'M7 6 3 10l4 4M13 6l4 4-4 4',
    clones: 'M7 7V4.5A1.5 1.5 0 0 1 8.5 3h7A1.5 1.5 0 0 1 17 4.5v7a1.5 1.5 0 0 1-1.5 1.5H13M4.5 7h7A1.5 1.5 0 0 1 13 8.5v7a1.5 1.5 0 0 1-1.5 1.5h-7A1.5 1.5 0 0 1 3 15.5v-7A1.5 1.5 0 0 1 4.5 7',
    fossils: 'M10 17a7 7 0 1 0 0-14 7 7 0 0 0 0 14M10 6v4l2.5 2',
    toilet: 'M4 6h12M8 6V4h4v2M5.5 6l.7 10h7.6l.7-10',
    weight: 'M3 14l4.5-5 3 3L17 5M13 5h4v4',
    report: 'M5.5 3h6L15 6.5V17H5.5zM8 10h4.5M8 13h4.5',
    awards: 'M6 3.5h8V8a4 4 0 0 1-8 0zM10 12v3M7 16.5h6M6 5H3.5c0 2.5 1 3.5 2.7 3.7M14 5h2.5c0 2.5-1 3.5-2.7 3.7',
    prefs: 'M3 6h7M14 6h3M3 14h3M10 14h7M12 8a2 2 0 1 0 0-4 2 2 0 0 0 0 4M8 16a2 2 0 1 0 0-4 2 2 0 0 0 0 4',
  };
</script>

<svg viewBox="0 0 20 20" aria-hidden="true"><path d={P[v]} /></svg>

<style>
  svg { width: 18px; height: 18px; flex: none; }
  path { fill: none; stroke: currentColor; stroke-width: 1.4; stroke-linecap: round; stroke-linejoin: round; }
</style>
