<script lang="ts">
  /** A size that runs to its new value. `from` is where it starts the first time. */
  import { cubicOut } from 'svelte/easing';
  import { Tween } from 'svelte/motion';
  import { bytes } from './format';
  import { numberMs } from './motion';
  let { value, from = value, text = (a) => a }: { value: number; from?: number; text?: (a: string) => string } = $props();
  // svelte-ignore state_referenced_locally
  const n = new Tween(from, { easing: cubicOut });
  $effect(() => void n.set(value, { duration: numberMs() }));
</script>

{text(bytes(n.current))}
