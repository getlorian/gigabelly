<script lang="ts">
  import FileIcon from '../lib/FileIcon.svelte';
  import NotYet from '../lib/NotYet.svelte';
  import Page from '../lib/Page.svelte';
  import { api, type Weigh } from '../lib/api';
  import { bytes, count, date, dateTime, placeName, shortPath } from '../lib/format';
  import { forecast, t } from '../lib/i18n';
  import { expand, rise } from '../lib/motion';
  import { app, attempt, gigabyte, openInMap } from '../lib/state.svelte';

  let data = $state.raw<Weigh | null>(null);
  $effect(() => {
    void app.rev;
    attempt(api.history()).then((r) => (data = r ?? null));
  });
  let w = $state(0);
  const h = 220;
  const pad = { l: 5, r: 74, t: 12, b: 30 };
  /** Index of the point under the pointer, or -1. */
  let at = $state(-1);
  let table = $state(false);

  const pts = $derived(data?.points ?? []);
  const last = $derived(pts.at(-1));
  const shown = $derived(pts[at] ?? last);
  const soon = $derived(app.overview?.disk && data?.root === app.overview.root ? forecast(pts, app.overview.disk.free) : '');

  const scale = $derived.by(() => {
    const v = pts.map((p) => p.size);
    let [lo, hi] = [Math.min(...v), Math.max(...v)];
    const room = Math.max((hi - lo) * 0.12, hi * 0.01);
    [lo, hi] = [Math.max(0, lo - room), hi + room];
    const t0 = pts[0]?.ts ?? 0;
    const span = Math.max(1, (last?.ts ?? 1) - t0);
    return {
      lo, hi,
      x: (ts: number) => pad.l + ((ts - t0) / span) * (w - pad.l - pad.r),
      y: (s: number) => pad.t + (1 - (s - lo) / (hi - lo)) * (h - pad.t - pad.b),
    };
  });
  /** Two to four round values within the scale, in the unit that `bytes` shows. */
  const ticks = $derived.by(() => {
    const { lo, hi } = scale;
    const base = Math.round(Math.cbrt(gigabyte()));
    const unit = base ** Math.floor(Math.log(Math.max(hi, 1)) / Math.log(base));
    const rough = (hi - lo) / unit / 3;
    const ten = 10 ** Math.floor(Math.log10(rough));
    const step = ([1, 2, 5, 10].find((n) => n * ten >= rough) ?? 10) * ten * unit;
    const first = Math.ceil(lo / step);
    return Array.from({ length: Math.floor(hi / step) - first + 1 }, (_, i) => (first + i) * step);
  });
  /** Cubic curve through all points that never goes above or below its neighbors (Fritsch-Carlson). */
  const line = $derived.by(() => {
    const p = pts.map((q) => [scale.x(q.ts), scale.y(q.size)] as const);
    const slope = p.slice(1).map(([x, y], i) => (y - p[i]![1]) / Math.max(0.01, x - p[i]![0]));
    const tangent = p.map((_, i) => {
      const [a, b] = [slope[i - 1] ?? slope[i] ?? 0, slope[i] ?? slope[i - 1] ?? 0];
      return a * b <= 0 ? 0 : (2 * a * b) / (a + b);
    });
    return p.map(([x, y], i) => {
      if (!i) return `M${x} ${y}`;
      const [x0, y0] = p[i - 1]!;
      const d = (x - x0) / 3;
      return `C${x0 + d} ${y0 + tangent[i - 1]! * d} ${x - d} ${y - tangent[i]! * d} ${x} ${y}`;
    }).join('');
  });
  function move(e: PointerEvent) {
    let best = 0;
    pts.forEach((p, i) => Math.abs(scale.x(p.ts) - e.offsetX) < Math.abs(scale.x(pts[best]!.ts) - e.offsetX) && (best = i));
    at = best;
  }
  const signed = (n: number) => (n > 0 ? '+' : n < 0 ? '−' : '') + bytes(Math.abs(n));
</script>

<Page view="weight">
  {#if data && !last}<NotYet />{:else if data && last && shown}
  <div class="scroll" in:rise>
    <p class="muted cut">{placeName(data.root ?? '')}</p>
    <p class="figure num">{bytes(shown.size)}</p>
    {#if pts.length === 1}
      <p class="muted">{t('weight_one')}</p>
    {:else}
      <p class="muted num">{at >= 0 ? dateTime(shown.ts) : t('weight_since', { a: signed(last.size - pts[0]!.size), d: date(pts[0]!.ts) })}</p>
      <div class="chart" bind:clientWidth={w}>
        {#if w}
          <!-- The table below has the same numbers. -->
          <svg width={w} height={h} role="img" aria-label={t('weight_all', { n: pts.length })} onpointermove={move} onpointerleave={() => (at = -1)}>
            {#each ticks as v (v)}
              <line x1={pad.l} x2={w - pad.r} y1={scale.y(v)} y2={scale.y(v)} class="grid" />
              <text x={w} y={scale.y(v) + 4} text-anchor="end">{bytes(v)}</text>
            {/each}
            <text x={pad.l} y={h - 4}>{date(pts[0]!.ts)}</text>
            <text x={w - pad.r} y={h - 4} text-anchor="end">{date(last.ts)}</text>
            {#if at >= 0}<line x1={scale.x(shown.ts)} x2={scale.x(shown.ts)} y1={pad.t} y2={h - pad.b} class="cross" />{/if}
            <path d={line} />
            <circle cx={scale.x(shown.ts)} cy={scale.y(shown.size)} r="5" />
          </svg>
        {/if}
      </div>
      {#if soon}<p class="muted soon">{soon}</p>{/if}

      <h2>{t('weight_changes')}</h2>
      {#if data.changes.length}
        <ul class="group">
          {#each data.changes as c (c.path)}
            {const d = $derived(c.after - c.before)}
            <li><button disabled={c.id === null} onclick={() => openInMap(c.id!)}>
              <span class="icon"><FileIcon kind="folder" /></span>
              <span class="grow text"><span class="cut">{c.name}</span><span class="cut sub" title={c.path}>{shortPath(c.path)}</span></span>
              <span class="num end"><span class={d > 0 ? 'up' : 'down'}>{signed(d)}</span><span class="sub">{bytes(c.after)}</span></span>
            </button></li>
          {/each}
        </ul>
      {:else}<p class="muted">{t('weight_same')}</p>{/if}

      <button class="btn quiet all" aria-expanded={table} onclick={() => (table = !table)}>{t('weight_all', { n: count(pts.length) })}</button>
      {#if table}<div transition:expand>
        <table class="group">
          <thead><tr><th>{t('weight_date')}</th><th>{t('weight_files')}</th><th>{t('weight_size')}</th></tr></thead>
          <tbody>{#each [...pts].reverse() as p (p.ts)}<tr><td>{dateTime(p.ts)}</td><td class="num muted">{count(p.files)}</td><td class="num">{bytes(p.size)}</td></tr>{/each}</tbody>
        </table>
      </div>{/if}
    {/if}
  </div>
  {/if}
</Page>

<style>
  .chart { margin: 26px 0 0; }
  svg { display: block; }
  text { font: var(--small) var(--ui); fill: var(--muted); font-variant-numeric: tabular-nums; }
  .grid { stroke: var(--line); }
  .cross { stroke: var(--muted); }
  path { fill: none; stroke: var(--orange); stroke-width: 2; stroke-linecap: round; }
  circle { fill: var(--orange); stroke: var(--bg); stroke-width: 2; }
  svg * { pointer-events: none; }
  .soon { margin-top: 14px; }
  h2 { margin: 36px 0 12px; }
  li button { display: flex; align-items: center; gap: 12px; width: 100%; border: 0; background: none; padding: 0 0 0 14px; text-align: left; transition: background 0.15s; }
  li button:enabled:hover { background: var(--hover); }
  .icon { width: 34px; height: 34px; flex: none; }
  .text, .end { padding: 9px 0; }
  .end { padding: 9px 16px 9px 0; text-align: right; }
  /* Separators start at the text, as in the other lists. */
  li:not(:last-child) :is(.text, .end) { box-shadow: inset 0 -1px 0 var(--line); }
  .text { margin-right: -12px; }
  .text > span, .end > span { display: block; }
  .sub { font-size: var(--small); color: var(--muted); }
  .up { color: var(--bad-text); }
  .down { color: var(--good-text); }
  .all { margin: 16px 0 8px; padding-left: 4px; }
  table { border-collapse: collapse; }
  td, th { padding: 9px 16px; text-align: right; }
  tr + tr td { border-top: 1px solid var(--line); }
  td:first-child, th:first-child { text-align: left; }
  th { color: var(--muted); font-weight: 400; font-size: var(--small); }
</style>
