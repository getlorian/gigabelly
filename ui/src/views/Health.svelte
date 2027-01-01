<script lang="ts">
  import Dots from '../lib/Dots.svelte';
  import Page from '../lib/Page.svelte';
  import { api } from '../lib/api';
  import { checkup, isOld, type Level, type Part } from '../lib/checkup';
  import { bytes, count, date, diskName, percent } from '../lib/format';
  import { t } from '../lib/i18n';
  import { rise } from '../lib/motion';
  import { ledge } from '../lib/season.svelte';
  import { verdict } from '../lib/space';
  import { app, attempt, go, loadHealth, onMac } from '../lib/state.svelte';

  const MOODS = { good: 'glad', hint: 'asking', bad: 'guilty', unknown: 'innocent' } as const;
  const h = $derived(app.health);
  /** The system disk, which the report is about. */
  const disk = $derived(app.boot?.disks[0]);
  const space = $derived(disk ? verdict(disk.free, disk.total) : null);
  const now = Date.now() / 1000;
  const result = $derived(h && checkup(h, space, now));
  // Shows the last report at once and replaces it when the new one arrives.
  $effect(() => { loadHealth(); });

  let place = $state<HTMLElement>();
  $effect(() => {
    if (!place || !result) return;
    const here = place;
    app.place = here;
    app.part = MOODS[result.all];
    app.line = t(`h_say_${result.all}`);
    return () => {
      if (app.place === here) app.place = null;
      app.part = app.line = null;
    };
  });

  const tool = $derived(t(onMac() ? 'h_time_machine' : 'h_file_history'));
  function title(part: Part, level: Level) {
    if (part === 'space') return t(`v_${space!}`);
    if (part === 'backup' && level === 'hint') return t(h!.backup.on ? 'h_backup_old' : 'h_backup_off', { s: tool });
    if (part === 'drive') return t(`h_drive_${level}`);
    // Only the disk can be `bad`.
    const l = level === 'bad' ? 'hint' : level;
    return part === 'battery' ? t(`h_battery_${l}`) : t(l === 'good' ? 'h_backup_good' : 'h_backup_unknown', { s: tool });
  }
  function notes(part: Part, level: Level): string {
    if (part === 'space') return t('v_numbers', { p: diskName(disk!), a: bytes(disk!.free), u: percent(disk!.used / disk!.total) });
    if (part === 'drive') {
      const { wear, hours, errors } = h!.drive;
      return [
        level === 'good' ? '' : t(`h_drive_${level}_sub`),
        wear !== null && t('h_wear', { p: percent(wear / 100) }),
        hours !== null && t('h_hours', { n: count(hours) }),
        errors !== null && (errors ? t('h_errors', { n: count(errors) }) : t('h_no_errors')),
      ].filter(Boolean).join(' ');
    }
    if (part === 'battery') {
      const b = h!.battery!;
      return [b.percent !== null && t('h_left', { p: percent(b.percent / 100) }), b.cycles !== null && t('h_cycles', { n: count(b.cycles) }), level === 'hint' && t('h_battery_hint_sub')].filter(Boolean).join(' ');
    }
    const { on, last } = h!.backup;
    if (on) return last === null ? t('h_backup_no_date') : t(isOld(last, now) ? 'h_backup_old_sub' : 'h_backup_last', { d: date(last) });
    return t(on === null ? 'h_backup_unknown_sub' : 'h_backup_off_sub');
  }
</script>

<Page view="health">
  <div class="scroll">
    <div class="top">
      <div class="place" bind:this={place}></div>
      {#if result}<h2 in:rise>{t(`h_all_${result.all}`)}</h2>{:else}<Dots /><p class="muted">{t('h_reading')}</p>{/if}
    </div>
    {#if result}
      <ul class="group" in:rise {@attach ledge}>
        {#each result.parts as { part, level } (part)}
          <li>
            <svg class={level} viewBox="0 0 20 20" role="img" aria-label={t(`h_level_${level}`)}>
              <circle cx="10" cy="10" r="10" />
              {#if level === 'good'}<path d="M6 10.4l2.7 2.7L14 7.6" />{:else if level === 'unknown'}<path d="M6.5 10h7" />{:else}<path d="M10 5.4v5.4M10 14.2v.1" />{/if}
            </svg>
            <span class="grow"><b>{title(part, level)}</b><small class="muted">{notes(part, level)}</small></span>
            {#if part === 'backup' && level !== 'good'}<button class="btn" onclick={() => attempt(api.openBackupSettings())}>{t('h_backup_go')}</button>
            {:else if part === 'space' && level !== 'good'}<button class="btn" onclick={() => go('check')}>{t('win_go')}</button>{/if}
          </li>
        {/each}
      </ul>
      <p class="muted foot">{t('h_note')}</p>
    {/if}
  </div>
</Page>

<style>
  .top { display: flex; flex-direction: column; align-items: center; gap: 8px; padding-top: 44px; text-align: center; }
  .place { width: 150px; aspect-ratio: 1260 / 1180; }
  h2 { font-size: var(--question); font-weight: 400; letter-spacing: -0.025em; }
  .group { width: min(600px, 100%); margin: 24px auto 0; }
  li { display: flex; align-items: center; gap: 14px; padding: 14px 16px; }
  li:not(:last-child) { box-shadow: inset 0 -1px 0 var(--line); }
  li svg { width: 22px; flex: none; }
  circle { fill: var(--raised); }
  path { fill: none; stroke: #141414; stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
  .good circle { fill: var(--pickle); }
  .hint circle { fill: var(--orange); }
  .bad circle { fill: var(--danger); }
  .bad path { stroke: var(--ink-on-danger); }
  .unknown path { stroke: var(--muted); }
  b { display: block; font-weight: 600; }
  small { display: block; font-size: var(--note); user-select: text; -webkit-user-select: text; }
  .foot { width: min(600px, 100%); margin: 14px auto 0; font-size: var(--small); text-align: center; text-wrap: balance; }
</style>
