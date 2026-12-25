<script lang="ts">
  /**
   * Row for one file or folder. The icon turns into a checkbox on hover. A click
   * opens the folder if the page supports it, otherwise it unfolds the actions.
   */
  import FileIcon from './FileIcon.svelte';
  import { api, type Item } from './api';
  import { bytes, percent, shortPath } from './format';
  import { refusal, t } from './i18n';
  import { expand } from './motion';
  import { app, attempt, onMac, openInMap, openPlan, selection, toggle } from './state.svelte';

  let { item, note, share, quote, selectable = true, onopen, onunfold }: {
    item: Item; note?: string; share?: number; quote?: string; selectable?: boolean; onopen?: (i: Item) => void; onunfold?: (open: boolean) => void;
  } = $props();
  let open = $state(false);
  const tick = $derived(selectable && !item.locked);
  const enters = $derived(!!onopen && item.dir);
  const warm = () => (app.hot = item);
  const cool = () => { if (app.hot?.id === item.id) app.hot = null; };
  function menu(e: MouseEvent) {
    e.preventDefault();
    app.menu = { x: e.clientX, y: e.clientY, item };
  }
  function click() {
    if (enters) return onopen!(item);
    open = !open;
    onunfold?.(open);
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (everything in the menu is also a button or a shortcut) -->
<li class={{ on: selection.has(item.id) || app.menu?.item.id === item.id, any: selection.size > 0 && tick }} oncontextmenu={menu} onpointerenter={warm} onpointerleave={cool} onfocusin={warm}>
  <div class="row">
    <span class={['lead', { tick }]} title={item.locked ? refusal(item.locked) : ''}>
      <FileIcon kind={item.kind} />
      {#if tick}<input type="checkbox" aria-label={item.name} checked={selection.has(item.id)} onchange={() => toggle(item)} />{/if}
    </span>
    <button class="main" data-row aria-expanded={enters ? undefined : open} onclick={click}>
      <span class="grow">
        <span class="cut name">{item.name}</span>
        <span class="cut sub" title={item.place}>{note ?? shortPath(item.place)}</span>
      </span>
      {#if share !== undefined}
        <svg class="ring" viewBox="0 0 20 20" role="img" aria-label={percent(share)}>
          <circle cx="10" cy="10" r="7.5" /><circle cx="10" cy="10" r="7.5" class="part" pathLength="100" stroke-dasharray="{share * 100} 100" />
        </svg>
      {/if}
      <span class="num size">{bytes(item.size)}</span>
      <svg class={['chev', { open, down: !enters }]} viewBox="0 0 12 12" aria-hidden="true"><path d="M4 2.5 7.5 6 4 9.5" /></svg>
    </button>
  </div>
  {#if open}
    <div class="more" transition:expand>
      <div class="in">
        {#if quote}<p class="voice">“{quote}”</p>{/if}
        {#if note}<p class="path">{shortPath(item.place)}</p>{/if}
        {#if item.locked}<p class="path">{refusal(item.locked)}</p>{/if}
        <div class="acts">
          <button class="btn" onclick={() => (app.about = item)}>{t('about')}</button>
          {#if onMac()}<button class="btn" onclick={() => attempt(api.preview(item.id))}>{t('preview')}</button>{/if}
          <button class="btn" onclick={() => attempt(api.reveal(item.id))}>{t('reveal')}</button>
          {#if item.dir && app.view !== 'map'}<button class="btn" onclick={() => openInMap(item.id)}>{t('show_map')}</button>{/if}
          {#if !item.locked && selectable}<button class="btn" onclick={() => openPlan([item.id])}>{t('spit_plain')}…</button>{/if}
        </div>
      </div>
    </div>
  {/if}
</li>

<style>
  li { list-style: none; content-visibility: auto; contain-intrinsic-size: auto 57px; }
  .row { display: flex; align-items: center; gap: 12px; padding-left: 14px; transition: background 0.15s; }
  .row:hover { background: var(--hover); }
  .on .row { background: var(--hover); }
  .lead { position: relative; width: 34px; height: 34px; flex: none; }
  .lead > :global(svg) { transition: opacity 0.15s, transform 0.15s; }
  .lead input { position: absolute; inset: 7px; width: 20px; height: 20px; opacity: 0; transform: scale(0.7); transition: opacity 0.15s, transform 0.15s, background 0.15s; }
  .row:hover .tick input, .any .tick input, .lead input:focus-visible { opacity: 1; transform: none; }
  .row:hover .tick > :global(svg), .any .tick > :global(svg), .lead:focus-within > :global(svg) { opacity: 0; transform: scale(0.7); }
  .main { flex: 1; min-width: 0; display: flex; align-items: center; gap: 14px; border: 0; background: none; text-align: left; padding: 9px 14px 9px 0; }
  /* Separators start at the text, as in macOS lists. */
  li:not(:last-child) .main { box-shadow: inset 0 -1px 0 var(--line); }
  .name, .sub { display: block; }
  .sub { font-size: var(--small); color: var(--muted); }
  .size { min-width: 62px; text-align: right; color: var(--muted); }
  .ring { width: 18px; height: 18px; flex: none; transform: rotate(-90deg); }
  .ring circle { fill: none; stroke: var(--fill); stroke-width: 3.5; }
  .ring .part { stroke: var(--orange); }
  .chev { width: 11px; flex: none; transition: transform 0.24s; }
  .chev.down { transform: rotate(90deg); }
  .chev.down.open { transform: rotate(270deg); }
  .chev path { fill: none; stroke: var(--muted); stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .in { padding: 10px 14px 16px 60px; display: grid; gap: 8px; }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 2px; }
  .acts .btn { font-size: var(--note); padding: 5px 13px; }
</style>
