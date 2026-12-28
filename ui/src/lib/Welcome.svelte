<script lang="ts">
  /**
   * Shown once, before the first scan: what the app does, and the theme and language.
   * The mascot falls in, eats files and spits them out. The controls work meanwhile.
   */
  import { onMount, tick } from 'svelte';
  import { prefersReducedMotion } from 'svelte/motion';
  import FileIcon from './FileIcon.svelte';
  import Mascot from './Mascot.svelte';
  import Segmented from './Segmented.svelte';
  import type { Kind, Settings } from './api';
  import { FEAST } from '../mascot/moves';
  import type { Mood } from '../mascot';
  import { t } from './i18n';
  import { follow, swallow } from './motion';
  import { app, fullness, isDark, lang, savePrefs, settings } from './state.svelte';

  const s = settings();
  const THEMES: [Settings['theme'], 'auto' | 'light' | 'dark'][] = [['system', 'auto'], ['light', 'light'], ['dark', 'dark']];

  const still = prefersReducedMotion.current;
  let mood = $state<Mood | undefined>(still ? undefined : 'arriving');
  let full = $state(still ? fullness() : 0.05);
  let belly: HTMLElement;

  const KINDS: Kind[] = ['media', 'folder', 'image', 'archive', 'doc', 'code'];
  const FLIGHT = 1;
  const GRAVITY = 1300;
  interface Meal { id: number; kind: Kind; at: number; from: { x: number; y: number }; turn: number; style: string }
  let meals = $state.raw<Meal[]>([]);
  let gaze = $state.raw<{ x: number; y: number } | null>(null);
  let frame = 0;
  let timers: ReturnType<typeof setTimeout>[] = [];
  const later = (s: number, f: () => void) => timers.push(setTimeout(f, s * 1000));
  onMount(() => () => {
    cancelAnimationFrame(frame);
    timers.forEach(clearTimeout);
  });

  /** Position of the bite. It depends on the size, and on where the mascot was dragged. */
  function bite() {
    const b = belly.querySelector('button')!.getBoundingClientRect();
    const size = 0.73 + 0.37 * full;
    return { x: b.left + (b.width * (620 + 295 * size)) / 1260, y: b.top + (b.height * (1135 - 730 * size)) / 1180 };
  }
  function feast() {
    mood = 'feasting';
    meals = FEAST.map((at, id) => {
      // Alternating sides, to avoid overlaps.
      const x = innerWidth * (0.5 + (id % 2 ? 1 : -1) * (0.05 + Math.random() * 0.42));
      return { id, at, kind: KINDS[id % KINDS.length]!, from: { x, y: -50 - Math.random() * 60 }, turn: (Math.random() - 0.5) * 620, style: '' };
    });
    let start = 0;
    const run = (ms: number) => {
      start ||= ms;
      const c = (ms - start) / 1000;
      const to = bite();
      meals = meals.filter((m) => c < m.at).map((m) => {
        const f = c - m.at + FLIGHT;
        if (f < 0) return m;
        const x = m.from.x + ((to.x - m.from.x) * f) / FLIGHT;
        const y = m.from.y + ((to.y - m.from.y) / FLIGHT - (GRAVITY * FLIGHT) / 2) * f + (GRAVITY * f * f) / 2;
        const k = f / FLIGHT;
        return { ...m, style: `transform:translate(${x}px,${y}px) translate(-50%,-50%) rotate(${m.turn * k}deg) scale(${1 - 0.6 * k ** 3})` };
      });
      full = 0.05 + (0.95 * (FEAST.length - meals.length)) / FEAST.length;
      const next = meals[0];
      gaze = next ? { x: next.from.x + (to.x - next.from.x) * 0.5, y: to.y * 0.3 } : null;
      if (meals.length) frame = requestAnimationFrame(run);
    };
    frame = requestAnimationFrame(run);
    const fed = FEAST.at(-1)!;
    later(fed + 0.75, () => {
      mood = 'spitting';
      full = fullness();
    });
    later(fed + 2.3, () => (mood = undefined));
  }

  /** Animates the change of theme where view transitions exist (Safari 18, Chromium 111). */
  async function paint(theme: Settings['theme']) {
    const change = async () => {
      s.theme = theme;
      await tick();
    };
    const before = isDark();
    const same = before === (theme === 'system' ? app.systemDark : theme === 'dark');
    if (same || still || !('startViewTransition' in document)) await change();
    else {
      const b = belly.getBoundingClientRect();
      const [x, y] = [b.left + b.width / 2, b.top + b.height / 2];
      const far = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
      const turn = document.startViewTransition(change);
      turn.ready.then(() => document.documentElement.animate(
        { clipPath: [`circle(0 at ${x}px ${y}px)`, `circle(${far}px at ${x}px ${y}px)`] },
        { duration: 650, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', pseudoElement: '::view-transition-new(root)' },
      )).catch(() => {});
    }
    savePrefs();
    if (!mood && !still) {
      mood = 'glad';
      later(1.7, () => { if (mood === 'glad') mood = undefined; });
    }
  }
</script>

{#snippet sketch(theme: 'light' | 'dark')}
  <span class={['sketch', theme]}><span class="side"><i></i><i></i><i></i></span><span class="main"><i></i><i></i></span></span>
{/snippet}

<div class="welcome" out:swallow={{ into: '.belly' }}>
  <!-- No transition here: `position: fixed` in the air would be relative to a transformed parent. -->
  <div class="belly" bind:this={belly}><Mascot bubble={false} toss="page" {mood} {full} watch={gaze} onarrive={feast} /></div>
  <h1 in:follow|global={7}>{t('hello')}</h1>
  <p class="lead" in:follow|global={10}>{t('hello_what')}</p>
  <p class="muted" in:follow|global={12}>{t('hello_safe')}</p>
  <div class="themes" role="radiogroup" aria-label={t('p_theme')} in:follow|global={15}>
    {#each THEMES as [value, name] (value)}
      <label>
        <input type="radio" name="theme" {value} checked={s.theme === value} onchange={() => paint(value)} />
        <span class="frame">
          {#if value === 'system'}{@render sketch('light')}<span class="half">{@render sketch('dark')}</span>
          {:else}{@render sketch(value)}{/if}
        </span>
        <span class="name">{t(name)}</span>
      </label>
    {/each}
  </div>
  <div class="go" in:follow|global={17}>
    <button class="btn main big" onclick={() => { app.falls = true; app.welcome = false; }}>{t('hello_go')}</button>
  </div>
  <div class="foot" in:follow|global={19}>
    <Segmented bind:value={() => lang(), (v) => (s.lang = v)} label={t('p_lang')} options={[['tr', 'Türkçe'], ['en', 'English']]} onchange={savePrefs} />
    <p class="muted">{t('hello_later')}</p>
  </div>
  {#each meals as m (m.id)}{#if m.style}<div class="meal" style={m.style}><FileIcon kind={m.kind} /></div>{/if}{/each}
</div>

<style>
  .welcome { position: fixed; inset: 0; z-index: 4; overflow: auto; display: flex; flex-direction: column; align-items: center; text-align: center; padding: 36px 32px 24px; background: var(--bg); }
  .belly { width: 168px; flex: none; margin-top: auto; }
  .meal { position: fixed; left: 0; top: 0; z-index: 5; width: 76px; height: 76px; pointer-events: none; filter: drop-shadow(0 5px 7px rgb(0 0 0 / 0.16)); }
  .meal :global(svg) { width: 100%; height: 100%; }
  h1 { font-size: var(--question); font-weight: 400; letter-spacing: -0.025em; margin-top: 14px; }
  .lead { font-size: var(--lead); margin-top: 8px; }
  .lead + p { margin-top: 2px; }
  .themes { display: flex; gap: 18px; margin-top: 30px; }
  label { position: relative; display: grid; gap: 8px; justify-items: center; }
  input { position: absolute; opacity: 0; pointer-events: none; }
  .frame { position: relative; display: block; width: 124px; height: 80px; border-radius: 12px; overflow: hidden; box-shadow: 0 0 0 1px var(--line); transition: box-shadow 0.2s, transform 0.2s cubic-bezier(0.25, 0.8, 0.3, 1); }
  label:hover .frame { transform: translateY(-2px); }
  input:checked + .frame { box-shadow: 0 0 0 2.5px var(--orange); }
  input:focus-visible + .frame { outline: 2px solid var(--focus); outline-offset: 5px; }
  .name { font-size: var(--note); color: var(--muted); transition: color 0.2s; }
  input:checked ~ .name { color: var(--text); }
  /* Colors of the two themes, which are independent of the current one. */
  .sketch { position: absolute; inset: 0; display: flex; background: #f7f4ed; --bar: #dfd9cd; }
  .sketch.dark { background: #141414; --bar: #3a3a37; }
  .half { position: absolute; inset: 0; clip-path: polygon(100% 0, 100% 100%, 0 100%); }
  .sketch i { display: block; border-radius: 9px; background: var(--bar); }
  .side { width: 34px; padding: 13px 8px; display: grid; gap: 6px; align-content: start; border-right: 1px solid var(--bar); }
  .side i { height: 4px; }
  .side i:first-child { background: var(--orange); }
  .main { flex: 1; display: grid; place-content: center; justify-items: center; gap: 8px; }
  .main i:first-child { width: 28px; height: 26px; background: var(--orange); }
  .main i { width: 44px; height: 5px; }
  .go { margin-top: 28px; }
  .big { padding: 11px 34px; font-size: var(--lead); }
  .foot { display: grid; justify-items: center; gap: 8px; margin: 26px 0 auto; font-size: var(--small); }
  @media (max-height: 679px) {
    .welcome { padding-block: 24px 16px; }
    .belly { width: 140px; }
    .themes, .go, .foot { margin-top: 20px; }
  }
</style>
