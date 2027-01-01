<script lang="ts">
  import Page from '../lib/Page.svelte';
  import SummaryCard from '../lib/SummaryCard.svelte';
  import { IN_BYTES, LIST, type Achievement, type Group } from '../lib/achievements';
  import { bytes, count, date } from '../lib/format';
  import { t } from '../lib/i18n';
  import { goalOf, valueOf } from '../lib/progress';
  import { app, lang } from '../lib/state.svelte';

  let card = $state(false);
  const got = $derived(app.boot!.saved.achievements);
  const l = $derived(lang() === 'tr' ? 1 : 0);
  const GROUPS: Group[] = ['clean', 'scan', 'secret', 'dev'];
  const of = (g: Group) => LIST.filter(([, a]) => a.group === g);
  const done = (list: typeof LIST) => list.filter(([id]) => got[id]).length;
  const total = LIST.filter(([, a]) => a.group !== 'dev');

  function progress(goal: NonNullable<Achievement['goal']>) {
    const end = goalOf(goal);
    const now = Math.min(end, valueOf(goal[0]));
    const text = IN_BYTES.has(goal[0]) ? bytes : count;
    return { part: now / end, text: `${text(now)} / ${text(end)}` };
  }
</script>

<Page view="awards">
  {#snippet tools()}{#if app.boot!.saved.cleaned}<button class="btn" onclick={() => (card = true)}>{t('card')}</button>{/if}<span class="num muted">{t('awards_count', { n: done(total), m: total.length })}</span>{/snippet}
  <div class="scroll">
    {#each GROUPS as g (g)}
      {const list = $derived(of(g))}
      <h2>{t(`ag_${g}`)}<span class="num muted">{done(list)} / {list.length}</span>{#if g === 'dev'}<span class="muted">{t('ag_dev_sub')}</span>{/if}</h2>
      <ul>
        {#each list as [id, a] (id)}
          {const on = $derived(got[id])}
          {const open = $derived(on || g !== 'secret')}
          <li class={{ on }}>
            <span class="medal" aria-hidden="true"><svg viewBox="0 0 24 24">{#if on}<path d="M5 12.5l4.5 4.5L19 7.5" />{:else}<path d="M12 7v6M12 17v.01" />{/if}</svg></span>
            <span class="grow">
              <b>{open ? a.name[l] : t('secret')}</b>
              <span class="muted">{open ? a.how[l] : '???'}</span>
              {#if on}<span class="muted num small">{date(on)}</span>
              {:else if open && a.goal}
                {const p = $derived(progress(a.goal))}
                <span class="bar" aria-hidden="true"><i style="transform:scaleX({p.part})"></i></span>
                <span class="muted num small">{p.text}</span>
              {/if}
            </span>
          </li>
        {/each}
      </ul>
    {/each}
  </div>
</Page>
<SummaryCard open={card} onclose={() => (card = false)} />

<style>
  h2 { display: flex; align-items: baseline; gap: 10px; margin: 26px 0 12px; }
  h2:first-child { margin-top: 0; }
  h2 span { font: 400 var(--note) var(--ui); letter-spacing: 0; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(270px, 1fr)); gap: 10px; }
  li { display: flex; gap: 14px; align-items: center; background: var(--card); border-radius: 14px; padding: 14px; min-height: 92px; }
  li:not(.on) { background: none; border: 1px solid var(--line); }
  b { display: block; font: 600 var(--lead)/1.25 var(--display); }
  .grow > span { display: block; font-size: var(--note); }
  .grow > .small { font-size: var(--small); }
  .grow > .bar { height: 4px; margin: 8px 0 4px; border-radius: 2px; background: var(--raised); overflow: hidden; }
  .bar i { display: block; height: 100%; border-radius: 2px; background: var(--orange); transform-origin: left; }
  .medal { width: 44px; height: 44px; padding: 9px; border-radius: 12px; background: var(--raised); flex: none; }
  .on .medal { background: var(--pickle); }
  path { fill: none; stroke: var(--muted); stroke-width: 3; stroke-linecap: round; stroke-linejoin: round; }
  .on path { stroke: #141414; }
</style>
