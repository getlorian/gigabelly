<script lang="ts">
  import { onMount } from 'svelte';
  import { cubicOut } from 'svelte/easing';
  import { Tween } from 'svelte/motion';
  import Balance from '../lib/Balance.svelte';
  import Dangle from '../lib/Dangle.svelte';
  import FileIcon from '../lib/FileIcon.svelte';
  import ItemRow from '../lib/ItemRow.svelte';
  import Mascot from '../lib/Mascot.svelte';
  import Scope from '../lib/Scope.svelte';
  import { api, type Access, type Kind, type Place, type Target, type Weigh } from '../lib/api';
  import { bytes, count, date, dateTime, diskName, percent, placeName, shortPath, splitBytes } from '../lib/format';
  import { forecast, denial, kindName, moodLine, scanLine, t, tj } from '../lib/i18n';
  import { expand, numberMs, rise } from '../lib/motion';
  import { verdict } from '../lib/space';
  import { ledge } from '../lib/season.svelte';
  import { bait } from '../lib/whims.svelte';
  import { ALL, app, attempt, fullness, go, jokes, loadHealth, mainDisk, onMac, openInMap, openPlace, openRoom, scan, trashSize } from '../lib/state.svelte';

  const o = $derived(app.overview);
  /** The mascot's place is out of view / the mascot is shown by `Dangle` instead. */
  let unseen = $state(false);
  let away = $state(false);
  function watchPlace(el: HTMLElement) {
    const eye = new IntersectionObserver(([e]) => (unseen = !e!.isIntersecting));
    eye.observe(el);
    return () => eye.disconnect();
  }
  let picking = $state(false);
  /** Everything but the home folder is offered too. */
  let others = $state(false);
  let spots = $state.raw<Place[]>([]);
  /** Set while the user decides how much may be read. */
  let scope = $state.raw<{ access: Access; target: Target; step: 'ask' | 'pieces' | 'guide' } | null>(null);
  async function start(target: Target) {
    const access = onMac() ? await attempt(api.access()) : undefined;
    if (access && !access.full && !access.asked) scope = { access, target, step: 'ask' };
    // Scans the whole home folder again after an earlier choice of pieces.
    else if (target.type !== 'home' || !access?.only || (await attempt(api.setPieces(null).then(() => true)))) scan(target);
  }
  async function choose() {
    const access = await attempt(api.access());
    if (access) scope = { access, target: { type: 'home' }, step: 'pieces' };
  }
  async function allow() {
    const access = await attempt(api.access());
    if (access) scope = { access, target: { type: 'again' }, step: 'guide' };
  }
  const spotName = (root: string) => {
    const d = app.boot!.disks.find((d) => d.mount === root);
    return d ? diskName(d) : shortPath(root) === '~' ? t('my_files') : root.split(/[\\/]/).filter(Boolean).at(-1) ?? root;
  };
  /** The scan id is the time of the scan, in Unix seconds. */
  const old = $derived(!!o && Date.now() / 1000 - o.scan > 600);
  const stage = $derived(app.scanning ? 'scan' : app.recalling ? 'recall' : scope ? 'scope' : !o || picking ? 'pick' : 'result');
  /** Unknown if the scanned disk is not connected. */
  const space = $derived(o?.disk ? verdict(o.disk.free, o.disk.total) : null);
  let seconds = $state(0);
  let winSize = $state(0);
  /** Bytes that a cleanup has tried and failed to move. */
  let stayed = $state(0);
  let binned = $state(0);
  let past = $state.raw<Weigh['points']>([]);
  /** How much was added over about a week, and what grew most. */
  let recent = $state.raw<Weigh['recent']>(null);
  const grown = $derived((recent?.grown ?? []).filter((g) => g.after - g.before > 5e8).slice(0, 2));
  /** Both amounts above have been measured. */
  let known = $state(false);
  const details = $derived(app.details ?? (known && winSize <= 50e6 && binned <= 1e8));
  onMount(() => { if (!app.health) loadHealth(); });
  let focus = $state<Kind | null>(null);
  let quote = $state('');

  $effect(() => {
    if (!app.scanning) return;
    picking = false;
    scope = null;
    focus = null;
    quote = '';
    seconds = 0;
    const i = setInterval(() => seconds++, 1000);
    return () => clearInterval(i);
  });
  $effect(() => {
    void app.rev;
    // Disks can be connected or removed while the app is open.
    attempt(api.disks()).then((d) => {
      if (d && app.boot) app.boot.disks = d;
    });
    if (!app.overview) return;
    const bin = trashSize().then((n) => (binned = n));
    attempt(api.places()).then((p) => { spots = (p ?? []).sort((a, b) => a.root.localeCompare(b.root)); });
    const room = attempt(api.makeRoom(ALL)).then((r) => { winSize = r?.size ?? 0; stayed = r?.stuck.reduce((a, s) => a + (s.tried ? s.size : 0), 0) ?? 0; });
    Promise.all([bin, room]).then(() => (known = true));
    attempt(api.history()).then((h) => { past = h?.points ?? []; recent = h?.recent ?? null; });
  });

  const kind = $derived(o?.kinds.find((k) => k.kind === focus));
  const kindSum = $derived(o?.kinds.reduce((a, k) => a + k.size, 0) || 1);

  // The large number: scan progress, the total, or the hovered kind.
  const number = Tween.of(() => (app.scanning ? (app.tick?.bytes ?? 0) : (kind?.size ?? o?.size ?? 0)), { duration: numberMs(), easing: cubicOut });
  const big = $derived(splitBytes(number.current));

  /** A short sentence about the size trend, or an empty string. */
  const trend = $derived.by(() => {
    const [prev, now] = [past.at(-2), past.at(-1)];
    if (!prev || !now || !o?.disk) return '';
    const soon = forecast(past, o.disk.free);
    if (soon) return soon;
    const change = now.size - prev.size;
    return Math.abs(change) > 50e6 ? t(change > 0 ? 'since_up' : 'since_down', { a: bytes(Math.abs(change)) }) : '';
  });
</script>

<div class={['page', { tabbed: o && !app.scanning }]}>
  {#if stage === 'result'}
    <button class="btn again" transition:rise onclick={() => (picking = others = true)}>{t('rescan')}</button>
  {/if}
  <div class={['belly', stage, { away }]} {@attach watchPlace}>
    <Mascot
      toss="page"
      drop={app.falls ? 0.5 : undefined}
      onarrive={() => (app.falls = false)}
      mood={app.scanning ? 'scanning' : undefined}
      line={app.scanning ? scanLine(seconds) : quote || moodLine(fullness())}
    />
  </div>

  {#key stage}
    <div class="body" in:rise>
      {#if stage === 'recall'}
        <span></span>
      {:else if stage === 'scope'}
        {#if scope}<Scope {...scope} onclose={() => (scope = null)} />{/if}
      {:else if stage === 'pick'}
        <h1>{tj('who', 'who_plain')}</h1>
        {#if mainDisk()}<p class="lead muted">{t('full_free', { p: percent(fullness()), a: bytes(mainDisk()!.free) })}</p>{/if}
        <button class="btn main big" onclick={() => start({ type: 'home' })}>{t('scan_mine')}</button>
        {#if !picking}<button class="btn quiet more" aria-expanded={others} onclick={() => (others = !others)}>{t('yet_other')}<svg viewBox="0 0 12 12" class={{ open: others }} aria-hidden="true"><path d="M2.5 4.5 6 8l3.5-3.5" /></svg></button>{/if}
        {#if others}
          <div class="choices" transition:expand>
            <ul class="group" {@attach ledge}>
              {#each app.boot!.disks as d (d.mount)}
                <li>
                  <button onclick={() => start({ type: 'disk', mount: d.mount })}>
                    <FileIcon kind="disk" />
                    <span class="grow">{t('scan_all', { a: diskName(d) })}</span><span class="muted num">{t('disk_use', { a: bytes(d.used), b: bytes(d.total) })}</span>
                  </button>
                </li>
              {/each}
              {#if onMac()}<li><button onclick={choose}><FileIcon kind="folder" /><span class="grow">{t('scan_some')}</span></button></li>{/if}
              <li><button onclick={() => scan({ type: 'pick' })}><FileIcon kind="folder" /><span class="grow">{t('scan_pick')}</span></button></li>
            </ul>
          </div>
        {/if}
        {#if picking}<button class="btn quiet" onclick={() => (picking = false)}>{t('cancel')}</button>{/if}
      {:else if stage === 'scan'}
        <p class="big-number num">{big[0]}<small>{big[1]}</small></p>
        <p class="lead muted num">{t('files', { n: count(app.tick?.files ?? 0) })}</p>
        <p class="path cut current">{shortPath(app.tick?.current ?? '')}</p>
        <button class="btn" onclick={() => api.cancel()}>{t('stop')}</button>
      {:else if o}
        {#if spots.length > 1}
          <div class="spots" role="group" aria-label={t('spots')} transition:expand>
            {#each spots as s (s.id)}
              <button class={{ on: s.id === o.scan }} aria-pressed={s.id === o.scan} disabled={!s.online} title={s.online ? s.root : t('place_off')} onclick={() => { if (s.id !== o.scan) openPlace(s.id); }}>{spotName(s.root)} <span class="num">{bytes(s.size)}</span></button>
            {/each}
          </div>
        {/if}
        {#if app.health?.drive.state === 'failing'}
          <button class="failing" transition:expand onclick={() => go('health')}>
            <svg viewBox="0 0 20 20" aria-hidden="true"><circle cx="10" cy="10" r="10" /><path d="M10 5.4v5.4M10 14.2v.1" /></svg>
            {t('h_drive_bad')}<span>{t('stuck_why')}</span>
          </button>
        {/if}
        {#if space}
          <h1 class="verdict">{t(`v_${space}`)}</h1>
          <p class="lead">{t(`v_${space}_sub`)}</p>
          <p class="muted numbers num">{t('v_numbers', { p: diskName(o.disk!), a: bytes(o.disk!.free), u: percent(o.disk!.used / o.disk!.total) })}</p>
        {:else}
          <p class="big-number num">{big[0]}<small>{big[1]}</small></p>
          <p class="lead muted">{placeName(o.root)}</p>
        {/if}
        {#if recent && recent.more >= 1e9}
          <p class="why num" transition:expand>{t('why_more', { a: bytes(recent.more), d: date(recent.since) })}
            {#if grown.length}{t('why_most')}
              {#each grown as g, i (g.path)}{i ? ', ' : ' '}{#if g.id !== null}<button class="link" onclick={() => openInMap(g.id!)}>{g.name}</button>{:else}{g.name}{/if}&nbsp;(+{bytes(g.after - g.before)}){/each}{/if}</p>
        {/if}
        {#if old}<p class="when muted">{t('scanned_at', { d: dateTime(o.scan) })} <button class="link" onclick={() => scan({ type: 'again' })}>{t('refresh')}</button></p>{/if}
        {#if winSize > 50e6}
          <div class="hold" transition:expand>
            <div class="win" {@attach ledge}>
              <div class="grow"><h2>{t('win_title', { a: bytes(winSize) })}</h2><p>{t('promise')}</p></div>
              <button class="btn" {@attach bait} onclick={() => openRoom()}>{t('win_go')}</button>
            </div>
          </div>
        {/if}
        {#if stayed > 5e7}
          <div class="hold" transition:expand>
            <div class="binned">
              <div class="grow"><b>{t('stuck', { a: bytes(stayed) })}</b><p class="muted">{t('stuck_tried')}</p></div>
              <button class="btn" onclick={() => openRoom(true)}>{t('stuck_why')}</button>
            </div>
          </div>
        {/if}
        {#if binned > 1e8}
          <div class="hold" transition:expand>
            <div class="binned">
              <div class="grow"><b>{t('trash_waits', { a: bytes(binned) })}</b><p class="muted">{t('trash_waits_sub')}</p></div>
              <button class="btn" onclick={() => go('toilet')}>{t('room_trash_go')}</button>
            </div>
          </div>
        {/if}

        {#if known && winSize <= 50e6 && binned <= 1e8}<p class="none muted" transition:expand>{t('win_none')}</p>{/if}
        <button class="btn quiet more" aria-expanded={details} onclick={() => (app.details = !details)}>{t('details')}<svg viewBox="0 0 12 12" class={{ open: details }} aria-hidden="true"><path d="M2.5 4.5 6 8l3.5-3.5" /></svg></button>
        {#if details}
          <div class="details" transition:expand>
            {#if space}<p class="found"><span class="figure num">{big.join('\u00a0')}</span><span class="muted">{kind ? kindName(kind.kind) : t('found_all')}</span></p>{/if}
            <Balance {o} onwhole={() => o.disk && start({ type: 'disk', mount: o.disk.mount })} />

            <div class={['bar', { focus }]} role="group" aria-label={t('by_type')}>
              {#each o.kinds as k (k.kind)}
                <button
                  class={{ here: focus === k.kind }} style="flex-grow:{k.size / kindSum};background:var(--{k.kind})" aria-label="{kindName(k.kind)}, {bytes(k.size)}"
                  onmouseenter={() => (focus = k.kind)} onmouseleave={() => (focus = null)} onfocus={() => (focus = k.kind)} onblur={() => (focus = null)}
                  onclick={() => { app.boysKind = k.kind; go('boys'); }}
                ></button>
              {/each}
            </div>
            <ul class="legend">
              {#each o.kinds as k (k.kind)}
                <li class={{ faded: focus && focus !== k.kind }} onmouseenter={() => (focus = k.kind)} onmouseleave={() => (focus = null)}><i style="background:var(--{k.kind})"></i>{kindName(k.kind)}</li>
              {/each}
            </ul>

            <h2 class="head">{tj('who_did', 'suspects_plain')}</h2>
            <ul class="group" {@attach ledge}>
              {#each o.suspects as s (s.id)}
                <ItemRow item={s} selectable quote={jokes() ? denial(s) : undefined} />
              {/each}
            </ul>
            {#if trend}<p class="foot muted">{trend}</p>{/if}
          </div>
        {/if}
        {#if o.denied > 0}
          <p class="foot muted">{t('denied', { n: count(o.denied) })}
            {#if app.boot!.os === 'macos'}<button class="link" onclick={allow}>{t('denied_fix')}</button>{/if}</p>
        {/if}
      {/if}
    </div>
  {/key}
</div>
<Dangle unseen={unseen && stage === 'result'} bind:away />

<style>
  .page { height: 100%; overflow: auto; padding: 44px 32px 48px; display: flex; flex-direction: column; align-items: center; position: relative; }
  .tabbed { padding-top: 26px; }
  .again { position: absolute; top: 30px; right: 32px; }
  .tabbed .again { top: 16px; }
  /* The mascot stays mounted across stages. Only its size changes. */
  .belly { width: 250px; flex: none; margin-top: 40px; transition: width 0.5s cubic-bezier(0.25, 0.8, 0.3, 1), margin 0.5s cubic-bezier(0.25, 0.8, 0.3, 1); }
  .belly.away { opacity: 0; }
  .belly.result, .belly.scope { width: 176px; margin-top: 0; }
  .body { width: min(600px, 100%); display: flex; flex-direction: column; align-items: center; margin-top: 22px; }
  h1 { font-size: var(--question); font-weight: 400; letter-spacing: -0.025em; text-align: center; }
  .lead { font-size: var(--lead); text-align: center; }
  .big { font-size: var(--lead); padding: 11px 28px; margin: 26px 0 14px; }
  .choices { width: min(400px, 100%); margin: 10px 0 14px; }
  .choices button { width: 100%; display: flex; align-items: center; gap: 12px; border: 0; background: none; text-align: left; padding: 9px 16px 9px 12px; transition: background 0.15s; }
  .choices button:hover { background: var(--hover); }
  .choices li:not(:last-child) button { box-shadow: inset 0 -1px 0 var(--line); }
  .spots { display: flex; flex-wrap: wrap; justify-content: center; gap: 6px; margin-bottom: 12px; }
  .spots button { border: 0; border-radius: 99px; padding: 5px 14px; background: none; color: var(--muted); font-size: var(--note); transition: background 0.18s, color 0.18s; }
  .spots button:hover:enabled { color: var(--text); }
  .spots button.on { background: var(--fill); color: var(--text); }
  .spots button:disabled { opacity: 0.4; }
  .spots .num { color: var(--muted); }
  .verdict + .lead { margin-top: 8px; }
  .numbers { margin-top: 4px; font-size: var(--note); }
  .found { display: grid; justify-items: center; margin-top: 14px; }
  .big-number { font: 300 var(--hero)/1.05 var(--display); letter-spacing: -0.04em; }
  .big-number small { font-size: 0.4em; font-weight: 400; letter-spacing: -0.01em; margin-left: 5px; color: var(--muted); }
  .current { max-width: 100%; height: 20px; margin: 14px 0 18px; }
  .bar { width: 100%; display: flex; gap: 2px; height: 18px; margin-top: 28px; border-radius: 9px; overflow: hidden; }
  .bar button { border: 0; padding: 0; min-width: 4px; flex-basis: 0; transition: opacity 0.2s; outline-offset: -2px; }
  .bar.focus button:not(.here) { opacity: 0.28; }
  .legend { display: flex; flex-wrap: wrap; justify-content: center; gap: 4px 18px; list-style: none; margin: 14px 0 0; padding: 0; font-size: var(--small); color: var(--muted); }
  .legend li { display: flex; align-items: center; gap: 6px; transition: opacity 0.2s; }
  .legend .faded { opacity: 0.35; }
  .legend i { width: 8px; height: 8px; border-radius: 50%; }
  .hold, .details { width: 100%; }
  .more { display: flex; align-items: center; gap: 6px; }
  .details, .none { margin-top: 8px; }
  .hold + .more { margin-top: 18px; }
  .more svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; transition: transform 0.24s; }
  .more svg.open { transform: rotate(180deg); }
  .win { display: flex; align-items: stretch; gap: 20px; margin-top: 32px; padding: 3px 3px 3px 22px; border-radius: 22px; background: var(--pickle); color: #1d2a05; }
  .win p { font-size: var(--note); }
  .win > .grow { padding: 15px 0; }
  /* Full height of the box with an even green border; the corner radii are concentric. */
  .win .btn { background: #141414; color: #f7f4ed; border-radius: 19px; padding: 0 28px; }
  .win .btn:hover { background: #2e2e2b; }
  .binned { display: flex; align-items: center; gap: 20px; margin-top: 12px; padding: 12px 14px 12px 22px; border-radius: 22px; background: var(--card); }
  .binned b { font-weight: 600; }
  .binned p { font-size: var(--note); }
  .failing { display: flex; align-items: center; gap: 8px; margin-bottom: 14px; padding: 6px 14px 6px 8px; border: 0; border-radius: 99px; background: var(--card); font-size: var(--note); font-weight: 500; }
  .failing:hover { background: var(--hover); }
  .failing svg { width: 18px; flex: none; }
  .failing circle { fill: var(--danger); }
  .failing path { fill: none; stroke: var(--ink-on-danger); stroke-width: 1.9; stroke-linecap: round; }
  .failing span { color: var(--accent-text); }
  .head { align-self: flex-start; margin: 34px 0 10px 4px; }
  .why { margin-top: 14px; font-size: var(--note); text-align: center; text-wrap: balance; }
  .when { font-size: var(--small); margin-top: 6px; }
  .foot { font-size: var(--small); text-align: center; margin-top: 16px; }
  .link { border: 0; background: none; padding: 0; color: var(--accent-text); font-size: inherit; }
  .link:hover { text-decoration: underline; }
</style>
