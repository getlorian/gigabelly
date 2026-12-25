<script lang="ts">
  /** Context menu for one file or folder, opened at the pointer. */
  import { api, type Item } from './api';
  import { t } from './i18n';
  import { pop } from './motion';
  import { app, attempt, keep, onMac, openInMap, openPlan, selection, toggle } from './state.svelte';

  let { x, y, item }: { x: number; y: number; item: Item } = $props();
  let w = $state(0);
  let h = $state(0);
  let box: HTMLElement;
  const left = $derived(Math.max(8, Math.min(x, innerWidth - w - 8)));
  const top = $derived(Math.max(8, Math.min(y, innerHeight - h - 8)));

  const mac = onMac();
  const mod = mac ? '⌘' : 'Ctrl ';
  // Read once: the menu stays bound to this item even if the row changes.
  // svelte-ignore state_referenced_locally
  const me = item;
  const path = me.place + (me.place.endsWith('/') || me.place.endsWith('\\') ? '' : mac ? '/' : '\\') + me.name;
  const free = !me.locked;
  const actions: ([string, string, () => unknown] | null)[] = [
    [t('about'), '', () => (app.about = me)],
    null,
    ...(mac ? [[t('preview'), t('key_space'), () => attempt(api.preview(me.id))] as [string, string, () => unknown]] : []),
    [t('reveal'), '', () => attempt(api.reveal(me.id))],
    ...(me.dir ? [[t('show_map'), '', () => openInMap(me.id)] as [string, string, () => unknown]] : []),
    [t('copy_path'), '', () => attempt(navigator.clipboard.writeText(path))],
    null,
    ...(free ? [[t(selection.has(me.id) ? 'unpick' : 'pick'), '', () => toggle(me)] as [string, string, () => unknown]] : []),
    ...(me.locked === 'kept' ? [] : [[t('keep'), '', () => keep(me, false)] as [string, string, () => unknown]]),
    ...(me.dir ? [[t('skip'), '', () => keep(me, true)] as [string, string, () => unknown]] : []),
    ...(free ? [null, [`${t('spit_plain')}…`, `${mod}${mac ? '⌫' : 'Backspace'}`, () => openPlan([me.id])] as [string, string, () => unknown]] : []),
  ];
  const close = () => (app.menu = null);
  $effect(() => {
    const before = document.activeElement as HTMLElement | null;
    box.querySelector('button')?.focus({ preventScroll: true });
    return () => before?.isConnected && before.focus({ preventScroll: true });
  });
  function key(e: KeyboardEvent) {
    e.stopPropagation();
    const all = [...box.querySelectorAll('button')];
    const at = all.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === 'ArrowDown') all[(at + 1) % all.length]?.focus();
    else if (e.key === 'ArrowUp') all[(at - 1 + all.length) % all.length]?.focus();
    else if (e.key === 'Escape' || e.key === 'Tab') close();
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onblur={close} onresize={close} onwheel={close} />
<!-- svelte-ignore a11y_no_static_element_interactions (Escape does the same) -->
<div class="away" onpointerdown={close} oncontextmenu={(e) => { e.preventDefault(); close(); }}></div>
<div class="menu" role="menu" tabindex="-1" bind:this={box} bind:offsetWidth={w} bind:offsetHeight={h} transition:pop style="left:{left}px;top:{top}px" onkeydown={key}>
  {#each actions as a, i (i)}
    {#if a}
      <button role="menuitem" onpointerenter={(e) => e.currentTarget.focus({ preventScroll: true })} onclick={() => { close(); a[2](); }}><span class="grow">{a[0]}</span><kbd>{a[1]}</kbd></button>
    {:else}<hr />{/if}
  {/each}
</div>

<style>
  .away { position: fixed; inset: 0; z-index: 30; }
  .menu { position: fixed; z-index: 31; min-width: 218px; padding: 5px; border-radius: 13px; outline: 0; background: var(--sheet); box-shadow: 0 12px 40px rgb(0 0 0 / 0.26), 0 0 0 0.5px var(--edge); transform-origin: 0 0; }
  button { width: 100%; display: flex; align-items: center; gap: 22px; border: 0; background: none; border-radius: 8px; padding: 5px 10px; text-align: left; font-size: var(--note); }
  button:focus { outline: 0; background: var(--orange); color: var(--ink-on-brand); }
  kbd { font: inherit; color: var(--muted); }
  button:focus kbd { color: inherit; }
  hr { border: 0; border-top: 1px solid var(--edge); margin: 5px 10px; }
</style>
