<script lang="ts">
  /** First step of removing an app: choosing which parts to remove. */
  import AppIcon from './AppIcon.svelte';
  import CountUp from './CountUp.svelte';
  import { api, type Part, type What } from './api';
  import { bytes, shortPath } from './format';
  import { refusal, t, type Key } from './i18n';
  import { follow } from './motion';
  import { app, attempt, planApps, type Leaving } from './state.svelte';

  let { it, onclose }: { it: Leaving; onclose: () => void } = $props();
  const WHAT: Record<What, Key> = { app: 'a_app', program: 'a_app', data: 'a_dataset', cache: 'a_cache', logs: 'a_logs', state: 'a_state', agent: 'a_agent' };
  const sum = (p: Part[]) => p.reduce((s, x) => s + x.size, 0);
  /** One line per part type. Guessed (risky) parts get their own line, and every
   * leftover of a Windows program does, because each is judged by its place. */
  const lines = $derived.by(() => {
    const by = new Map<string, Part[]>();
    for (const p of it.parts) {
      const k = it.left ? p.path : `${p.what} ${p.risky}`;
      by.set(k, [...(by.get(k) ?? []), p]);
    }
    return [...by].map(([key, parts]) => ({ key, parts, what: parts[0]!.what, size: sum(parts) }))
      .sort((a, b) => Number(b.what === 'app') - Number(a.what === 'app') || b.size - a.size);
  });
  const mine = $derived(it.parts.filter((p) => it.picked.has(p.key)));
  const reveal = () => attempt(api.revealPart(it.parts[0]!.key));
</script>

<header>
  <AppIcon path={it.path} name={it.name.split('.').at(-1)} />
  <div class="grow">
    <h1 class="cut" title={it.name}>{it.name}</h1>
    <p class="muted">{it.note}</p>
  </div>
</header>

{#if it.locked}
  <p class="muted why">{it.locked === 'admin' ? t('a_admin') : refusal(it.locked)}</p>
  <button class="btn main big" onclick={reveal}>{t('reveal')}</button>
{:else}
  <ul>
    {#each lines as l, i (l.key)}
      {const on = $derived(l.parts.every((p) => it.picked.has(p.key)))}
      <li in:follow|global={i * 0.5}>
        <label class={{ on }} title={l.parts.map((p) => p.path).join('\n')}>
          <input type="checkbox" checked={on} onchange={(e) => { for (const p of l.parts) if (e.currentTarget.checked) it.picked.add(p.key); else it.picked.delete(p.key); }} />
          <span class="grow cut">{it.left ? shortPath(l.parts[0]!.path) : t(WHAT[l.what])}{#if !it.left && it.path && l.parts[0]!.risky}<small>{t(l.what === 'data' ? 'a_docs' : 'a_guess')}</small>{/if}</span>
          <span class="num">{bytes(l.size)}</span>
        </label>
      </li>
    {/each}
  </ul>
  <button class="btn main big num" disabled={!mine.length || app.planning} onclick={() => planApps(mine.map((p) => p.key))}><CountUp value={sum(mine)} text={(a) => t('a_remove', { a })} /></button>
  {#if it.left}<button class="btn quiet big" onclick={onclose}>{t('u_leave_rest')}</button>
  {:else}<button class="btn quiet big" onclick={reveal}>{t('reveal')}</button>{/if}
{/if}

<style>
  header { display: flex; align-items: center; gap: 14px; --icon: 68px; margin: -4px 0 14px -5px; }
  ul { list-style: none; margin: 0 -10px 18px; padding: 0; max-height: min(300px, 100vh - 330px); overflow: auto; }
  label { display: flex; align-items: center; gap: 13px; padding: 9px 10px; border-radius: 12px; color: var(--muted); transition: background 0.18s, color 0.2s; }
  label.on { color: var(--text); }
  label:hover { background: var(--hover); }
  small { font-size: var(--small); color: var(--muted); margin-left: 9px; }
  .why { margin-bottom: 20px; }
  .big { width: 100%; padding: 11px 16px; font-size: var(--lead); }
  .quiet { margin: 6px 0 -10px; }
</style>
