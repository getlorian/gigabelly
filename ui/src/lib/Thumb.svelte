<script lang="ts" module>
  /** Photo decoding is expensive. Limits concurrency to 4 to keep the window responsive. */
  let running = 0;
  const line: (() => void)[] = [];
  async function turn<T>(f: () => Promise<T>): Promise<T> {
    if (running >= 4) await new Promise<void>((r) => line.push(r));
    running++;
    try {
      return await f();
    } finally {
      running--;
      line.shift()?.();
    }
  }
</script>

<script lang="ts">
  /** A thumbnail, fetched only when it is about to become visible. */
  import { api } from './api';
  let { id, name }: { id: number; name: string } = $props();
  let url = $state('');
  let ready = $state(false);

  function watch(el: HTMLElement) {
    let left = false;
    const eye = new IntersectionObserver(([e]) => {
      if (!e?.isIntersecting) return;
      eye.disconnect();
      turn(async () => {
        if (left) return;
        const data = await api.thumb(id);
        if (!left) url = URL.createObjectURL(new Blob([data], { type: 'image/bmp' }));
      }).catch(() => {});
    }, { rootMargin: '300px' });
    eye.observe(el);
    return () => {
      left = true;
      eye.disconnect();
      if (url) URL.revokeObjectURL(url);
    };
  }
</script>

<span {@attach watch}>{#if url}<img src={url} alt={name} class={{ ready }} onload={() => (ready = true)} />{/if}</span>

<style>
  span { display: block; aspect-ratio: 4 / 3; background: var(--fill); border-radius: 12px; overflow: hidden; }
  img { width: 100%; height: 100%; object-fit: cover; display: block; opacity: 0; transition: opacity 0.25s; }
  .ready { opacity: 1; }
</style>
