<script lang="ts">
  /**
   * Quiet objects, not signs: a folder of two sheets and a page with a turned
   * corner. Colour is kept for the folder and for one small mark on the page.
   */
  import type { Kind } from './api';
  let { kind }: { kind: Kind | 'disk' } = $props();
  const id = $props.id();
  const url = (n: string) => `url(#${id}-${n})`;
</script>

<svg viewBox="0 0 40 40" aria-hidden="true">
  {#if kind === 'folder'}
    <defs>
      <linearGradient id="{id}-b" x2="0" y2="1"><stop style="stop-color:var(--folder-back)" /><stop offset="0.5" style="stop-color:var(--folder-deep)" /></linearGradient>
      <linearGradient id="{id}-f" x2="0" y2="1"><stop style="stop-color:var(--folder-light)" /><stop offset="1" style="stop-color:var(--folder-front)" /></linearGradient>
      <linearGradient id="{id}-l" x2="0" y2="1"><stop stop-color="#fff" stop-opacity="0.65" /><stop offset="0.12" stop-color="#fff" stop-opacity="0" /></linearGradient>
    </defs>
    <path fill={url('b')} d="M3 10.6A3.6 3.6 0 0 1 6.6 7h7.3c.9 0 1.75.33 2.4.93l1.5 1.37c.66.6 1.52.93 2.4.93h13.2a3.6 3.6 0 0 1 3.6 3.6V29H3z" />
    <path fill="#000" opacity="0.13" d="M3 16.7a3.4 3.4 0 0 1 3.4-3.4h27.2a3.4 3.4 0 0 1 3.4 3.4V19H3z" />
    <path fill={url('f')} d="M3 17.5a3.4 3.4 0 0 1 3.4-3.4h27.2a3.4 3.4 0 0 1 3.4 3.4v12a3.8 3.8 0 0 1-3.8 3.8H6.8A3.8 3.8 0 0 1 3 29.5z" />
    <path fill="none" stroke={url('l')} stroke-width="0.7" d="M3.35 17.5a3.05 3.05 0 0 1 3.05-3.05h27.2a3.05 3.05 0 0 1 3.05 3.05v12a3.45 3.45 0 0 1-3.45 3.45H6.8a3.45 3.45 0 0 1-3.45-3.45z" />
  {:else if kind === 'disk'}
    <defs>
      <linearGradient id="{id}-p" x2="0" y2="1"><stop style="stop-color:var(--paper)" /><stop offset="1" style="stop-color:var(--paper-low)" /></linearGradient>
    </defs>
    <path style="fill:var(--paper-fold)" d="M9.3 10.2A3.8 3.8 0 0 1 12.9 7.5h14.2a3.8 3.8 0 0 1 3.6 2.7L36.5 25h-33z" />
    <rect class="edge" x="3.5" y="21" width="33" height="11.5" rx="3.6" fill={url('p')} />
    <path style="stroke:var(--paper-ink)" stroke-width="1.5" stroke-linecap="round" d="M9 26.75h9" />
    <circle cx="30.5" cy="26.75" r="1.3" style="fill:var(--doc)" />
  {:else}
    <defs>
      <linearGradient id="{id}-p" x2="0" y2="1"><stop style="stop-color:var(--paper)" /><stop offset="1" style="stop-color:var(--paper-low)" /></linearGradient>
      <linearGradient id="{id}-c" x1="0" y1="1" x2="0.7" y2="0.3"><stop style="stop-color:var(--paper)" /><stop offset="1" style="stop-color:var(--paper-fold)" /></linearGradient>
    </defs>
    <path class="edge" fill={url('p')} d="M11.6 3.5h11.3L32 12.6v20.3a3.6 3.6 0 0 1-3.6 3.6H11.6A3.6 3.6 0 0 1 8 32.9V7.1a3.6 3.6 0 0 1 3.6-3.6z" />
    <path fill="#000" opacity="0.07" d="M22.9 5.5v6.1a3 3 0 0 0 3 3h6.1v-2z" />
    <path fill={url('c')} d="M22.9 3.5v6.1a3 3 0 0 0 3 3H32z" />
    <g style="fill:var(--{kind});stroke:var(--{kind})" stroke-width="0" stroke-linecap="round" stroke-linejoin="round">
      {#if kind === 'media'}
        <path stroke-width="1.6" d="M17 19.3v8.4l7-4.2z" />
      {:else if kind === 'image'}
        <circle cx="16.2" cy="19.3" r="1.7" />
        <path stroke-width="1.2" d="M13.4 28.2l3.5-4.2 2.3 2.5 3.5-4.7 4 6.4z" />
      {:else if kind === 'code'}
        <path fill="none" stroke-width="1.9" d="M17.2 19.7 13.5 23.5l3.7 3.8M22.8 19.7l3.7 3.8-3.7 3.8" />
      {:else if kind === 'archive'}
        <path fill="none" stroke-width="1.7" stroke-linecap="butt" d="M15.2 4.5h2.3M17.5 7.3h2.3M15.2 10.1h2.3M17.5 12.9h2.3M15.2 15.7h2.3M17.5 18.5h2.3" />
        <path fill-rule="evenodd" d="M16.3 21h2.4a1 1 0 0 1 1 .85l.6 4.1a2.3 2.3 0 0 1-2.3 2.65h-1a2.3 2.3 0 0 1-2.3-2.65l.6-4.1a1 1 0 0 1 1-.85zM17.1 24.7a.7.7 0 0 0-.7.7v.9a.7.7 0 0 0 .7.7h.8a.7.7 0 0 0 .7-.7v-.9a.7.7 0 0 0-.7-.7z" />
      {:else if kind === 'doc'}
        <path fill="none" stroke-width="1.5" d="M13.3 18.5h13.4M13.3 22.2h13.4M13.3 25.9h13.4M13.3 29.6h7.5" />
      {:else if kind === 'app'}
        <path fill="none" stroke-width="1.6" d="M20 17.5l5.2 3v6L20 29.5l-5.2-3v-6zM14.8 20.5l5.2 3 5.2-3M20 23.5v6" />
      {/if}
    </g>
  {/if}
</svg>

<style>
  svg { width: 34px; height: 34px; flex: none; display: block; }
  /* A hairline, so white paper does not melt into a white row. */
  .edge { stroke: var(--paper-edge); stroke-width: 0.6; }
</style>
