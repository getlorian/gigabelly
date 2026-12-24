<script lang="ts">
  /** One cleanup rule as a row that unfolds to list its locations. */
  import type { Suggestion } from './api';
  import { bytes, count, shortPath } from './format';
  import { ruleText, t } from './i18n';
  import { expand } from './motion';
  import { app } from './state.svelte';

  let { s, has, set }: { s: Suggestion; has: (id: number) => boolean; set: (ids: number[], on: boolean) => void } = $props();
  let open = $state(false);
  const n = $derived(s.items.filter(has).length);
  const text = $derived(ruleText(s.rule));
  const pickable = $derived(s.risk !== 'info');
  // If all entries share a name (e.g. "node_modules"), shows their parent paths instead.
  const sameName = $derived(s.details.length > 1 && s.details.every((d) => d.name === s.details[0]!.name));
</script>

<div class="rule">
  <div class="head">
    {#if pickable}
      <input type="checkbox" aria-label={text.name} checked={n === s.items.length} indeterminate={n > 0 && n < s.items.length} onchange={(e) => set(s.items, e.currentTarget.checked)} />
    {/if}
    <button aria-expanded={open} onclick={() => (open = !open)}>
      <span class="grow">
        {text.name}{#if s.items.length > 1}<span class="muted n">{t('places', { n: count(s.items.length) })}</span>{/if}
        <!-- Warnings are always visible. Notes on safe rules show only when unfolded. -->
        {#if s.risk !== 'safe'}<span class="muted note">{text.note}</span>{/if}
      </span>
      <span class="num muted">{bytes(s.size)}</span>
      <svg viewBox="0 0 12 12" class={{ open }} aria-hidden="true"><path d="M4 2.5 7.5 6 4 9.5" /></svg>
    </button>
  </div>
  {#if open}
    <div transition:expand>
      <ul class={{ pickable }}>
        {#if s.risk === 'safe'}<li class="muted first">{text.note}</li>{/if}
        {#each s.details as d (d.id)}
          <li>
            <!-- No context menu in the sheet: the menu is outside the dialog and unreachable. -->
            <label title="{d.place}/{d.name}" oncontextmenu={(e) => { e.preventDefault(); if (!app.review) app.menu = { x: e.clientX, y: e.clientY, item: d }; }}>
              {#if pickable}<input type="checkbox" checked={has(d.id)} onchange={(e) => set([d.id], e.currentTarget.checked)} />{/if}
              <span class="cut grow">{s.rule === 'recent_projects' ? `${shortPath(d.place)}/${d.name}` : sameName ? shortPath(d.place) : d.name}</span>
              <span class="num muted">{bytes(d.size)}</span>
            </label>
          </li>
        {/each}
        {#if s.items.length > s.details.length}<li class="muted">{t('m_more', { n: count(s.items.length - s.details.length) })}</li>{/if}
      </ul>
    </div>
  {/if}
</div>

<style>
  .rule:not(:last-child) { box-shadow: inset 0 -1px 0 var(--line); }
  .head { display: flex; align-items: center; gap: 14px; }
  .head button { flex: 1; min-width: 0; display: flex; align-items: center; gap: 12px; border: 0; background: none; padding: 13px 0; text-align: left; }
  .n { margin-left: 8px; font-size: var(--note); }
  .note { display: block; font-size: var(--small); user-select: text; -webkit-user-select: text; }
  svg { width: 11px; flex: none; transform: rotate(90deg); transition: transform 0.24s; }
  svg.open { transform: rotate(270deg); }
  path { fill: none; stroke: var(--muted); stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  ul { list-style: none; margin: 0; padding: 0 23px 14px 0; font-size: var(--note); }
  .pickable { padding-left: 34px; }
  .first { padding-bottom: 6px; }
  label { display: flex; align-items: center; gap: 12px; padding: 5px 0; }
  li input { width: 17px; height: 17px; }
</style>
