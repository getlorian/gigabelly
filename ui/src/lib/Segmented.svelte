<script lang="ts" generics="T extends string | number">
  let { value = $bindable(), options, label, onchange }: { value: T; options: [T, string][]; label: string; onchange?: () => void } = $props();
  let box: HTMLDivElement;
  let thumb = $state({ x: 0, w: 0 });
  let ready = $state(false);
  $effect(() => {
    void options.map((o) => o[1]).join();
    const at = options.findIndex(([v]) => v === value);
    const b = box.querySelectorAll('button')[at];
    if (!b) {
      thumb.w = 0;
      return;
    }
    thumb = { x: b.offsetLeft, w: b.offsetWidth };
    // Enables the transition only after the first placement, to avoid sliding in from the left.
    const f = requestAnimationFrame(() => (ready = true));
    return () => cancelAnimationFrame(f);
  });
</script>

<div role="radiogroup" aria-label={label} bind:this={box}>
  <i class={{ ready }} style="transform:translateX({thumb.x}px);width:{thumb.w}px"></i>
  {#each options as [v, text] (v)}
    <button role="radio" aria-checked={value === v} onclick={() => { value = v; onchange?.(); }}>{text}</button>
  {/each}
</div>

<style>
  div { position: relative; display: inline-flex; background: var(--fill); border-radius: 99px; padding: 2px; }
  i { position: absolute; left: 0; top: 2px; bottom: 2px; border-radius: 99px; background: var(--thumb); box-shadow: 0 1px 3px rgb(0 0 0 / 0.18); }
  i.ready { transition: transform 0.26s cubic-bezier(0.25, 0.8, 0.3, 1), width 0.26s cubic-bezier(0.25, 0.8, 0.3, 1); }
  button { position: relative; border: 0; background: none; border-radius: 99px; padding: 4px 14px; color: var(--muted); font-size: var(--note); white-space: nowrap; transition: color 0.2s; }
  button:hover, button[aria-checked='true'] { color: var(--text); }
</style>
