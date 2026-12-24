<script lang="ts" module>
  /** Icons are cached for the lifetime of the window. There are only a few dozen. */
  const known = new Map<string, Promise<string>>();
  function iconUrl(path: string) {
    let p = known.get(path);
    if (!p) {
      p = api.appIcon(path).then((d) => URL.createObjectURL(new Blob([d], { type: 'image/png' })));
      // Removes failed requests from the cache so that they are retried.
      p.catch(() => known.delete(path));
      known.set(path, p);
    }
    return p;
  }
</script>

<script lang="ts">
  /** An app icon as shown in the Dock. Without a path, a placeholder for a removed app. */
  import { api } from './api';
  import { onWindows } from './state.svelte';
  let { path, name = '' }: { path?: string; name?: string } = $props();
  let url = $state('');
  let ready = $state(false);
  $effect(() => {
    if (!path) return;
    let left = false;
    iconUrl(path).then((u) => { if (!left) url = u; }, () => {});
    return () => void (left = true);
  });
</script>

<span class={{ gone: !path, ready, bare: onWindows() }} aria-hidden="true">
  {#if url}<img src={url} alt="" draggable="false" onload={() => (ready = true)} />{:else}{name.slice(0, 1).toUpperCase()}{/if}
</span>

<style>
  /* The icon includes its own margin, so the placeholder is drawn slightly smaller. */
  span { position: relative; display: grid; place-items: center; width: var(--icon, 80px); aspect-ratio: 1; flex: none; color: var(--muted); font: 300 calc(var(--icon, 80px) * 0.38) var(--display); }
  span::before { content: ''; position: absolute; inset: 9%; border-radius: 23%; background: var(--fill); transition: opacity 0.25s; }
  .gone::before { background: none; border: 1.5px dashed var(--muted); opacity: 0.55; }
  .ready::before { opacity: 0; }
  img { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; transition: opacity 0.25s; }
  /* Windows icons fill their square. */
  .bare img { inset: 11%; width: 78%; height: 78%; }
  .ready img { opacity: 1; }
</style>
