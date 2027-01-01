<script lang="ts">
  import CleanSheet from './lib/CleanSheet.svelte';
  import About from './lib/About.svelte';
  import ContextMenu from './lib/ContextMenu.svelte';
  import NavIcon from './lib/NavIcon.svelte';
  import ProblemButton from './lib/ProblemButton.svelte';
  import Roamer from './lib/Roamer.svelte';
  import Party from './lib/Party.svelte';
  import SelectionBar from './lib/SelectionBar.svelte';
  import Snow from './lib/Snow.svelte';
  import { toggleSnow, watchSeason, winter } from './lib/season.svelte';
  import Welcome from './lib/Welcome.svelte';
  import UpdateButton from './lib/UpdateButton.svelte';
  import Tabs from './lib/Tabs.svelte';
  import Toasts from './lib/Toasts.svelte';
  import { bytes } from './lib/format';
  import { dim, expand, pop, rise } from './lib/motion';
  import { raw, sectionName, t, tj } from './lib/i18n';
  import { press } from './lib/keys';
  import { api } from './lib/api';
  import { app, boot, go, isDark, jokes, lang, mainDisk, MENU, sectionOf, tabsOf, type View } from './lib/state.svelte';
  import { explain, note } from './lib/trouble';
  import { partying, watchBack, watchClock } from './lib/whims.svelte';
  import Apps from './views/Apps.svelte';
  import Awards from './views/Awards.svelte';
  import Boys from './views/Boys.svelte';
  import Check from './views/Check.svelte';
  import Clones from './views/Clones.svelte';
  import Diet from './views/Diet.svelte';
  import Forgotten from './views/Forgotten.svelte';
  import Fossils from './views/Fossils.svelte';
  import Health from './views/Health.svelte';
  import Map from './views/Map.svelte';
  import Prefs from './views/Prefs.svelte';
  import Report from './views/Report.svelte';
  import Startup from './views/Startup.svelte';
  import Toilet from './views/Toilet.svelte';
  import Weight from './views/Weight.svelte';

  /** Pages on which files can be selected. They share one selection. */
  const PICKING: View[] = ['check', 'map', 'boys', 'diet', 'forgotten', 'clones', 'fossils'];
  /** Before the first scan, the start page shows nothing but the choice of what to scan. */
  const tabs = $derived(app.view === 'check' && (!app.overview || app.scanning) ? [] : tabsOf(app.view));
  let failed = $state('');
  $effect(watchBack);
  $effect(watchClock);
  $effect(watchSeason);
  let corner = $state<HTMLElement>();
  boot().catch((e) => {
    console.warn(e);
    note(e);
    failed = String(e);
  });
  $effect(() => {
    document.documentElement.dataset.theme = isDark() ? 'dark' : 'light';
    document.documentElement.lang = lang();
  });
  // The menu bar and notifications are drawn outside this window and use its language.
  $effect(() => {
    if (!app.boot) return;
    const j = jokes();
    api.setTexts({
      scan: raw('w_scan'), open: raw('w_open'), quit: raw('w_quit'),
      leave_title: raw(j ? 'w_leave' : 'w_leave_plain'), leave_body: raw('w_leave_body'), leave_yes: raw('w_leave_yes'), leave_no: raw('w_leave_no'), free: raw('free'), percent: raw('w_percent'),
      full_other: raw('w_full_other'), full_other_body: raw('w_full_plain'),
      full_title: raw('w_full'), full_body: raw(j ? 'w_full_body' : 'w_full_plain'), full_more: raw('w_full_more'), full_trash: raw('w_full_trash'),
      grew_title: raw(j ? 'w_grew' : 'w_grew_plain'), grew_body: raw('w_grew_body'), grew_most: raw('w_grew_most'), jump_body: raw('w_jump_body'),
      failing_title: raw('w_failing'), failing_body: raw('w_failing_body'), backup_title: raw('w_backup'), backup_body: raw('w_backup_body'),
      update_title: raw('w_update'), update_body: raw('w_update_body'),
    }).catch(console.warn);
  });
  /** Suppresses the browser context menu, whose "Reload" entry has no use here. Text fields and paths keep it. */
  function noMenu(e: MouseEvent) {
    if (!(e.target as Element).closest('input:not([type=checkbox]), .path')) e.preventDefault();
  }
  const mac = navigator.userAgent.includes('Mac');
</script>

<svelte:window onkeydown={press} oncontextmenu={noMenu} />
{#if failed}
  {const e = $derived(explain(failed))}
  <div class="failed">
    <h1>{e.title}</h1>
    <p class="muted">{e.help}</p>
    <button class="btn main" onclick={() => location.reload()}>{t('restart')}</button>
    <ProblemButton />
  </div>
{:else if app.boot}
  {#if mac}<div class="drag" data-tauri-drag-region></div>{/if}
  {#if app.welcome}<Welcome />{:else}
  <div class={['shell', { mac }]}>
    <nav>
      <div class="logo">gigabelly
        {#if winter.here}
          {const label = $derived(t(winter.on ? 'snow_off' : 'snow_on'))}
          <button class={['flake', { on: winter.on }]} aria-pressed={winter.on} aria-label={label} title={label} onclick={toggleSnow} transition:dim>
            <svg viewBox="0 0 20 20" aria-hidden="true">{#each [0, 60, 120, 180, 240, 300] as a (a)}<path d="M10 10V2.2M7.9 3.6 10 5.7l2.1-2.1" transform="rotate({a} 10 10)" />{/each}</svg>
          </button>
        {/if}
      </div>
      <ul>
        {#each MENU as v (v)}
          <li><button class={{ on: sectionOf(app.view) === v }} aria-current={sectionOf(app.view) === v ? 'page' : undefined} onclick={() => go(v)}><NavIcon {v} /><span>{sectionName(v)}</span></button></li>
        {/each}
      </ul>
      {#if app.boot.update && !app.toasts.some((x) => x.update)}
        <div transition:expand><UpdateButton class="news" /></div>
      {/if}
      {#if app.view !== 'check'}
        <div class="mini" transition:dim>
          <div class="corner" bind:this={corner}></div>
          {#if mainDisk()}<span class={['muted num', { away: app.place || app.perch }]}>{t('free', { a: bytes(mainDisk()!.free) })}</span>{/if}
        </div>
      {/if}
    </nav>
    <main>
      {#if tabs.length}<div class="tabs" transition:expand><Tabs pages={tabs} /></div>{/if}
      {#key app.view}<div class="view" in:rise>
      {#if app.view === 'check'}<Check />
      {:else if app.view === 'map'}<Map />
      {:else if app.view === 'boys'}<Boys />
      {:else if app.view === 'clones'}<Clones />
      {:else if app.view === 'diet'}<Diet />
      {:else if app.view === 'forgotten'}<Forgotten />
      {:else if app.view === 'health'}<Health />
      {:else if app.view === 'apps'}<Apps />
      {:else if app.view === 'startup'}<Startup />
      {:else if app.view === 'fossils'}<Fossils />
      {:else if app.view === 'weight'}<Weight />
      {:else if app.view === 'toilet'}<Toilet />
      {:else if app.view === 'report'}<Report />
      {:else if app.view === 'awards'}<Awards />
      {:else}<Prefs />{/if}
      </div>{/key}
      {#if PICKING.includes(app.view) && !app.scanning}<SelectionBar />{/if}
    </main>
  </div>
  {/if}
  {#if app.view !== 'check'}<Roamer {corner} />{/if}
  {#if winter.here}<Snow on={winter.on} />{/if}
  {#if partying()}<Party />{/if}
  <CleanSheet />
  <About />
  {#if app.menu}{#key app.menu}<ContextMenu {...app.menu} />{/key}{/if}
  {#if app.hover}
    <div class="drop" transition:dim><p transition:pop|global>{tj('drop', 'drop_plain')}</p></div>
  {/if}
  {#if !app.welcome}<Toasts />{/if}
{/if}

<style>
  .failed { height: 100%; display: grid; place-content: center; justify-items: center; gap: 8px; padding: 40px; text-align: center; }
  .failed .btn { margin-top: 14px; }
  .shell { display: grid; grid-template-columns: 216px 1fr; height: 100%; }
  .drag { position: fixed; inset: 0 0 auto 0; height: 30px; z-index: 5; }
  nav { display: flex; flex-direction: column; padding: 22px 12px 16px; border-right: 1px solid var(--line); min-height: 0; overflow: auto; }
  .mac nav { padding-top: 46px; }
  .logo { position: relative; font: 500 23px/1 var(--logo); color: var(--orange); padding: 0 10px 14px; letter-spacing: -0.01em; }
  .flake { position: absolute; right: 4px; top: -4px; width: 30px; height: 30px; display: grid; place-items: center; border: 0; padding: 0; border-radius: 50%; background: none; color: var(--muted); opacity: 0.6; transition: background 0.18s, color 0.18s, opacity 0.18s; }
  .flake:hover { background: var(--fill); opacity: 1; }
  .flake.on { color: var(--text); opacity: 1; }
  .flake svg { width: 17px; fill: none; stroke: currentColor; stroke-width: 1.3; stroke-linecap: round; stroke-linejoin: round; transition: transform 0.5s cubic-bezier(0.3, 1.4, 0.5, 1); }
  .flake.on svg { transform: rotate(60deg); }
  ul { list-style: none; margin: 0 0 9px; padding: 0; }
  li button { width: 100%; display: flex; align-items: center; gap: 11px; text-align: left; border: 0; background: none; border-radius: 10px; padding: 8px 10px; color: var(--muted); line-height: 1.3; transition: background 0.18s, color 0.18s; }
  li + li { margin-top: 2px; }
  li button:hover { color: var(--text); }
  li button.on { color: var(--text); background: var(--fill); }
  nav :global(.news) { width: 100%; border: 0; border-radius: 10px; padding: 7px 10px; text-align: left; font-size: var(--note); background: var(--pickle); color: #1d2a05; transition: filter 0.18s; }
  nav :global(.news:hover:enabled) { filter: brightness(1.05); }
  .mini { margin: auto auto 0; width: 92px; text-align: center; font-size: var(--small); }
  .corner { aspect-ratio: 1260 / 1180; }
  .mini span { transition: opacity 0.25s; }
  .away { opacity: 0; }
  .drop { position: fixed; inset: 0; z-index: 40; display: grid; place-items: center; background: color-mix(in srgb, var(--bg) 78%, transparent); pointer-events: none; }
  .drop p { padding: 46px 58px; border-radius: 26px; border: 2px dashed var(--orange); background: var(--sheet); font: 500 var(--title) var(--display); }
  .view { flex: 1; min-height: 0; }
  .tabs { flex: none; }
  main { display: flex; flex-direction: column; min-width: 0; min-height: 0; overflow: hidden; }
</style>
