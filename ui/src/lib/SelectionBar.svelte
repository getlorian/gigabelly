<script lang="ts">
  /** What is selected, on whichever page it was. Unfolds to a list. */
  import { api, type Basket } from './api';
  import { bytes, count, shortPath } from './format';
  import { t, tj } from './i18n';
  import { expand } from './motion';
  import { bait } from './whims.svelte';
  import { app, attempt, openPlan, selectedSize, selection } from './state.svelte';

  /** There is another disk with room on it. */
  let elsewhere = $state(false);
  const any = $derived(selection.size > 0);
  $effect(() => {
    void app.rev;
    if (any) attempt(api.moveTargets()).then((d) => (elsewhere = !!d?.length));
    else open = false;
  });

  let open = $state(false);
  /** The answer, and which ids it was asked for. */
  let basket = $state.raw<(Basket & { asked: Set<number> }) | null>(null);
  let request = 0;
  $effect(() => {
    void app.rev;
    const ids = [...selection.keys()];
    const mine = ++request;
    if (!ids.length || !app.overview) return;
    // Fails only if a new scan has just replaced this one, which also clears the selection.
    api.basket(ids, app.overview.scan).then((b) => { if (mine === request) basket = { ...b, asked: new Set(ids) }; }, console.warn);
  });
  // A folder and a file inside it can both be selected and must not count twice.
  const items = $derived((basket?.items ?? []).filter((i) => selection.has(i.id)));
  const known = $derived(!!basket && [...selection.keys()].every((id) => basket!.asked.has(id)));
  const size = $derived(known ? items.reduce((s, i) => s + i.size, 0) : Math.min(selectedSize(), app.overview?.size ?? Infinity));
</script>

{#if selection.size}
  <div class="hold" transition:expand>
    {#if open}
      <ul class="group" transition:expand>
        {#each items as i (i.id)}
          <li transition:expand>
            <span class="grow"><span class="cut">{i.name}</span><span class="cut muted">{shortPath(i.place)}</span></span>
            <span class="num muted">{bytes(i.size)}</span>
            <button class="btn quiet" onclick={() => selection.delete(i.id)}>{t('unpick')}</button>
          </li>
        {/each}
      </ul>
    {/if}
    <div class="bar">
      <span class="num">{bytes(size)}</span>
      <button class="which grow" aria-expanded={open} onclick={() => (open = !open)}>
        {t('selected', { n: count(selection.size) })}<svg viewBox="0 0 12 12" class={{ open }} aria-hidden="true"><path d="M2.5 7.5 6 4l3.5 3.5" /></svg>
      </button>
      <button class="btn quiet" onclick={() => selection.clear()}>{t('clear')}</button>
      {#if elsewhere}<button class="btn" disabled={app.planning} onclick={() => (app.moving = { ids: [...selection.keys()], size, running: false })}>{t('mv_button')}</button>{/if}
      <button class="btn main" {@attach bait} disabled={app.planning} onclick={() => openPlan([...selection.keys()])}>{tj('spit', 'spit_plain')}</button>
    </div>
  </div>
{/if}

<style>
  .hold { flex: none; padding: 0 32px; }
  .bar { display: flex; align-items: center; gap: 12px; padding: 10px 10px 10px 20px; margin: 10px 0 20px; background: var(--card); border-radius: 99px; }
  .which { display: flex; align-items: center; gap: 6px; border: 0; background: none; padding: 0; color: var(--muted); text-align: left; transition: color 0.15s; }
  .which:hover { color: var(--text); }
  svg { width: 11px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; transition: transform 0.24s; }
  svg.open { transform: rotate(180deg); }
  ul { margin-top: 10px; max-height: min(240px, 34vh); overflow: auto; }
  li { display: flex; align-items: center; gap: 12px; padding: 6px 6px 6px 20px; }
  li .grow { min-width: 0; }
  li .cut { display: block; }
  li .cut + .cut { font-size: var(--small); }
</style>
