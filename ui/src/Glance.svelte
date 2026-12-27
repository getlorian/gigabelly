<script lang="ts">
  /**
   * The small window at the menu bar icon. The system draws the glass behind it, so the
   * page itself is transparent. It can scan. Everything else happens in the main window.
   */
  import { onMount, tick } from 'svelte';
  import { cubicOut } from 'svelte/easing';
  import { Tween } from 'svelte/motion';
  import { listen } from '@tauri-apps/api/event';
  import { api, inApp, type Boot, type Glimpse, type Visit } from './lib/api';
  import { bytes, daysAgo, diskName, percent, splitBytes } from './lib/format';
  import { t, tj } from './lib/i18n';
  import { numberMs } from './lib/motion';
  import NavIcon from './lib/NavIcon.svelte';
  import { app, isDark, lang, settings, trashSize } from './lib/state.svelte';
  import { brief } from './lib/trouble';
  import { MASCOTS, moodFor } from './mascot';

  let it = $state.raw<Glimpse | null>(null);
  /** Bytes in the trash. Read separately, because a full trash takes a moment to measure. */
  let binned = $state(0);
  let page = $state<HTMLElement>();
  /** The contents move in when this becomes true. */
  let open = $state(false);
  /** Bytes read so far, or null while this window does not scan. */
  let read = $state<number | null>(null);
  let problem = $state('');

  const scanning = $derived(read !== null);
  const full = $derived(it?.disk ? it.disk.used / it.disk.total : 0);
  const spare = $derived(it?.disk && it.spare ? Math.min(it.spare, it.disk.used) / it.disk.total : 0);
  /** Compared with the previous scan of the same place. */
  const done = $derived(it?.size ? Math.min(1, (read ?? 0) / it.size) : 0);
  const Shape = $derived(it && (MASCOTS[settings().mascot] ?? MASCOTS.belly!).component);
  const number = Tween.of(() => read ?? it?.disk?.free ?? 0, { duration: numberMs(), easing: cubicOut });
  const big = $derived(splitBytes(number.current));

  async function load(show: boolean) {
    try {
      const g = await api.glance();
      // Formats and texts read the settings from here. Nothing in this window uses the rest.
      app.boot = { os: g.os, disks: g.disk ? [g.disk] : [], saved: { settings: g.settings } } as unknown as Boot;
      it = g;
    } catch (e) {
      console.warn(e);
    }
    await tick();
    if (page) await api.glanceFit(page.offsetHeight, show).catch(console.warn);
    if (show) open = true;
    binned = await trashSize();
    await tick();
    if (page) await api.glanceFit(page.offsetHeight, false).catch(console.warn);
  }
  async function scan() {
    if (scanning) return api.cancel();
    read = 0;
    problem = '';
    try {
      // A last message can arrive after the scan has ended.
      await api.glanceScan((n) => { if (scanning) read = n; });
    } catch (e) {
      problem = brief(e);
    }
    read = null;
    await load(false);
  }
  const go = (v: Visit) => api.glanceGo(v).catch(console.warn);

  $effect(() => {
    document.documentElement.dataset.theme = isDark() ? 'dark' : 'light';
    document.documentElement.dataset.os = it?.os;
    document.documentElement.lang = lang();
  });
  onMount(() => {
    load(true);
    if (!inApp) return;
    const heard = [
      listen('glance', () => { problem = ''; load(true); }),
      listen('rescanned', () => load(false)),
    ];
    const closed = () => (open = false);
    addEventListener('blur', closed);
    return () => {
      removeEventListener('blur', closed);
      heard.forEach((h) => h.then((stop) => stop()));
    };
  });
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape') api.glanceClose(); }} oncontextmenu={(e) => e.preventDefault()} />
{#if it}
  <main bind:this={page} class={{ open }}>
    <header>
      <div class="belly"><Shape fullness={full} mood={scanning ? 'scanning' : moodFor(full)} /></div>
      <div class="grow">
        <p class="big num">{big[0]}<small>{big[1]} {t(scanning ? 'g_read' : 'g_free')}</small></p>
        <p class="sub" aria-live="polite">
          {#if problem}{problem}
          {:else if scanning}{tj('g_reading', 'g_reading_plain')}
          {:else}{t('g_full', { p: percent(full) })} · {it.scanned ? t('g_scanned', { d: daysAgo(it.scanned) }) : t('g_never')}{/if}
        </p>
      </div>
    </header>

    <div class="bar" role="meter" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.floor((scanning ? done : full) * 100)} aria-label={scanning ? t('g_reading_plain') : t('g_full', { p: percent(full) })}>
      <span class="used" style:width="{(scanning ? done : full - spare) * 100}%"></span>
      <span class="spare" style:width="{scanning ? 0 : spare * 100}%"></span>
    </div>

    {#if it.spare}
      <button class="clean" disabled={scanning} onclick={() => go('room')}><span class="grow num">{t('g_spare', { a: bytes(it.spare) })}</span><b>{t('g_look')}</b></button>
    {/if}

    {#if binned >= 1e9}
      <button class="tile line" onclick={() => go('toilet')}><span class="grow">{t('trash_waits', { a: bytes(binned) })}</span><span class="sub">{t('g_look')}</span></button>
    {/if}

    {#if it.grown.length}
      <button class="tile grown" disabled={scanning} onclick={() => go('weight')}>
        <span class="line sub"><span class="grow">{t('g_more')}</span>{#if it.more > 0}<span class="num">+{bytes(it.more)}</span>{/if}</span>
        {#each it.grown as [name, size] (name)}
          <span class="line"><span class="grow cut">{name}</span><span class="num">+{bytes(size)}</span></span>
        {/each}
      </button>
    {/if}

    {#if it.others.length}
      <div class="tile">
        {#each it.others as d (d.mount)}
          <span class="line"><span class="grow cut">{diskName(d)}</span><span class="num sub">{t('free', { a: bytes(d.free) })}</span></span>
        {/each}
      </div>
    {/if}

    <nav>
      {#if it.scanned}
        <button class="tile" disabled={it.busy && !scanning} onclick={scan}>
          <svg viewBox="0 0 20 20" aria-hidden="true"><path d={scanning ? 'M7 5.5h6A1.5 1.5 0 0 1 14.5 7v6a1.5 1.5 0 0 1-1.5 1.5H7A1.5 1.5 0 0 1 5.5 13V7A1.5 1.5 0 0 1 7 5.5' : 'M16 10a6 6 0 1 1-1.8-4.3M16 3.5v3h-3'} /></svg>{t(scanning ? 'g_stop' : 'g_again')}
        </button>
      {/if}
      <button class="tile" onclick={() => go('apps')}><NavIcon v="apps" />{t('g_apps')}</button>
      <button class="tile" onclick={() => go('toilet')}><NavIcon v="toilet" />{t(it.os === 'windows' ? 'g_bin' : 'g_trash')}</button>
      <button class="tile" onclick={() => go('check')}><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M8 4H4.5v11.5H16V12M11.5 4H16v4.5M16 4l-6 6" /></svg>{t('g_open')}</button>
    </nav>
  </main>
{/if}

<style>
  /* Tiles are a second, thinner layer on the glass: a translucent fill with a bright upper edge. */
  :global(:root) { --pane: rgb(255 255 255 / 0.42); --pane-on: rgb(255 255 255 / 0.68); --rim: rgb(255 255 255 / 0.65); --veil: rgb(255 255 255 / 0.1); --quiet: rgb(20 16 10 / 0.66); --track: rgb(0 0 0 / 0.1); }
  :global(:root[data-theme='dark']) { --pane: rgb(255 255 255 / 0.08); --pane-on: rgb(255 255 255 / 0.15); --rim: rgb(255 255 255 / 0.16); --veil: rgb(0 0 0 / 0.16); --quiet: rgb(255 255 255 / 0.68); --track: rgb(255 255 255 / 0.13); }
  /* Acrylic takes its color from whatever is behind the window, and is plain gray when Windows
     has transparency turned off. The page brings its own colors and lets only a little through. */
  :global(:root[data-os='windows']) {
    --pane: rgb(255 255 255 / 0.5); --pane-on: rgb(255 255 255 / 0.78); --rim: rgb(255 255 255 / 0.95);
    --veil: radial-gradient(300px 230px at 12% 4%, color-mix(in srgb, var(--orange) 46%, transparent), transparent),
      radial-gradient(260px 240px at 104% 58%, rgb(255 190 92 / 0.5), transparent),
      radial-gradient(280px 200px at 8% 108%, color-mix(in srgb, var(--orange) 30%, transparent), transparent), rgb(253 245 234 / 0.88);
  }
  :global(:root[data-os='windows'][data-theme='dark']) {
    --pane: rgb(255 235 220 / 0.09); --pane-on: rgb(255 235 220 / 0.17); --rim: rgb(255 226 206 / 0.26);
    --veil: radial-gradient(300px 230px at 12% 4%, color-mix(in srgb, var(--orange) 42%, transparent), transparent),
      radial-gradient(260px 240px at 104% 58%, rgb(214 122 34 / 0.3), transparent),
      radial-gradient(280px 200px at 8% 108%, color-mix(in srgb, var(--orange) 24%, transparent), transparent), rgb(30 21 17 / 0.88);
  }
  @media (prefers-reduced-transparency: reduce) { :global(:root[data-theme]) { --veil: var(--bg); } }
  :global(body) { background: none; overflow: hidden; }

  /* Any color outside of the rounded glass would show, and would make the shadow square.
     The radius is the one in glance.rs. */
  main { display: flex; flex-direction: column; gap: 10px; padding: 18px 16px 16px; border-radius: 26px; background: var(--veil); }
  :global(:root[data-os='windows']) main { border-radius: 0; }
  main > * { opacity: 0; transform: translateY(8px) scale(0.985); }
  main.open > * { opacity: 1; transform: none; transition: opacity 0.26s ease-out, transform 0.42s cubic-bezier(0.2, 1.1, 0.4, 1); }
  main.open > :nth-child(2) { transition-delay: 0.04s; }
  main.open > :nth-child(3) { transition-delay: 0.08s; }
  main.open > :nth-child(4) { transition-delay: 0.12s; }
  main.open > :nth-child(n + 5) { transition-delay: 0.16s; }

  header { display: flex; align-items: center; gap: 14px; padding: 0 4px; }
  .belly { width: 96px; flex: none; }
  .big { font-family: var(--display); font-size: 44px; font-weight: 300; letter-spacing: -0.035em; line-height: 1.1; }
  .big small { margin-left: 6px; font-size: var(--lead); font-weight: 400; letter-spacing: 0; color: var(--quiet); }
  .sub { font-size: var(--small); color: var(--quiet); }

  .bar { display: flex; gap: 2px; height: 10px; margin: 2px 4px 6px; border-radius: 99px; background: var(--track); overflow: hidden; }
  .bar span { flex: none; border-radius: 3px; transition: width 0.45s cubic-bezier(0.2, 0.9, 0.3, 1); }
  .bar .used { background: var(--orange); }
  .bar .spare { background: var(--pickle); }

  button { border: 0; transition: background 0.15s, transform 0.15s, opacity 0.2s; }
  button:active { transform: scale(0.975); }
  button:disabled { opacity: 0.5; }
  .clean { display: flex; align-items: center; gap: 8px; padding: 4px 4px 4px 16px; border-radius: 99px; background: var(--pickle); color: #1d2a05; text-align: left; font-weight: 500; }
  .clean b { padding: 7px 15px; border-radius: 99px; background: #1d2a05; color: var(--pickle); font-size: var(--note); transition: background 0.15s; }
  .clean:hover b { background: #2c3d0b; }

  .tile { display: block; padding: 11px 14px; border-radius: 18px; background: var(--pane); box-shadow: inset 0 0.5px 0 var(--rim), inset 0 0 0 0.5px color-mix(in srgb, var(--rim) 45%, transparent); font-size: var(--note); text-align: left; }
  button.tile:not(:disabled):hover { background: var(--pane-on); }
  .line { display: flex; align-items: baseline; gap: 12px; }
  .line + .line { margin-top: 4px; }

  nav { display: flex; gap: 8px; }
  nav .tile { flex: 1 1 0; min-width: 0; display: flex; flex-direction: column; align-items: center; gap: 4px; padding: 10px 2px 8px; font-size: 11px; }
  nav svg { width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 1.4; stroke-linecap: round; stroke-linejoin: round; }
</style>
