<script lang="ts">
  /** One button that says which type is shown, and a list of all of them with their weight. */
  import type { Kind } from './api';
  import { bytes } from './format';
  import { kindName, t } from './i18n';
  import { pop } from './motion';
  import { app } from './state.svelte';
  import { partying } from './whims.svelte';

  let { value = $bindable(), folders = false, side = 'right' }: { value: Kind | ''; folders?: boolean; side?: 'left' | 'right' } = $props();
  let open = $state(false);
  let box: HTMLDivElement;
  const options = $derived<[Kind | '', number | undefined][]>([
    ['', app.overview?.size],
    ...(folders ? [['folder', undefined] as [Kind, undefined]] : []),
    ...(app.overview?.kinds ?? []).map((k): [Kind, number] => [k.kind, k.size]),
  ]);
  const name = (k: Kind | '') => (k ? kindName(k) : t('all_types'));
  const opener = () => box.querySelector<HTMLButtonElement>('.btn');

  function choose(k: Kind | '') {
    value = k;
    open = false;
    opener()?.focus({ preventScroll: true });
  }
  /** Start on the one that is chosen now. */
  const start = (el: HTMLElement) => el.querySelector<HTMLElement>('[aria-checked=true]')?.focus({ preventScroll: true });
  function key(e: KeyboardEvent) {
    if (!open) {
      if (e.key !== 'ArrowDown') return;
      open = true;
    } else {
      const all = [...box.querySelectorAll<HTMLElement>('[role=menuitemradio]')];
      const at = all.indexOf(document.activeElement as HTMLElement);
      if (e.key === 'ArrowDown') all[(at + 1) % all.length]?.focus();
      else if (e.key === 'ArrowUp') all[(at - 1 + all.length) % all.length]?.focus();
      else if (e.key === 'Escape') choose(value);
      else if (e.key === 'Tab') return void (open = false);
      else return;
    }
    e.preventDefault();
    e.stopPropagation();
  }
  const outside = (e: Event) => { if (open && !box.contains(e.target as Node)) open = false; };
</script>

<svelte:window onpointerdown={outside} onblur={() => (open = false)} />
<!-- svelte-ignore a11y_no_static_element_interactions (only passes on the keys of the buttons in it) -->
<div class={['pick', side]} style:z-index={partying() ? 0 : undefined} bind:this={box} onkeydown={key}>
  <button class="btn" aria-haspopup="menu" aria-expanded={open} aria-label="{t('f_kind')}: {name(value)}" onclick={() => (open = !open)}>
    {#if value}<i style="background:var(--{value === 'folder' ? 'folder-front' : value})"></i>{/if}{name(value)}
    <svg class={{ open }} viewBox="0 0 12 12" aria-hidden="true"><path d="M3 4.5 6 7.5l3-3" /></svg>
  </button>
  {#if open}
    <div class="menu" role="menu" aria-label={t('f_kind')} transition:pop {@attach start}>
      {#each options as [k, size] (k)}
        <button role="menuitemradio" aria-checked={value === k} tabindex="-1" onpointerenter={(e) => e.currentTarget.focus({ preventScroll: true })} onclick={() => choose(k)}>
          <svg class="tick" viewBox="0 0 12 12" aria-hidden="true">{#if value === k}<path d="M2.5 6.5 5 9l4.5-6" />{/if}</svg>
          <i style={k ? `background:var(--${k === 'folder' ? 'folder-front' : k})` : ''}></i>
          <span class="grow">{name(k)}</span>
          <span class="num size">{size === undefined ? '' : bytes(size)}</span>
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .pick { position: relative; z-index: 6; }
  .btn { display: flex; align-items: center; gap: 8px; padding-right: 12px; }
  i { width: 9px; height: 9px; border-radius: 50%; flex: none; }
  svg { width: 12px; flex: none; }
  path { fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .btn svg { opacity: 0.6; transition: transform 0.22s; }
  .btn .open { transform: rotate(180deg); }
  .menu { position: absolute; top: calc(100% + 7px); width: max-content; min-width: 262px; padding: 5px; border-radius: 13px; background: var(--sheet); box-shadow: 0 12px 40px rgb(0 0 0 / 0.26), 0 0 0 0.5px var(--edge); }
  .right .menu { right: 0; transform-origin: 100% 0; }
  .left .menu { left: 0; transform-origin: 0 0; }
  .menu button { width: 100%; display: flex; align-items: center; gap: 9px; border: 0; background: none; border-radius: 8px; padding: 6px 10px 6px 8px; text-align: left; font-size: var(--note); }
  .menu button:focus { outline: 0; background: var(--fill); }
  .size { color: var(--muted); padding-left: 22px; }
</style>
