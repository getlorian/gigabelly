<script lang="ts">
  import type { Snippet } from 'svelte';
  import { dim, pop } from './motion';
  let { open, label, onclose, children }: { open: boolean; label: string; onclose: () => void; children: Snippet } = $props();
  let dialog: HTMLDialogElement;
  let h = $state(0);
  let room = $state(innerHeight);
  $effect(() => {
    if (open && !dialog.open) dialog.showModal();
  });
  // Closes the dialog only after the exit transition of its contents has finished.
  function left() {
    if (!open) dialog.close();
    h = 0;
  }
</script>

<svelte:window bind:innerHeight={room} />

<dialog bind:this={dialog} aria-label={label} oncancel={(e) => { e.preventDefault(); onclose(); }}>
  {#if open}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions (Escape does the same) -->
    <div class="scrim" transition:dim onclick={onclose}></div>
    <div class={['panel', { tall: h > room - 24 }]} transition:pop onoutroend={left} style={h ? `height:${h}px` : ''}>
      <div class="inner" bind:clientHeight={h}>{@render children()}</div>
    </div>
  {/if}
</dialog>

<style>
  dialog { position: fixed; inset: 0; width: 100vw; height: 100vh; max-width: none; max-height: none; border: 0; padding: 0; background: none; color: var(--text); overflow: hidden; }
  dialog[open] { display: grid; place-items: center; }
  dialog::backdrop { background: none; }
  .scrim { position: absolute; inset: 0; background: rgb(0 0 0 / 0.5); }
  .panel { position: relative; width: min(480px, calc(100vw - 48px)); border-radius: 20px; background: var(--sheet); box-shadow: 0 24px 70px rgb(0 0 0 / 0.4), 0 0 0 0.5px var(--edge); overflow: hidden; transition: height 0.28s cubic-bezier(0.25, 0.8, 0.3, 1); }
  .inner { padding: 28px; }
  /* Only when needed, so that no scroll bar flashes while the height changes. */
  .panel.tall { max-height: calc(100vh - 24px); overflow: hidden auto; }
</style>
