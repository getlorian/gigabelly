<script lang="ts">
  import NotYet from '../lib/NotYet.svelte';
  import Page from '../lib/Page.svelte';
  import { api, type Weigh } from '../lib/api';
  import { bytes, count, dateTime, shortPath } from '../lib/format';
  import { t } from '../lib/i18n';
  import { dim, expand } from '../lib/motion';
  import { app, attempt, openInMap } from '../lib/state.svelte';

  let data = $state.raw<Weigh | null>(null);
  $effect(() => {
    void app.rev;
    attempt(api.history()).then((r) => (data = r ?? null));
  });
  let w = $state(0);
  const h = 230;
  const pad = { l: 74, r: 16, t: 14, b: 26 };
  let at = $state(-1);
  let table = $state(false);

  const pts = $derived(data?.points ?? []);
  const scale = $derived.by(() => {
    const v = pts.map((p) => p.size);
    let [lo, hi] = [Math.min(...v), Math.max(...v)];
    const room = Math.max((hi - lo) * 0.15, hi * 0.01);
    [lo, hi] = [Math.max(0, lo - room), hi + room];
    const t0 = pts[0]?.ts ?? 0;
    const span = Math.max(1, (pts.at(-1)?.ts ?? 1) - t0);
    return {
      lo, hi,
      x: (ts: number) => pad.l + ((ts - t0) / span) * (w - pad.l - pad.r),
      y: (s: number) => pad.t + (1 - (s - lo) / (hi - lo)) * (h - pad.t - pad.b),
    };
  });
  const line = $derived(pts.map((p, i) => `${i ? 'L' : 'M'}${scale.x(p.ts)} ${scale.y(p.size)}`).join(''));
  function move(e: MouseEvent) {
    let best = 0;
    pts.forEach((p, i) => Math.abs(scale.x(p.ts) - e.offsetX) < Math.abs(scale.x(pts[best]!.ts) - e.offsetX) && (best = i));
    at = best;
  }
  const signed = (n: number) => (n > 0 ? '+' : '−') + bytes(Math.abs(n));
</script>

<Page view="weight">
  {#if data && !pts.length}<NotYet />{:else}
  <div class="scroll">
    {#if pts.length}
      <p class="path">{data!.root}</p>
      {#if pts.length === 1}
        <p class="figure num">{bytes(pts[0]!.size)}</p>
        <p class="muted">{t('weight_one')}</p>
      {:else}
        <div class="chart" bind:clientWidth={w}>
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <svg width={w} height={h} onmousemove={move} onmouseleave={() => (at = -1)}>
            {#each [0, 0.5, 1] as f (f)}
              {const v = $derived(scale.lo + (scale.hi - scale.lo) * f)}
              <line x1={pad.l} x2={w - pad.r} y1={scale.y(v)} y2={scale.y(v)} class="grid" />
              <text x={pad.l - 10} y={scale.y(v) + 4} text-anchor="end">{bytes(v)}</text>
            {/each}
            <text x={pad.l} y={h - 6}>{dateTime(pts[0]!.ts)}</text>
            <text x={w - pad.r} y={h - 6} text-anchor="end">{dateTime(pts.at(-1)!.ts)}</text>
            <path d={line} />
            {#if at >= 0 && pts[at]}
              {const p = $derived(pts[at]!)}
              <line x1={scale.x(p.ts)} x2={scale.x(p.ts)} y1={pad.t} y2={h - pad.b} class="cross" />
            {/if}
            {#each pts as p, i (p.ts)}
              {#if pts.length < 40 || i === at || i === pts.length - 1}<circle cx={scale.x(p.ts)} cy={scale.y(p.size)} r={i === at ? 6 : 4} />{/if}
            {/each}
          </svg>
          {#if at >= 0 && pts[at]}
            {const p = $derived(pts[at]!)}
            <div class="tip" transition:dim style="left:{Math.min(Math.max(scale.x(p.ts), 90), w - 90)}px;top:{Math.max(0, scale.y(p.size) - 66)}px">
              <b class="num">{bytes(p.size)}</b><span class="muted">{dateTime(p.ts)}</span>
            </div>
          {/if}
        </div>
        <h2>{t('weight_changes')}</h2>
        {#if data!.changes.length}
          <table>
            <tbody>
              {#each data!.changes as c (c.path)}
                {const d = $derived(c.after - c.before)}
                <tr><td><b>{#if c.id !== null}<button class="link" onclick={() => openInMap(c.id!)}>{c.name}</button>{:else}{c.name}{/if}</b><small class="path muted">{shortPath(c.path)}</small></td><td class="num muted">{bytes(c.before)} → {bytes(c.after)}</td><td class={['num', { up: d > 0, down: d < 0 }]}>{signed(d)}</td></tr>
              {/each}
            </tbody>
          </table>
        {:else}<p class="muted">{t('weight_same')}</p>{/if}
        <button class="btn table" aria-expanded={table} onclick={() => (table = !table)}>{t('details', { n: pts.length })}</button>
        {#if table}<div transition:expand>
          <table>
            <thead><tr><th>{t('weight_date')}</th><th>{t('weight_size')}</th><th>{t('weight_files')}</th></tr></thead>
            <tbody>{#each [...pts].reverse() as p (p.ts)}<tr><td>{dateTime(p.ts)}</td><td class="num">{bytes(p.size)}</td><td class="num">{count(p.files)}</td></tr>{/each}</tbody>
          </table>
        </div>{/if}
      {/if}
    {/if}
  </div>
  {/if}
</Page>

<style>
  .tip { transition: left 0.15s, top 0.15s; }
  .chart { position: relative; margin: 14px 0 26px; }
  svg { display: block; }
  text { font: var(--small) var(--ui); fill: var(--muted); }
  .grid { stroke: var(--line); }
  .cross { stroke: var(--muted); stroke-dasharray: 3 3; }
  path { fill: none; stroke: var(--orange); stroke-width: 2; stroke-linejoin: round; }
  circle { fill: var(--orange); stroke: var(--bg); stroke-width: 2; }
  .tip { position: absolute; transform: translateX(-50%); pointer-events: none; display: grid; text-align: center; background: var(--raised); border: 1px solid var(--line); border-radius: 9px; padding: 5px 12px; white-space: nowrap; font-size: var(--small); }
  table { width: 100%; border-collapse: collapse; margin-top: 8px; }
  td, th { padding: 7px 0 7px 18px; border-top: 1px solid var(--line); text-align: right; }
  td:first-child, th:first-child { text-align: left; padding-left: 0; word-break: break-all; }
  th { color: var(--muted); font-weight: 500; }
  td b { font-weight: 500; }
  td small { display: block; font-size: var(--small); }
  .link { border: 0; background: none; padding: 0; color: inherit; font: inherit; }
  .link:hover { text-decoration: underline; }
  .up { color: var(--bad-text); }
  .down { color: var(--good-text); }
  .table { margin-top: 20px; }
</style>
